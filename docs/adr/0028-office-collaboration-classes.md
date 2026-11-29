# ADR-0028: Office Collaboration Classes (A/B/C)

**Статус:** Accepted  
**Дата:** 6 августа 2026 г.  
**Контекст:** После H2H Docs/Tables/Pres нужны единые честные ярлыки co-edit (не CRDT/Excel OT claim).  
**Связано:** [`ADR-0026`](0026-sovereign-office-engine.md) O-H-1 · Paper-02 · Control §2

---

## 1. Решение

| Class | Meaning | Products (Platform) | Solo |
|-------|---------|---------------------|------|
| **A** | Fan-out last-write lab — server append / last writer on same atom; peers see ops; no merge algebra | Tables · Presentations (after PAPER-01) | N/A → **C** |
| **B** | OpLog + insert OT lite — concurrent inserts preserved; limited range transform | Documents | N/A → **C** |
| **C** | Single-writer local — no peer channel | — | All Solo SKUs |

Wire: HTTP/WS hello or header `x-era-sync-class: A|B|C` and/or JSON `sync_class`.  
Human banner via `EraCollabHonesty` in `ui/office-shell`.

## 2. Не обещаем

- Excel OT / Google Live quality  
- Full Yjs/Automerge CRDT (design intent retained in ADR-0026; runtime = OpLog classes)  
- Presence SaaS phone-home  

## 3. Consequences

- Product-Readiness / TE cite classes, not «CRDT ready».  
- Presentations without WS remain undocumented as A until PAPER-01.  
- Changing class requires ADR amendment.
