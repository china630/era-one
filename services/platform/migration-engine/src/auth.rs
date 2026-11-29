//! JWT principal + license gate (H3) — parity with tables-engine lite.
//! Legacy `ERA_MIGRATE_BEARER` exact-match still honored when JWT secret unset (dev).

use axum::http::{header, HeaderMap, StatusCode};
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use serde::{Deserialize, Serialize};

const DEV_JWT_SECRET: &str = "dev-only-change-in-prod";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub tenant_id: String,
    #[serde(default)]
    pub email: String,
    pub exp: i64,
}

#[derive(Debug, Clone)]
pub struct Principal {
    pub tenant_id: String,
    pub user_id: String,
}

fn production_like() -> bool {
    env_truthy("ERA_LICENSE_STRICT")
        || env_truthy("ERA_PRODUCTION")
        || env_truthy("ERA_ENV_PRODUCTION")
        || std::env::var("ERA_ENV")
            .map(|v| v.eq_ignore_ascii_case("production"))
            .unwrap_or(false)
}

fn env_truthy(k: &str) -> bool {
    matches!(
        std::env::var(k).ok().as_deref(),
        Some("1") | Some("true") | Some("yes")
    )
}

pub fn jwt_secret_from_env() -> Vec<u8> {
    let raw = std::env::var("ERA_IDENTITY_JWT_SECRET").unwrap_or_default();
    if production_like() {
        if raw.is_empty() || raw == DEV_JWT_SECRET {
            eprintln!(
                "era-migration-engine: ERA_IDENTITY_JWT_SECRET missing or default in production — JWT auth disabled (401)"
            );
            return Vec::new();
        }
        return raw.into_bytes();
    }
    if raw.is_empty() {
        DEV_JWT_SECRET.as_bytes().to_vec()
    } else {
        raw.into_bytes()
    }
}

/// Prefer JWT when `use_jwt` is true; else legacy static Bearer.
pub fn authorize(
    headers: &HeaderMap,
    jwt_secret: &[u8],
    legacy_bearer: Option<&str>,
    use_jwt: bool,
) -> Result<Principal, StatusCode> {
    if use_jwt {
        return principal_from_headers(headers, jwt_secret);
    }
    let token = require_bearer(headers, legacy_bearer)?;
    Ok(Principal {
        tenant_id: "legacy".into(),
        user_id: token,
    })
}

pub fn principal_from_headers(headers: &HeaderMap, secret: &[u8]) -> Result<Principal, StatusCode> {
    let auth = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let token = auth
        .strip_prefix("Bearer ")
        .or_else(|| auth.strip_prefix("bearer "))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    if secret.is_empty() {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;
    validation.set_required_spec_claims(&["exp"]);
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret),
        &validation,
    )
    .map_err(|_| StatusCode::UNAUTHORIZED)?;
    if data.claims.tenant_id.is_empty() || data.claims.sub.is_empty() {
        return Err(StatusCode::UNAUTHORIZED);
    }
    Ok(Principal {
        tenant_id: data.claims.tenant_id,
        user_id: data.claims.sub,
    })
}

pub fn bearer_from_env() -> Option<String> {
    std::env::var("ERA_MIGRATE_BEARER")
        .ok()
        .filter(|s| !s.is_empty())
}

pub fn require_bearer(headers: &HeaderMap, expected: Option<&str>) -> Result<String, StatusCode> {
    let auth = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let token = auth
        .strip_prefix("Bearer ")
        .or_else(|| auth.strip_prefix("bearer "))
        .ok_or(StatusCode::UNAUTHORIZED)?
        .trim();
    if token.is_empty() {
        return Err(StatusCode::UNAUTHORIZED);
    }
    if let Some(exp) = expected {
        if token != exp {
            return Err(StatusCode::FORBIDDEN);
        }
    }
    Ok(token.to_string())
}

pub fn license_from_env() -> bool {
    match std::env::var("ERA_MIGRATE_LICENSE_OK") {
        Ok(v) => !(v == "0" || v.eq_ignore_ascii_case("false") || v.eq_ignore_ascii_case("no")),
        Err(_) => {
            // Align with tables-engine: deny in production-like unless explicitly ok.
            if production_like() {
                env_truthy("ERA_MIGRATE_LICENSE_OK")
                    || std::env::var("ERA_OFFICE_LICENSE_OK")
                        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                        .unwrap_or(false)
            } else {
                true
            }
        }
    }
}

/// Use JWT path when `ERA_MIGRATE_AUTH=jwt` or identity secret explicitly set.
pub fn use_jwt_from_env() -> bool {
    match std::env::var("ERA_MIGRATE_AUTH")
        .ok()
        .map(|s| s.to_ascii_lowercase())
    {
        Some(s) if s == "jwt" || s == "identity" => true,
        Some(s) if s == "bearer" || s == "legacy" => false,
        _ => std::env::var("ERA_IDENTITY_JWT_SECRET")
            .ok()
            .filter(|s| !s.is_empty())
            .is_some(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jsonwebtoken::{encode, EncodingKey, Header};

    fn hdr(tok: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert(
            header::AUTHORIZATION,
            format!("Bearer {tok}").parse().unwrap(),
        );
        h
    }

    #[test]
    fn accepts_valid_jwt() {
        let secret = b"s";
        let claims = Claims {
            sub: "u1".into(),
            tenant_id: "t1".into(),
            email: String::new(),
            exp: chrono_like_exp(3600),
        };
        let tok = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret),
        )
        .unwrap();
        let p = principal_from_headers(&hdr(&tok), secret).unwrap();
        assert_eq!(p.user_id, "u1");
        assert_eq!(p.tenant_id, "t1");
    }

    fn chrono_like_exp(secs: i64) -> i64 {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64
            + secs
    }
}
