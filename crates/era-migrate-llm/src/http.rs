//! E4: On-prem HTTP adapter — localhost only (no egress).

use serde::{Deserialize, Serialize};

use crate::prompt::build_prompt;
use crate::{LlmError, LlmRewrite, RewritePayload, RewriteRequest};

/// Reject any URL that is not loopback HTTP(S).
pub fn assert_on_prem_url(url: &str) -> Result<(), LlmError> {
    let u = url.trim();
    if u.is_empty() {
        return Err(LlmError::ForbiddenUrl("empty".into()));
    }
    let lower = u.to_ascii_lowercase();
    let rest = if let Some(r) = lower.strip_prefix("https://") {
        r
    } else if let Some(r) = lower.strip_prefix("http://") {
        r
    } else {
        return Err(LlmError::ForbiddenUrl(
            "only http(s) to loopback allowed".into(),
        ));
    };
    let hostport = rest.split('/').next().unwrap_or("");
    let host = hostport
        .split('@')
        .next_back()
        .unwrap_or(hostport)
        .split(':')
        .next()
        .unwrap_or("");
    // strip IPv6 brackets
    let host = host.trim_start_matches('[').trim_end_matches(']');
    match host {
        "127.0.0.1" | "localhost" | "::1" => Ok(()),
        other => Err(LlmError::ForbiddenUrl(format!(
            "host `{other}` is not loopback — refuse egress"
        ))),
    }
}

#[derive(Debug, Clone)]
pub struct OnPremHttpLlm {
    pub endpoint: String,
    pub timeout_ms: u64,
}

impl OnPremHttpLlm {
    pub fn new(endpoint: impl Into<String>) -> Result<Self, LlmError> {
        let endpoint = endpoint.into();
        assert_on_prem_url(&endpoint)?;
        Ok(Self {
            endpoint,
            timeout_ms: 30_000,
        })
    }
}

#[derive(Serialize)]
struct HttpReqBody {
    prompt: String,
    eom_version: String,
    module_name: String,
    proc_name: String,
}

#[derive(Deserialize)]
struct HttpRespBody {
    #[serde(default)]
    typescript: String,
    #[serde(default)]
    text: String,
    #[serde(default)]
    model_id: String,
}

impl LlmRewrite for OnPremHttpLlm {
    fn rewrite(&self, req: &RewriteRequest) -> Result<RewritePayload, LlmError> {
        assert_on_prem_url(&self.endpoint)?;
        let prompt = build_prompt(req);
        let body = HttpReqBody {
            prompt,
            eom_version: req.eom_version.clone(),
            module_name: req.module_name.clone(),
            proc_name: req.proc_name.clone(),
        };
        let agent = ureq::AgentBuilder::new()
            .timeout(std::time::Duration::from_millis(self.timeout_ms))
            .build();
        let resp = agent
            .post(&self.endpoint)
            .send_json(serde_json::to_value(&body).map_err(|e| LlmError::Transport(e.to_string()))?)
            .map_err(|e| LlmError::Transport(e.to_string()))?;
        let parsed: HttpRespBody = resp
            .into_json()
            .map_err(|e| LlmError::BadResponse(e.to_string()))?;
        let code = if !parsed.typescript.trim().is_empty() {
            parsed.typescript
        } else {
            parsed.text
        };
        if code.trim().is_empty() {
            return Err(LlmError::BadResponse("empty typescript".into()));
        }
        Ok(RewritePayload::Typescript {
            code,
            model_id: if parsed.model_id.is_empty() {
                "onprem".into()
            } else {
                parsed.model_id
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_loopback() {
        assert!(assert_on_prem_url("http://127.0.0.1:8080/v1").is_ok());
        assert!(assert_on_prem_url("http://localhost:11434/api").is_ok());
        assert!(assert_on_prem_url("http://[::1]:9000/").is_ok());
    }

    #[test]
    fn rejects_egress() {
        assert!(assert_on_prem_url("https://api.openai.com/v1").is_err());
        assert!(assert_on_prem_url("http://10.0.0.5/llm").is_err());
        assert!(assert_on_prem_url("http://evil.example/").is_err());
    }
}
