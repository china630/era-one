# Как вносить изменения в ERA One

## Куда открывать pull request

База всех PR — **`dev`**. `main` — релиз: туда не открывают PR напрямую. `site-prod` содержит только собранную статику сайта и вручную не коммитится.

Если `dev` оказался предком `main` (релиз ушёл вперёд), `dev` догоняют fast-forward:

```bash
git fetch origin main dev
git merge-base --is-ancestor origin/dev origin/main
git push origin main:dev
```

Команда без `--force`. Если Git откажется, потому что это не fast-forward, историю не переписывают и не делают force-push.

## Сайт и продукт

Коммит сайта (`site/**`, site-build, site-deploy) не смешивают с продуктовым кодом. Подробности: `.cursor/rules/site-commit-isolation.mdc`.

## Приёмка

Статусы не красят зелёным без доказательства. Канон: `docs/products/ERA-Product-Acceptance-Standard.md`. Перед закрытием задачи: `pwsh -File scripts/check-acceptance-consistency.ps1`.
