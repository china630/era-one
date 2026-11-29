# Archive — Office Stage specs & wave plans

**Назначение:** выполненные stage-specs и планы волн Scenario Depth A/B/C.  
**Не канон статуса.** Живые статусы и приёмка — в корне `docs/`:

| Живой документ | Роль |
|----------------|------|
| [`../../Office-Scenario-Depth-Control.md`](../../Office-Scenario-Depth-Control.md) | направление + rollup SD/GT/SS |
| [`../../Office-Stage-Solo-Lab-Demo.md`](../../Office-Stage-Solo-Lab-Demo.md) | Solo lab checklist |
| [`../../Office-Stage-Corp-Lab-Demo.md`](../../Office-Stage-Corp-Lab-Demo.md) | Corporate demo checklist |
| [`../../Office-Stage-Solo-SKU-Distro.md`](../../Office-Stage-Solo-SKU-Distro.md) | SKU / NSIS / EV |
| [`../../Office-Stage-Solo-Brand-Brief.md`](../../Office-Stage-Solo-Brand-Brief.md) | brand slots |
| [`../../Office-Product-Readiness-Matrix.md`](../../Office-Product-Readiness-Matrix.md) | готовность продукта |
| [`../../Office-Sprint-Index.md`](../../Office-Sprint-Index.md) | индекс волн (ссылки сюда) |

## Когда удалять (не сейчас)

Архив **не чистить** сразу после переноса. Удалять файл только если:

1. Никто не ссылается (grep по репо пуст), **и**
2. Evidence/AC уже зафиксированы в Matrix / Control / signoff log, **и**
3. Прошло ≥1 крупный релиз/пилот после закрытия волны, **или** явный audit «docs debt».

До тех пор — держать здесь как evidence trail и контекст для TE/аудита.

## Содержимое

Все `Office-Stage-*.md` кроме четырёх live demo/distro файлов в корне `docs/`, плюс Wave A/B/C plans.
