# ADR-0030: ERA Office Sign / crypto path

**Дата:** 2026-08-06  
**Статус:** Accepted  
**Связано:** ADR-0010 (offline license Ed25519) · ADR-0026 (Office dual-target) · PAPER-07

## Контекст

Гос/AZ сценарии требуют «ЭП» на бумаге. Нельзя обещать CryptoPro CSP twin или полный eIDAS suite в v1.

## Решение

1. **In-product seal** через `SignProvider` trait (`crates/era-office-sign`).  
2. **LocalDevEd25519** — lab/air-gap path (SHA-256 content → Ed25519); ключи только локально.  
3. **Partner stubs** (`AsanSimaPartnerStub`, ContourHsmStub) — fail-closed до on-prem broker.  
4. Bundle хранится в meta `.erad` / `.erap`; PDF stamp — phase-2.  
5. Edition story: Sign track в Vision/checklist; **не** claim CryptoPro.

## Последствия

- TE/RFQ: честный путь «LocalDev + partner contract».  
- Solo: Class C + local key file/OS keystore later.  
- Forbidden: cloud signing SaaS phone-home.
