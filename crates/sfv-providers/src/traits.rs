use async_trait::async_trait;
use sfv_core::Offer;

use crate::error::ProviderError;

#[derive(Debug, Clone)]
pub struct ProviderHealthReport {
    pub ok: bool,
    pub latency_ms: u64,
    pub message: String,
}

#[async_trait]
pub trait OfferProvider: Send + Sync {
    fn id(&self) -> &'static str;
    fn display_name(&self) -> &'static str;
    fn requires_api_key(&self) -> bool;
    fn is_configured(&self) -> bool;
    fn rate_limit_note(&self) -> &'static str;
    fn default_interval_minutes(&self) -> u32 {
        120
    }
    async fn fetch_offers(&self, region: &str) -> Result<Vec<Offer>, ProviderError>;
    async fn health_check(&self, region: &str) -> Result<ProviderHealthReport, ProviderError>;
}
