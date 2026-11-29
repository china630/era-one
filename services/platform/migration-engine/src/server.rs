//! HTTP surface: healthz + POST /api/v1/migrate/vba

use std::sync::Arc;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use era_migrate_emit::{emit_module_with_prelude, link_udf_hits, ManifestUdf};
use era_migrate_llm::{apply_llm_pass, DisabledLlm, MockLlmRewrite};
use era_om_map::lower_module_eom;
use era_vba_ast::parse_module;
use era_vba_extract::extract_xlsm_bytes;
use era_vba_form::{bundle_entry, parse_frm};
use serde::{Deserialize, Serialize};
use tokio::net::TcpListener;

use crate::auth::{
    authorize, bearer_from_env, jwt_secret_from_env, license_from_env, use_jwt_from_env,
};

#[derive(Clone)]
pub struct AppState {
    pub license_ok: bool,
    pub bearer: Option<String>,
    pub jwt_secret: Vec<u8>,
    pub use_jwt: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            license_ok: license_from_env(),
            bearer: bearer_from_env(),
            jwt_secret: jwt_secret_from_env(),
            use_jwt: use_jwt_from_env(),
        }
    }
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/healthz", get(healthz))
        .route("/api/v1/migrate/vba", post(migrate_vba))
        .with_state(Arc::new(state))
}

async fn healthz() -> impl IntoResponse {
    Json(serde_json::json!({
        "ok": true,
        "service": "era-migration-engine",
        "honesty": "migrate-only; no VBA execute",
    }))
}

#[derive(Debug, Deserialize)]
pub struct MigrateRequest {
    /// Base64 of .xlsm / .bas bytes
    pub source_b64: String,
    #[serde(default = "default_filename")]
    pub filename: String,
    /// Optional FormIR `.frm` sources (name → text)
    #[serde(default)]
    pub forms: Vec<FormInput>,
    /// `null` / omit = off; `"mock"` = MockLlmRewrite
    #[serde(default)]
    pub llm: Option<String>,
}

fn default_filename() -> String {
    "source.xlsm".into()
}

#[derive(Debug, Deserialize)]
pub struct FormInput {
    pub name: String,
    pub source: String,
}

#[derive(Debug, Serialize)]
pub struct MigrateResponse {
    pub honesty: &'static str,
    pub manifest: serde_json::Value,
    pub modules: Vec<ModuleOut>,
    pub forms: Vec<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow_vba_blob_b64: Option<String>,
    pub diagnostics: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct ModuleOut {
    pub name: String,
    pub typescript: String,
}

async fn migrate_vba(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<MigrateRequest>,
) -> Result<Json<MigrateResponse>, StatusCode> {
    let _principal = authorize(
        &headers,
        &state.jwt_secret,
        state.bearer.as_deref(),
        state.use_jwt,
    )?;
    if !state.license_ok {
        return Err(StatusCode::PAYMENT_REQUIRED);
    }

    let bytes = base64::engine::general_purpose::STANDARD
        .decode(req.source_b64.trim())
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    let lower_name = req.filename.to_ascii_lowercase();
    let (modules_src, shadow, hits) = if lower_name.ends_with(".bas") {
        let text = String::from_utf8(bytes).map_err(|_| StatusCode::BAD_REQUEST)?;
        let name = std::path::Path::new(&req.filename)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Module")
            .to_string();
        (vec![(name, text)], None, vec![])
    } else {
        let bundle = extract_xlsm_bytes(&bytes, &req.filename).map_err(|_| StatusCode::BAD_REQUEST)?;
        let mods = bundle
            .modules
            .into_iter()
            .map(|m| (m.name, m.source))
            .collect();
        (
            mods,
            bundle.shadow_vba_blob_b64,
            bundle.workbook.udf_formula_hits,
        )
    };

    let use_mock = req.llm.as_deref() == Some("mock");
    let mut out_modules = Vec::new();
    let mut all_udfs = Vec::new();
    let mut events = Vec::new();
    let mut diagnostics = Vec::new();
    let mut loc_total = 0usize;
    let mut loc_resolved = 0usize;

    for (name, src) in modules_src {
        let ast = parse_module(&name, &src).map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
        let mut lowered = lower_module_eom(&ast);
        if use_mock {
            let _ = apply_llm_pass(&mut lowered.ir, &MockLlmRewrite);
        } else {
            let _ = apply_llm_pass(&mut lowered.ir, &DisabledLlm);
        }
        let emit = emit_module_with_prelude(&lowered.ir);
        loc_total += lowered.coverage.loc_total;
        loc_resolved += lowered.coverage.loc_resolved;
        diagnostics.extend(lowered.ir.diagnostics.clone());
        for u in &lowered.ir.udfs {
            all_udfs.push(ManifestUdf {
                excel_name: u.excel_name.clone(),
                export: u.export.clone(),
            });
        }
        for e in &lowered.ir.events {
            events.push(serde_json::json!({
                "source": e.source,
                "sheet": e.sheet,
                "event": e.event,
                "handler": e.handler,
            }));
        }
        out_modules.push(ModuleOut {
            name,
            typescript: emit.typescript,
        });
    }

    let mut forms_out = Vec::new();
    for f in &req.forms {
        let ir = parse_frm(&f.name, &f.source).map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
        let entry = bundle_entry(ir, Some(f.name.clone()));
        forms_out.push(serde_json::to_value(entry).unwrap());
    }

    let links = link_udf_hits(&hits, &all_udfs);
    let pct = if loc_total == 0 {
        100.0
    } else {
        loc_resolved as f64 * 100.0 / loc_total as f64
    };
    let manifest = serde_json::json!({
        "eom_version": "1.0",
        "module_name": req.filename,
        "coverage_pct": pct,
        "loc_total": loc_total,
        "loc_resolved": loc_resolved,
        "udfs": all_udfs,
        "events": events,
        "udf_formula_hits": hits,
        "udf_formula_links": links,
        "forms": forms_out.clone(),
    });

    Ok(Json(MigrateResponse {
        honesty: "ERA Script migration only — VBA runtime never (ADR-0032)",
        manifest,
        modules: out_modules,
        forms: forms_out,
        shadow_vba_blob_b64: shadow,
        diagnostics,
    }))
}

pub async fn serve(addr: std::net::SocketAddr, state: AppState) -> anyhow::Result<()> {
    let app = router(state);
    let listener = TcpListener::bind(addr).await?;
    tracing::info!("era-migration-engine listening on {addr}");
    axum::serve(listener, app).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use era_vba_extract::lab_xlsm::build_lab_xlsm;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn state_ok() -> AppState {
        AppState {
            license_ok: true,
            bearer: Some("test-token".into()),
            jwt_secret: b"s".to_vec(),
            use_jwt: false, // legacy bearer path for existing tests
        }
    }

    #[tokio::test]
    async fn healthz_ok() {
        let app = router(state_ok());
        let res = app
            .oneshot(Request::builder().uri("/healthz").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn migrate_requires_auth() {
        let app = router(state_ok());
        let body = serde_json::json!({
            "source_b64": "",
            "filename": "x.bas"
        });
        let res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/migrate/vba")
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn migrate_bas_ok() {
        let app = router(state_ok());
        let src = b"Public Sub Hi()\nEnd Sub\n";
        let b64 = base64::engine::general_purpose::STANDARD.encode(src);
        let body = serde_json::json!({
            "source_b64": b64,
            "filename": "Hi.bas"
        });
        let res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/migrate/vba")
                    .header("content-type", "application/json")
                    .header("Authorization", "Bearer test-token")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert!(v["honesty"].as_str().unwrap().contains("never"));
        assert_eq!(v["modules"].as_array().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn migrate_xlsm_with_form() {
        let xlsm = build_lab_xlsm(
            &["Data"],
            &[(
                "Module1",
                "Public Sub ShowExportForm()\n    frmExport.Show\nEnd Sub\n",
            )],
        )
        .unwrap();
        let b64 = base64::engine::general_purpose::STANDARD.encode(&xlsm);
        let frm = r#"Begin Form frmExport
  Caption = "Export"
  Control CommandButton cmdOk Caption="OK"
End"#;
        let app = router(state_ok());
        let body = serde_json::json!({
            "source_b64": b64,
            "filename": "demo.xlsm",
            "forms": [{ "name": "frmExport.frm", "source": frm }]
        });
        let res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/migrate/vba")
                    .header("content-type", "application/json")
                    .header("Authorization", "Bearer test-token")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert!(v["shadow_vba_blob_b64"].as_str().is_some());
        assert_eq!(v["forms"].as_array().unwrap().len(), 1);
        let ts = v["modules"][0]["typescript"].as_str().unwrap();
        assert!(ts.contains("openModal"), "{ts}");
    }

    #[tokio::test]
    async fn license_denied() {
        let app = router(AppState {
            license_ok: false,
            bearer: Some("test-token".into()),
            jwt_secret: b"s".to_vec(),
            use_jwt: false,
        });
        let b64 = base64::engine::general_purpose::STANDARD.encode(b"Sub A()\nEnd Sub\n");
        let body = serde_json::json!({ "source_b64": b64, "filename": "A.bas" });
        let res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/migrate/vba")
                    .header("content-type", "application/json")
                    .header("Authorization", "Bearer test-token")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::PAYMENT_REQUIRED);
    }
}
