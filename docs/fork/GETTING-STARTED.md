# Build and launch Horizon Licenseless

**Want local single-player without a Microsoft sign-in? Choose `download-without-sign-in`.** The `main` branch follows the original Horizon project. Use the [branch's source ZIP](https://github.com/Dezijer/horizon-licenseless/archive/refs/heads/download-without-sign-in.zip) if you don't use Git. It's source, not an installer. If you want a packaged build, check the [fork's Releases page](https://github.com/Dezijer/horizon-licenseless/releases); if it is empty, build from source.

## Build from source

Install Rust 1.95 or newer, Git, and the native dependencies listed in the [launcher build guide](../../launcher/README.md). On Debian or Ubuntu, the upstream Linux CI uses these development packages: `libxkbcommon-x11-dev`, `libwayland-dev`, `libx11-xcb-dev`, `libfontconfig-dev`, `libvulkan-dev`, `libasound2-dev`, and `libudev-dev`.

```bash
git clone --single-branch --branch download-without-sign-in https://github.com/Dezijer/horizon-licenseless.git
cd horizon-licenseless
cargo build --release --locked --manifest-path launcher/Cargo.toml
```

Verify you can run the launcher before attempting to start a world:

```bash
./launcher/target/release/horizon-launcher --version
./launcher/target/release/horizon-launcher --help
HORIZON_LAUNCHER_NO_SELF_UPDATE=1 ./launcher/target/release/horizon-launcher
```

On Windows, run `launcher\target\release\horizon-launcher.exe`; in PowerShell set `$env:HORIZON_LAUNCHER_NO_SELF_UPDATE = '1'` before launching so the fork does not switch to the upstream binary.

## Starting the game

- Use this variant for local single-player. It does not grant access to authenticated servers or replace their sign-in requirements.
- The repository does not include Minecraft binaries or assets. Use game files you are allowed to use. Game preparation/build downloads can still require an internet connection; local play does not mean the first setup is entirely offline.
- This revision targets Minecraft **26.3**. Preparing Minecraft files for it requires **Java 25**; the Rust launcher build above does not. If the launcher asks for an existing installation, use the correct version; see its `prepare --help` for the path option. Never point an experimental build at the only copy of a world.

## If it does not start

Record your OS, branch, commit (`git rev-parse --short HEAD`), launcher version, the last command or screen, and the exact error. Use `horizon-launcher logs --launcher` if available. Remove account tokens, passwords, personal paths, IP addresses, and session files before sharing. Do not report fork-specific issues to upstream as if they were confirmed upstream bugs.

## Коротко по-русски

- Для **локальной одиночной игры без входа в Microsoft** берите ветку [`download-without-sign-in`](https://github.com/Dezijer/horizon-licenseless/tree/download-without-sign-in). `main` следует оригинальному Horizon.
- ZIP с исходниками — не установщик. Если на странице Releases нет сборки форка, соберите лаунчер командами выше.
- Бинарников Minecraft и игровых ресурсов в репозитории нет. Для первой подготовки может потребоваться интернет. Вход на серверы с проверкой аккаунта эта ветка не заменяет. Сделайте копию мира перед запуском.
