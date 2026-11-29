# ERA Office Sign — Partner broker runbook (ADR-0030)

**Status:** stub / lab  
**In-repo provider:** `LocalDevEd25519` (`crates/era-office-sign`)  
**Partner stub:** `AsanSimaPartnerStub` — fail-closed until on-prem broker URL configured.

## Lab path

1. Platform Docs → **Sign** → persists `seal` on `.erad` (LocalDev).  
2. **Re-verify** checks SHA-256 + Ed25519 over document without seal field.  
3. Honesty: **≠ CryptoPro CSP**, ≠ eIDAS full suite.

## Partner integration (ops)

1. Deploy contour broker that implements `sign(bytes) → SignatureBundle` JSON.  
2. Wire feature flag / env `ERA_SIGN_BROKER_URL` (air-gap only; no SaaS phone-home).  
3. Replace stub with HTTP client that never leaves tenant network.  
4. Keep LocalDev for CI/lab.

## Solo

Lab key file under app data (`era-office/sign-lab.key`) — no cloud KMS.
