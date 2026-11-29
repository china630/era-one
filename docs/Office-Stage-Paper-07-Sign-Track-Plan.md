# ERA Office — Paper Wave 07: Sign / crypto path (edition + partner)

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` executed path 2026-08-06 — Master [`Office-Stage-Paper-Master-Plan.md`](Office-Stage-Paper-Master-Plan.md)
**Evidence:** ADR-0030 · `era-office-sign` LocalDevEd25519 + partner stub fail-closed · doc `seal` field  
**Wave ID:** `PAPER-07`  
**Targets: Browser ✅ · Solo 🟡 (offline verify lite) · Corporate ✅**  
**Effort:** XL (product + partner), M (in-repo seal deepen)  
**Depends on:** Docs signature deep honesty (Wave M) · ADR-0010 license offline patterns · air-gap  
**Unblocks:** gov tender «ЭП» checkbox on paper  
**Goal contribution:** AZ/gov paper bar without claiming CryptoPro twin

---

## 1. Цель

На бумаге закрыть **путь подписи** как продуктовый трек:

1. **In-product seal (now → deepen):** document/deck seal badge + meta + re-verify UX (already lite/deep in Docs).  
2. **Partner / national path:** ASAN İmza / SİMA (or contour KMS) integration **contract** + stub interface.  
3. **Edition story:** ERA Sign (or Office+Sign) in Vision/editions YAML — status roadmap→mvp when ready.  
4. **Honesty forever:** ≠ CryptoPro CSP twin · ≠ EU eIDAS full suite unless scoped.

**Не цель:** implement full commercial CA; Windows CryptoAPI clone; VBA-signed macros.

---

## 2. As-is

| Item | Reality |
|------|---------|
| Docs | Digital signature deep honesty — seal badge + HTML meta; ≠ CryptoPro |
| Tables/Pres | weak / N/A |
| Vision | Sign mentioned post-MVP / P4 |
| Air-gap | Ed25519 license offline exists (XDR/Office modules) — pattern reusable |

---

## 3. Architecture (paper + interfaces)

```text
SignProvider trait {
  sign(bytes, key_ref) -> SignatureBundle
  verify(bytes, bundle) -> Result
}

Providers:
  - LocalDevEd25519 (lab)
  - ContourHsmStub (interface)
  - AsanSimaPartnerStub (HTTP to on-prem broker — optional, air-gap broker only)
```

Store `SignatureBundle` in native meta (`.erad` / `.erap`); export as PDF stamp annotation lite (Paper-03) optional phase-2.

---

## 4. Work packages

### P07-A — Product paper

| ID | Task | Paths | AC |
|----|------|-------|-----|
| P07-A1 | ADR-0030 Office Sign path (Accepted) | adr | providers; Never CryptoPro claim |
| P07-A2 | Update Vision + editions-office.yaml Sign row | yaml/md | |
| P07-A3 | vs-Word / Acceptance: Sign section | | |
| P07-A4 | RFQ one-pager bullets (honest) | optional docs | |

### P07-B — In-repo deepen

| ID | Task | Paths | AC |
|----|------|-------|-----|
| P07-B1 | `SignProvider` + LocalDevEd25519 | new crate or docs-engine | unit verify |
| P07-B2 | Docs UI: sign / re-verify wired to provider | `ui/docs` | |
| P07-B3 | Persist bundle in doc meta | era-docs-core | golden |
| P07-B4 | Tables/Pres: «seal file» lite optional | thin | or defer |
| P07-B5 | Solo: local key in OS keystore / file key lab — **no cloud** | | |

### P07-C — Partner stub

| ID | Task | AC |
|----|------|-----|
| P07-C1 | Trait method + config for on-prem broker URL (optional compile feature) | |
| P07-C2 | Mock broker in testdata | integration |
| P07-C3 | Runbook for partner integration | docs/runbooks or Office doc | |

### P07-D — Closeout

| ID | Task | AC |
|----|------|-----|
| P07-D1 | Matrix Sign edition row / Readiness note | |
| P07-D2 | Lab-Demo sign/re-verify | |
| P07-D3 | Control Paper-07 | |
| P07-D4 | Master executed (in-repo); partner production may stay `[~]` | |

---

## 5. Exit checklist (in-repo definition of done)

- [x] ADR-0030 Accepted  
- [x] LocalDev sign + verify roundtrip test PASS — `era-office-sign` + `seal_persist`  
- [x] Docs UI sign/re-verify — `wave_paper07.js` (+ Solo `solo_sign_bytes`)  
- [x] Vision/editions updated — LocalDev path noted; `era-sign` stays roadmap for partner  
- [x] Honesty ≠ CryptoPro still explicit  
- [x] Partner stub **or** explicit backlog ticket linked — [`Office-Sign-Partner-Broker.md`](runbooks/Office-Sign-Partner-Broker.md)  

Partner production go-live is **out of wave exit** (ops).

**Remediation closeout:** 2026-08-06 — R07.

---

## 6. Risks

| Risk | Mitigation |
|------|------------|
| Legal/compliance overpromise | ADR honesty section mandatory |
| Key management nightmare | Lab keys only; prod = partner |
| Air-gap phone-home | Forbid SaaS sign APIs |

---

## 7. Handoff

Paper-04 headers may show seal line. Paper-10 ga may require Sign lab demo optional.
## Evidence closeout

Executed 2026-08-06 as part of Paper Master Program. See Master + Office-Paper-GA-Checklist.
