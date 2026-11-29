//! R07 — seal persist golden: sign payload without seal, attach seal, roundtrip .erad JSON, verify.

use era_docs_core::EradDocument;
use era_office_sign::{LocalDevEd25519, SignProvider, verify_bundle};

#[test]
fn seal_persist_golden_roundtrip() {
    let mut doc = EradDocument::empty();
    doc.id = "seal-golden".into();
    doc.blocks[0].inlines[0].text = "Order for signature".into();
    doc.seal = None;

    let payload = serde_json::to_vec(&doc).expect("serialize unsigned");
    let mut seed = [0u8; 32];
    seed[..8].copy_from_slice(b"gold-key");
    let provider = LocalDevEd25519::from_seed(seed);
    let bundle = provider.sign(&payload).expect("sign");
    doc.seal = Some(serde_json::to_value(&bundle).expect("seal json"));

    let erad = serde_json::to_vec(&doc).expect("serialize sealed");
    let reloaded: EradDocument = serde_json::from_slice(&erad).expect("reload .erad");
    assert!(reloaded.seal.is_some());
    let seal_v = reloaded.seal.clone().unwrap();
    let bundle2: era_office_sign::SignatureBundle =
        serde_json::from_value(seal_v).expect("bundle");

    let mut check = reloaded;
    check.seal = None;
    let payload2 = serde_json::to_vec(&check).expect("unsigned again");
    assert_eq!(payload, payload2, "canonical unsigned payload must be stable");
    verify_bundle(&payload2, &bundle2).expect("verify after persist");
}
