use std::sync::OnceLock;
use std::time::Instant;

use async_trait::async_trait;
use chrono::Utc;
use quick_xml::events::Event;
use quick_xml::Reader;
use regex::Regex;
use reqwest::Client;
use sfv_core::{
    classify_offer, url_guard::validate_feed_url, ClassificationInput, Offer, OfferStatus,
    OwnershipStatus, RegionalAvailability,
};

use crate::error::ProviderError;
use crate::http::{build_http_client, get_with_retry};
use crate::traits::{OfferProvider, ProviderHealthReport};

static FEED_APP_RE: OnceLock<Option<Regex>> = OnceLock::new();

fn feed_app_re() -> Option<&'static Regex> {
    FEED_APP_RE
        .get_or_init(|| Regex::new(r"store\.steampowered\.com/app/(\d+)").ok())
        .as_ref()
}

#[derive(Debug, Clone)]
pub struct AuthorizedFeedProvider {
    client: Client,
    feed_urls: Vec<String>,
}

impl AuthorizedFeedProvider {
    pub fn new(feed_urls: Vec<String>) -> Result<Self, ProviderError> {
        Ok(Self {
            client: build_http_client(15)?,
            feed_urls,
        })
    }

    pub fn parse_rss_xml(&self, xml: &str) -> Result<Vec<Offer>, ProviderError> {
        let mut reader = Reader::from_str(xml);
        reader.config_mut().trim_text(false);
        reader.config_mut().allow_dangling_amp = true;
        reader.config_mut().check_end_names = false;

        let mut offers = Vec::new();
        let mut in_item = false;
        let mut current_tag = String::new();
        let mut title = String::new();
        let mut link = String::new();
        let mut desc = String::new();
        let now = Utc::now();

        loop {
            match reader.read_event() {
                Ok(Event::Start(e)) => {
                    let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                    if name.eq_ignore_ascii_case("item") || name.eq_ignore_ascii_case("entry") {
                        in_item = true;
                        title.clear();
                        link.clear();
                        desc.clear();
                    } else if in_item {
                        current_tag = name;
                    }
                }
                Ok(Event::Text(ref t)) => {
                    if in_item {
                        if let Ok(cow) = t.xml10_content() {
                            let decoded = cow.into_owned();
                            match current_tag.as_str() {
                                "title" => title.push_str(&decoded),
                                "link" => link.push_str(&decoded),
                                "description" | "summary" => desc.push_str(&decoded),
                                _ => {}
                            }
                        }
                    }
                }
                Ok(Event::CData(e)) => {
                    if in_item {
                        let text = String::from_utf8_lossy(e.as_ref()).to_string();
                        match current_tag.as_str() {
                            "title" => title.push_str(&text),
                            "link" => link.push_str(&text),
                            "description" | "summary" => desc.push_str(&text),
                            _ => {}
                        }
                    }
                }
                Ok(Event::Empty(e)) => {
                    if in_item && e.name().as_ref().eq_ignore_ascii_case(b"link") {
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref().eq_ignore_ascii_case(b"href") {
                                if let Ok(val) =
                                    attr.normalized_value(quick_xml::XmlVersion::Explicit1_0)
                                {
                                    link = val.into_owned();
                                } else {
                                    link = String::from_utf8_lossy(&attr.value).to_string();
                                }
                            }
                        }
                    }
                }
                Ok(Event::End(e)) => {
                    let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                    if name.eq_ignore_ascii_case("item") || name.eq_ignore_ascii_case("entry") {
                        in_item = false;
                        if let Some(offer) = build_feed_offer(self.id(), &title, &link, &desc, now)
                        {
                            offers.push(offer);
                        }
                    }
                    current_tag.clear();
                }
                Ok(Event::Eof) => break,
                Err(e) => return Err(ProviderError::Parse(e.to_string())),
                _ => {}
            }
        }

        Ok(offers)
    }
}

fn build_feed_offer(
    provider_id: &str,
    title: &str,
    link: &str,
    desc: &str,
    now: chrono::DateTime<Utc>,
) -> Option<Offer> {
    let app_id = feed_app_re()
        .and_then(|re| re.captures(link))
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<u32>().ok())?;
    let class = classify_offer(&ClassificationInput {
        title,
        description: desc,
        instructions: "",
        content_type: "game",
        provider_type_hint: "feed",
        is_permanently_free_base: false,
        original_price_cents: None,
        current_price_cents: None,
        discount_percent: None,
        is_steam_direct_url: link.starts_with("https://store.steampowered.com/"),
    });
    Some(Offer {
        id: format!("feed-app-{app_id}"),
        steam_app_id: Some(app_id),
        steam_package_id: None,
        steam_bundle_id: None,
        title: title.to_string(),
        description: desc.to_string(),
        publisher: None,
        developer: None,
        content_type: "game".to_string(),
        category: class.category,
        original_price_cents: None,
        current_price_cents: None,
        currency: None,
        discount_percent: None,
        starts_at: Some(now),
        expires_at: None,
        store_url: link.to_string(),
        image_url: None,
        source_provider: provider_id.to_string(),
        regional_availability: RegionalAvailability::Global,
        ownership_status: OwnershipStatus::Unknown,
        required_base_app_id: None,
        status: OfferStatus::Unverified,
        last_verified_at: None,
        verification_status: class.verification,
        first_seen_at: now,
        updated_at: now,
    })
}

#[async_trait]
impl OfferProvider for AuthorizedFeedProvider {
    fn id(&self) -> &'static str {
        "authorized_feeds"
    }

    fn display_name(&self) -> &'static str {
        "Authorized RSS/JSON Feeds"
    }

    fn requires_api_key(&self) -> bool {
        false
    }

    fn is_configured(&self) -> bool {
        !self.feed_urls.is_empty()
    }

    fn rate_limit_note(&self) -> &'static str {
        "User-configured HTTPS publisher feeds only (SSRF protected)"
    }

    async fn fetch_offers(&self, _region: &str) -> Result<Vec<Offer>, ProviderError> {
        if self.feed_urls.is_empty() {
            return Err(ProviderError::NotConfigured);
        }
        let mut all = Vec::new();
        for raw_url in &self.feed_urls {
            let valid = validate_feed_url(raw_url)?;
            let resp = get_with_retry(&self.client, valid.as_str(), None, 1).await?;
            let text = resp.text().await?;
            all.extend(self.parse_rss_xml(&text)?);
        }
        Ok(all)
    }

    async fn health_check(&self, _region: &str) -> Result<ProviderHealthReport, ProviderError> {
        if self.feed_urls.is_empty() {
            return Err(ProviderError::NotConfigured);
        }
        let start = Instant::now();
        let valid = validate_feed_url(&self.feed_urls[0])?;
        let resp = get_with_retry(&self.client, valid.as_str(), None, 0).await?;
        let elapsed = u64::try_from(start.elapsed().as_millis()).unwrap_or(0);
        Ok(ProviderHealthReport {
            ok: resp.status().is_success(),
            latency_ms: elapsed,
            message: format!("HTTP {}", resp.status().as_u16()),
        })
    }
}
