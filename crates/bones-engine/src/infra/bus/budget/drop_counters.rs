/// Cumulative messages rejected by one endpoint's allowances.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DropCounters {
    /// Deliveries dropped before they reached it.
    pub inbound: u64,
    /// Publishes dropped before they reached the bus.
    pub publishes: u64,
}
