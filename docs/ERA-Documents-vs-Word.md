# ERA Documents vs Microsoft Word — honest limits

**Дата:** 6 августа 2026 г.  
**Издание:** ERA Documents (`.erad`) · Platform + Solo  
**ADR:** [`0026`](adr/0026-sovereign-office-engine.md) · collab [`0028`](adr/0028-office-collaboration-classes.md) · PDF [`0029`](adr/0029-office-pdf-pipeline.md) · Sign [`0030`](adr/0030-office-sign-providers.md)

## Позиционирование

Суверенный block editor **в контуре** — **не** Word twin (layout engine / footnotes / OMML / VBA).

## Collaboration

| Mode | Reality |
|------|---------|
| Platform | **ADR-0028 Class B** — WS OpLog fan-out, last-write lab; presence |
| Solo | **Class C** — single-writer local; no live co-edit peers |

## Layout (PAPER-04)

Header/footer + page-number tokens in model/PDF; section orientation/margins lite.  
**≠** Word sections / pagination twin.

## Sign (PAPER-07)

LocalDev Ed25519 seal — **≠** CryptoPro production.

## Hybrid (PAPER-09)

Save/Open Drive v1 when token + server_url; fail-closed Class C otherwise.
