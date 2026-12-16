# Horizon Licenseless

Форк [Horizon](https://github.com/horizon-rust/horizon) для **локальной одиночной игры без входа в Microsoft**. Ты на ветке `download-without-sign-in`. Ветка [`main`](https://github.com/Dezijer/horizon-licenseless/tree/main) следует оригинальному Horizon.

**[Сборка и первый запуск](docs/fork/GETTING-STARTED.md)** · [ZIP с исходниками](https://github.com/Dezijer/horizon-licenseless/archive/refs/heads/download-without-sign-in.zip) · [Релизы форка](https://github.com/Dezijer/horizon-licenseless/releases)

## Что понадобится

- Если в **Releases** нет опубликованной сборки, собери лаунчер сам. ZIP с исходниками не является установщиком.
- Форк не включает игровые бинарники и ресурсы. Используй файлы Minecraft, которыми вправе пользоваться. Сборка лаунчера требует Rust; подготовка Minecraft 26.3 требует Java 25 и может требовать интернета.
- Локальный профиль не даёт доступ к серверам, которые требуют авторизацию. Перед первым запуском сохрани копию существующего мира.

Инструкция содержит команду сборки, проверку запуска и список сведений, которые помогут разобраться с ошибкой.

## Авторы и лицензия

Оригинальный Horizon основал [Ludovic Marie](https://lu4ovic.com). Его развивают команда Horizon и [участники проекта](https://github.com/horizon-rust/horizon/graphs/contributors), включая [участников периода GitLab](docs/gitlab-period-credits.md).

Код Horizon распространяется по [GNU LGPL 3.0 или более поздней версии](LICENSE). Код, выпущенный до перехода с MIT, также доступен по [MIT](LICENSES/MIT.txt). Сторонние компоненты сохраняют свои [лицензии](THIRD_PARTY_NOTICES.md).

Horizon Licenseless — неофициальный проект, не связанный с Mojang или Microsoft. Minecraft и его ресурсы принадлежат их правообладателям. [Minecraft EULA](https://www.minecraft.net/en-us/eula)
