//! Archive.org Internet Archive Metadata API source.
//!
//! Ingests metadata-only records from `archive.org/details/Bali`
//! (~3,000 Balinese lontar scans from the Dwijendra Foundation
//! digitization project). Does not attempt OCR or fulltext extraction;
//! Balinese-script OCR is not production-grade.
//!
//! Scope: metadata only. Output: [`DocClass::Metadata`] records for
//! downstream entity seeding in BKG.
//!
//! Implements `SourceAdapter` trait defined in task 4.8.
//! Part of v0.8.0 (tasks 11.1–11.16 in TODO.md).

use kekawa_core::{CulturalSensitivity, DocClass, LicenseStatus};
use serde::Deserialize;
use std::time::Duration;

/// IA Scrape API — collection enumeration with cursor-based pagination.
#[allow(dead_code)]
const IA_SCRAPE_URL: &str = "https://archive.org/services/search/v1/scrape";

/// IA Metadata API — per-item metadata retrieval.
#[allow(dead_code)]
const IA_METADATA_URL: &str = "https://archive.org/metadata/";

/// Target collection identifier.
pub const COLLECTION: &str = "Bali";

/// Conservative default rate limit, well under IA's documented thresholds.
/// See task 11.11.
pub const DEFAULT_MIN_INTERVAL: Duration = Duration::from_millis(2_500);

/// Raw per-item metadata as returned by the IA metadata endpoint.
///
/// Only the fields Kekawa consumes are deserialized. IA returns many more
/// that are intentionally ignored here — add them when a concrete need
/// arises, not preemptively.
#[derive(Debug, Clone, Deserialize)]
pub struct IaItem {
    pub identifier: String,
    pub title: Option<String>,
    pub date: Option<String>,
    pub contributor: Option<String>,
    pub mediatype: Option<String>,

    #[serde(rename = "licenseurl")]
    pub license_url: Option<String>,

    /// "possible-copyright-status" or similar narrative field; IA uses this
    /// for items like "believed not in copyright" that lack a formal license.
    #[serde(rename = "possible-copyright-status")]
    pub copyright_status: Option<String>,

    #[serde(default)]
    pub subject: Vec<String>,

    #[serde(default)]
    pub language: Vec<String>,

    pub collection: Option<Vec<String>>,
}

impl IaItem {
    /// Map IA's loose license signals to Kekawa's [`LicenseStatus`]. See task 11.6.
    ///
    /// Policy:
    /// - Explicit CC URLs → mapped variant
    /// - `publicdomain/mark` or `publicdomain/zero` → `PublicDomain` / `CC0`
    /// - Anything else (including "believed not in copyright") → `Unverified`
    ///
    /// This deliberately under-claims. Upgrading an item from `Unverified`
    /// to a permissive license should happen after domain-expert review,
    /// never by URL heuristic alone.
    pub fn license_status(&self) -> LicenseStatus {
        match self.license_url.as_deref() {
            Some(url) if url.contains("publicdomain/zero") => LicenseStatus::CC0,
            Some(url) if url.contains("publicdomain") => LicenseStatus::PublicDomain,
            Some(url) if url.contains("creativecommons.org/licenses/by-sa/4") => {
                LicenseStatus::CCBYSA4
            }
            Some(url) if url.contains("creativecommons.org/licenses/by/4") => LicenseStatus::CCBY4,
            _ => LicenseStatus::Unverified,
        }
    }

    /// Stable dedup key for IA items. See task 11.9.
    pub fn dedup_key(&self) -> &str {
        &self.identifier
    }

    /// IA items are always metadata-class for Kekawa purposes. See task 11.8.
    pub fn doc_class(&self) -> DocClass {
        DocClass::Metadata
    }

    /// Cultural sensitivity is always `Unknown` on ingest — no URL-based
    /// heuristic. See task 11.7.
    pub fn cultural_sensitivity(&self) -> CulturalSensitivity {
        CulturalSensitivity::Unknown
    }
}

/// Scrape API response envelope (cursor-based pagination). See task 11.10.
#[derive(Debug, Deserialize)]
pub struct ScrapeResponse {
    pub items: Vec<IaItem>,
    pub count: u64,
    pub total: Option<u64>,
    pub cursor: Option<String>,
}

// ---------------------------------------------------------------------------
// Client (implementation stub — task 11.12)
// ---------------------------------------------------------------------------
//
// The actual HTTP client belongs under the existing `kekawa-crawler`
// HTTP/rate-limit infrastructure from task 4.1. Do NOT spawn a second
// reqwest client here — reuse the workspace one. Sketch:
//
// pub struct ArchiveOrgSource {
//     http: crate::HttpClient,
//     min_interval: Duration,
// }
//
// impl crate::SourceAdapter for ArchiveOrgSource {
//     async fn enumerate(&self) -> impl Stream<Item = IaItem> { … }
//     async fn fetch_item(&self, id: &str) -> Result<IaItem, Error> { … }
// }
//
// Both methods MUST respect the workspace rate limiter.

// ---------------------------------------------------------------------------
// Tests (task 11.14)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn item_with_license(url: Option<&str>) -> IaItem {
        IaItem {
            identifier: "test-item".into(),
            title: None,
            date: None,
            contributor: None,
            mediatype: None,
            license_url: url.map(String::from),
            copyright_status: None,
            subject: vec![],
            language: vec![],
            collection: None,
        }
    }

    #[test]
    fn license_public_domain_mark() {
        let item = item_with_license(Some("http://creativecommons.org/publicdomain/mark/1.0/"));
        assert_eq!(item.license_status(), LicenseStatus::PublicDomain);
    }

    #[test]
    fn license_cc0() {
        let item = item_with_license(Some("https://creativecommons.org/publicdomain/zero/1.0/"));
        assert_eq!(item.license_status(), LicenseStatus::CC0);
    }

    #[test]
    fn license_cc_by_4() {
        let item = item_with_license(Some("https://creativecommons.org/licenses/by/4.0/"));
        assert_eq!(item.license_status(), LicenseStatus::CCBY4);
    }

    #[test]
    fn license_cc_by_sa_4() {
        let item = item_with_license(Some("https://creativecommons.org/licenses/by-sa/4.0/"));
        assert_eq!(item.license_status(), LicenseStatus::CCBYSA4);
    }

    #[test]
    fn license_missing_is_unverified() {
        let item = item_with_license(None);
        assert_eq!(item.license_status(), LicenseStatus::Unverified);
    }

    #[test]
    fn license_unknown_url_is_unverified() {
        let item = item_with_license(Some("https://example.com/some-license"));
        assert_eq!(item.license_status(), LicenseStatus::Unverified);
    }

    #[test]
    fn doc_class_is_always_metadata() {
        let item = item_with_license(None);
        assert_eq!(item.doc_class(), DocClass::Metadata);
    }

    #[test]
    fn cultural_sensitivity_is_unknown_on_ingest() {
        let item = item_with_license(None);
        assert_eq!(item.cultural_sensitivity(), CulturalSensitivity::Unknown);
    }

    #[test]
    fn dedup_key_is_identifier() {
        let item = IaItem {
            identifier: "bali-lontar-usada-300ppi".into(),
            ..item_with_license(None)
        };
        assert_eq!(item.dedup_key(), "bali-lontar-usada-300ppi");
    }
}
