# cybdex

> Данные рынков Solana: поиск пар и свечи, без исполнения обменов.

[![CI](https://github.com/c1cad4/cybdex/actions/workflows/ci.yml/badge.svg)](https://github.com/c1cad4/cybdex/actions/workflows/ci.yml)

[Карта экосистемы](https://github.com/c1cad4/cybOS) · [Архитектура](docs/ECOSYSTEM.md) · [Интеграция в cybOS](https://github.com/c1cad4/CybOS-demo)

## Назначение

Данные рынков Solana: поиск пар и свечи, без исполнения обменов. Этот репозиторий владеет своей областью; приложение и его UI остаются в `CybOS-demo`.

## Начать работу

Репозитории размещаются рядом в одной рабочей папке. Для полного окружения используйте `cybOS/tools/bootstrap.py` и `cybLaunch/launcher.py`; точные ревизии публикуются в lock-файлах интегратора.

```bash
cd cybdex
cargo test --locked -j 4
```

## Структура

- `src/` — публичная библиотека и её тесты.
- `Cargo.lock` — воспроизводимые зависимости.
- `docs/ECOSYSTEM.md` — границы компонента и связи.
