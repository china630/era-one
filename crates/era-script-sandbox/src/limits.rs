//! Deny-by-default resource limits (air-gap sandbox).

#[derive(Debug, Clone)]
pub struct SandboxLimits {
    pub max_ops: u64,
    pub max_loop_iters: u64,
}

impl Default for SandboxLimits {
    fn default() -> Self {
        Self {
            max_ops: 100_000,
            max_loop_iters: 50_000,
        }
    }
}
