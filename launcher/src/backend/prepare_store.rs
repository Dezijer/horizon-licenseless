//! Offline preparation: resolve local installs first, keeping explicit downloads separate.

use super::{incomplete_or_not_found, MinecraftFrom};
use crate::sources;
use std::path::{Path, PathBuf};

/// The Minecraft folder a preparation whose game files are imported already reads: the sounds,
/// the title panorama, the fonts and the languages come from its asset store. It is the one
/// `resolve` found, linked into the official layout for another launcher's files; without one, the
/// chosen folder, and the preparation goes without them, saying so. Before, such a preparation
/// read the chosen folder as it was, which a Prism Launcher or Modrinth App install does not
/// keep its assets in: the game was silent and its title screen grey.
pub(super) fn assets_folder(
    resolved: Result<sources::Resolved, String>,
    chosen: &Path,
    version: &str,
    log: &dyn Fn(String),
) -> PathBuf {
    match resolved {
        Ok(sources::Resolved::Folder(dir)) => dir,
        Ok(sources::Resolved::NotFound(..)) => {
            log(format!(
                "Minecraft {version}'s assets were not found in any launcher folder: the game \
                 will be silent and the title screen plain"
            ));
            chosen.to_path_buf()
        }
        Err(e) => {
            log(format!("Minecraft {version}'s assets: {e}"));
            chosen.to_path_buf()
        }
    }
}

/// Populate the launcher's pinned store using the same verifier for explicit and fallback requests.
type StoreDownloader<'a> =
    &'a dyn Fn(&sources::Pins, &Path, sources::Fetch, &dyn Fn(String)) -> Result<(), String>;

/// Inputs to [`prepare_minecraft_dir`].
pub(super) struct PrepareMinecraft<'a> {
    pub(super) chosen: &'a Path,
    pub(super) own: &'a Path,
    pub(super) known: &'a [(&'static str, PathBuf)],
    pub(super) linked: &'a Path,
    pub(super) pins: &'a sources::Pins,
    pub(super) whole: Option<&'a Path>,
    pub(super) reused: bool,
    pub(super) from: MinecraftFrom,
}

/// Prefer the player's local files (including Horizon's own cache). Only a missing
/// version needs the full download. Reused imports need at most their asset folder.
pub(super) fn prepare_minecraft_dir(
    request: &PrepareMinecraft<'_>,
    fetch: sources::Fetch,
    download: StoreDownloader<'_>,
    log: &dyn Fn(String),
) -> Result<PathBuf, String> {
    let populate = || {
        download(request.pins, request.own, fetch, log)?;
        Ok(request.own.to_path_buf())
    };
    if request.from == MinecraftFrom::Mojang {
        return populate().map_err(|e: String| e.trim_start_matches("\n  • ").to_string());
    }
    let resolved = sources::resolve(
        request.chosen,
        request.pins,
        request.known,
        request.linked,
        request.whole,
        fetch,
        log,
    );
    if request.reused {
        return Ok(assets_folder(
            resolved,
            request.chosen,
            &request.pins.version,
            log,
        ));
    }
    match resolved? {
        sources::Resolved::Folder(dir) => Ok(dir),
        sources::Resolved::NotFound(checked, incomplete) => populate().map_err(|error| {
            incomplete_or_not_found(
                &request.pins.version,
                &checked,
                request.chosen,
                incomplete,
                &error,
            )
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mojang;
    use std::fs;

    /// Offline Play must not start a full download when usable files are already local.
    #[test]
    fn offline_preparation_prefers_local_files_and_verifies_explicit_downloads() {
        let dir = tempfile::tempdir().unwrap();
        let write = |rel: &str, data: &[u8]| {
            let path = dir.path().join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, data).unwrap();
        };
        let client = b"fake 26.3 client jar";
        let pinned_freetype = b"lwjgl-freetype 3.4.3-mojang-2.14.0";
        let reissued_freetype = b"lwjgl-freetype 3.4.3-mojang-2.15.0";
        let asset_index = br#"{"objects":{}}"#;
        let pinned_lib_path =
            "org/lwjgl/lwjgl-freetype/3.4.3-mojang-2.14.0/lwjgl-freetype-3.4.3-mojang-2.14.0.jar";
        let manifest = serde_json::to_vec(&serde_json::json!({
            "id": "26.3",
            "downloads": {
                "client": {
                    "url": "https://example.test/client.jar",
                    "sha1": sources::sha1_hex(client),
                    "size": client.len(),
                }
            },
            "libraries": [{
                "name": "org.lwjgl:lwjgl-freetype:3.4.3-mojang-2.14.0",
                "downloads": {
                    "artifact": {
                        "path": pinned_lib_path,
                        "url": "https://example.test/freetype-2.14.0.jar",
                        "sha1": sources::sha1_hex(pinned_freetype),
                        "size": pinned_freetype.len(),
                    }
                }
            }],
            "assetIndex": {
                "id": "34",
                "url": "https://example.test/34.json",
                "sha1": sources::sha1_hex(asset_index),
                "size": asset_index.len(),
            }
        }))
        .unwrap();
        let manifest_sha1 = sources::sha1_hex(&manifest);
        let pins = sources::Pins::read(&serde_json::json!({ "minecraft": {
            "version": "26.3",
            "client_sha1": sources::sha1_hex(client),
            "manifest_sha1": manifest_sha1,
        }}))
        .unwrap();

        // Borrowed Modrinth App folder holding the matching client jar and a reissued freetype
        // library build (and lacking the pinned 2.14.0 build).
        let modrinth = dir.path().join("ModrinthApp");
        write("ModrinthApp/meta/versions/26.3/26.3.jar", client);
        write(
            "ModrinthApp/meta/versions/26.3/26.3.json",
            br#"{"id":"26.3","libraries":[{"name":"org.lwjgl:lwjgl-freetype:3.4.3-mojang-2.15.0"}]}"#,
        );
        write(
            "ModrinthApp/meta/libraries/org/lwjgl/lwjgl-freetype/3.4.3-mojang-2.15.0/lwjgl-freetype-3.4.3-mojang-2.15.0.jar",
            reissued_freetype,
        );
        write("ModrinthApp/meta/assets/indexes/34.json", asset_index);

        let manifest_url =
            format!("https://piston-meta.mojang.com/v1/packages/{manifest_sha1}/26.3.json");
        let fixture = std::collections::HashMap::from([
            (manifest_url, manifest.clone()),
            (
                "https://example.test/client.jar".to_string(),
                client.to_vec(),
            ),
            (
                "https://example.test/freetype-2.14.0.jar".to_string(),
                pinned_freetype.to_vec(),
            ),
            (
                "https://example.test/34.json".to_string(),
                asset_index.to_vec(),
            ),
        ]);
        let fetch = |url: &str| -> Result<Vec<u8>, String> {
            fixture
                .get(url)
                .cloned()
                .ok_or_else(|| format!("unexpected url: {url}"))
        };
        let log = |_: String| {};
        let own = dir.path().join("own");
        let linked = dir.path().join("linked");
        let imported = dir.path().join("imported");
        fs::create_dir_all(&imported).unwrap();
        let known = vec![
            ("Horizon's own download", own.clone()),
            ("Modrinth App", modrinth.clone()),
        ];

        // Explicit downloads use the pinned library version, not a different launcher’s revision.
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let download =
            |pins: &sources::Pins, target: &Path, fetch: sources::Fetch, log: &dyn Fn(String)| {
                mojang::download(pins, target, "linux", 1, fetch, &cancel, log)
            };
        let chosen_dir = prepare_minecraft_dir(
            &PrepareMinecraft {
                chosen: &modrinth,
                own: &own,
                known: &known,
                linked: &linked,
                pins: &pins,
                whole: Some(&imported),
                reused: false,
                from: MinecraftFrom::Mojang,
            },
            &fetch,
            &download,
            &log,
        )
        .unwrap();
        assert_eq!(chosen_dir, own);
        assert!(
            !linked.exists(),
            "explicit download should not link the borrowed launcher folder"
        );
        assert_eq!(
            sources::sha1_file(&own.join("versions/26.3/26.3.json")).as_deref(),
            Some(manifest_sha1.as_str())
        );
        assert_eq!(
            sources::sha1_file(&own.join("libraries").join(pinned_lib_path)).as_deref(),
            Some(sources::sha1_hex(pinned_freetype).as_str())
        );

        // A local prepared folder does not require even a metadata request.
        let no_download = |_: &sources::Pins,
                           _: &Path,
                           _: sources::Fetch,
                           _: &dyn Fn(String)|
         -> Result<(), String> {
            panic!("local files must not trigger a full download")
        };
        let reused_dir = prepare_minecraft_dir(
            &PrepareMinecraft {
                chosen: &own,
                own: &own,
                known: &known,
                linked: &linked,
                pins: &pins,
                whole: None,
                reused: true,
                from: MinecraftFrom::Install,
            },
            &|_| panic!("unexpected metadata request"),
            &no_download,
            &log,
        )
        .unwrap();
        assert_eq!(reused_dir, own);

        // Explicit download errors are not hidden by falling back to another launcher.
        let failing = |_: &sources::Pins,
                       _: &Path,
                       _: sources::Fetch,
                       _: &dyn Fn(String)|
         -> Result<(), String> {
            Err("\n  • Horizon tried to download 26.3 from Mojang, but: network down".into())
        };
        let failed = prepare_minecraft_dir(
            &PrepareMinecraft {
                chosen: &modrinth,
                own: &own,
                known: &known,
                linked: &linked,
                pins: &pins,
                whole: Some(&imported),
                reused: false,
                from: MinecraftFrom::Mojang,
            },
            &fetch,
            &failing,
            &log,
        )
        .unwrap_err();
        assert!(failed.contains("network down"), "{failed}");
        assert!(!linked.exists());

        // A borrowed install can be linked without populating the full store.
        let own_empty = dir.path().join("own-empty");
        let known_no_own = vec![
            ("Horizon's own download", own_empty.clone()),
            ("Modrinth App", modrinth.clone()),
        ];
        let fallback_dir = prepare_minecraft_dir(
            &PrepareMinecraft {
                chosen: &modrinth,
                own: &own_empty,
                known: &known_no_own,
                linked: &linked,
                pins: &pins,
                whole: Some(&imported),
                reused: false,
                from: MinecraftFrom::Install,
            },
            &fetch,
            &no_download,
            &log,
        )
        .unwrap();
        assert_eq!(fallback_dir, linked);
        assert!(linked.join("versions/26.3/26.3.jar").is_file());

        // No local folder has this version: retain both the search and download diagnostics.
        let empty = dir.path().join("empty");
        fs::create_dir_all(&empty).unwrap();
        let not_found = prepare_minecraft_dir(
            &PrepareMinecraft {
                chosen: &empty,
                own: &own_empty,
                known: &[],
                linked: &dir.path().join("linked-empty"),
                pins: &pins,
                whole: Some(&imported),
                reused: false,
                from: MinecraftFrom::Install,
            },
            &fetch,
            &failing,
            &log,
        )
        .unwrap_err();
        assert!(
            not_found.contains("Minecraft 26.3 was not found"),
            "{not_found}"
        );
        assert!(not_found.contains("network down"), "{not_found}");
    }
}
