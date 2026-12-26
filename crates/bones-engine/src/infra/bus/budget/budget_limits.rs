/// Per-frame message allowances for one untrusted endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BudgetLimits {
    /// Messages delivered to it in one frame.
    pub max_inbound: u32,
    /// Messages it publishes in one frame.
    pub max_publishes: u32,
}

impl Default for BudgetLimits {
    fn default() -> Self {
        Self {
            max_inbound: 1_024,
            max_publishes: 1_024,
        }
    }
}
