//! Full reference for `kekawa-core` shared types.
//!
//! This file is illustrative — it shows the integrated shape of types
//! after v0.2.0 tasks 3.1–3.16 are complete. Use it as the target when
//! implementing task 3.
//!
//! Fields marked with comments `// [v0.2.0 tasks 3.11-3.14]` were added
//! alongside archive.org IA source integration and are backward-compatible
//! at the JSONL level via `#[serde(default)]`.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;
use uuid::Uuid;

// ---------------------------------------------------------------------------
// LicenseStatus  [task 3.1]
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LicenseStatus {
    #[serde(rename = "cc0")]
    CC0,
    #[serde(rename = "cc-by-sa-4.0")]
    CCBYSA4,
    #[serde(rename = "cc-by-4.0")]
    CCBY4,
    #[serde(rename = "public-domain")]
    PublicDomain,
    #[serde(rename = "unverified")]
    Unverified,
    #[serde(rename = "non-redistributable")]
    NonRedistributable,
}

impl LicenseStatus {
    /// [task 3.10]
    pub fn is_redistributable(self) -> bool {
        matches!(
            self,
            Self::CC0 | Self::CCBYSA4 | Self::CCBY4 | Self::PublicDomain
        )
    }
}

impl std::fmt::Display for LicenseStatus {
    /// [task 3.8]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::CC0 => "CC0-1.0",
            Self::CCBYSA4 => "CC-BY-SA-4.0",
            Self::CCBY4 => "CC-BY-4.0",
            Self::PublicDomain => "Public Domain",
            Self::Unverified => "Unverified",
            Self::NonRedistributable => "Non-Redistributable",
        };
        f.write_str(s)
    }
}

// ---------------------------------------------------------------------------
// CulturalSensitivity  [task 3.11]
// ---------------------------------------------------------------------------

/// Cultural sensitivity classification for corpus documents.
///
/// Some Balinese textual traditions (tutur, pangiwa-panengen, certain usada)
/// are traditionally reserved knowledge (*wedha rahasya*). Public technical
/// availability does not imply community consent to re-index or re-publish.
///
/// This field is set upstream to `Unknown` by default and refined downstream
/// by BKG or domain experts before responsible graph publication.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CulturalSensitivity {
    Public,
    Reserved,
    Restricted,
    #[default]
    Unknown,
}

// ---------------------------------------------------------------------------
// DocClass  [task 3.12]
// ---------------------------------------------------------------------------

/// Document class discriminator.
///
/// Distinguishes fulltext-ingestable sources (HTML, wiki, PDF-with-text)
/// from metadata-only sources (image scans, non-OCRable manuscripts).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DocClass {
    #[default]
    Fulltext,
    Metadata,
}

// ---------------------------------------------------------------------------
// ProvenanceRecord  [task 3.2, extended 3.13]
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvenanceRecord {
    pub url: Url,
    pub source_domain: String,
    pub license: LicenseStatus,
    pub crawl_timestamp: DateTime<Utc>,
    pub lang: String,
    pub redistributable: bool,

    /// [task 3.13] Cultural sensitivity classification.
    /// Defaults to `Unknown` for backward compatibility with pre-v0.2.0
    /// JSONL records.
    #[serde(default)]
    pub cultural_sensitivity: CulturalSensitivity,
}

// ---------------------------------------------------------------------------
// RawPage  [task 3.3]
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawPage {
    pub url: Url,
    #[serde(with = "serde_bytes")]
    pub html: Vec<u8>,
    pub headers: Vec<(String, String)>,
    pub crawl_timestamp: DateTime<Utc>,
}

// ---------------------------------------------------------------------------
// ExtractedDoc  [task 3.4, extended 3.14]
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedDoc {
    pub text: Option<String>,
    pub title: Option<String>,
    pub lang: Option<String>,
    pub license_hint: Option<LicenseStatus>,
    pub word_count: Option<usize>,

    /// [task 3.14] Document class discriminator.
    /// Defaults to `Fulltext` for backward compatibility.
    #[serde(default)]
    pub doc_class: DocClass,
}

// ---------------------------------------------------------------------------
// StoredDoc  [task 3.5]
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredDoc {
    pub id: Uuid,
    pub provenance: ProvenanceRecord,
    /// SHA256 hex-encoded. `None` for `DocClass::Metadata` records, where
    /// dedup is keyed on `source_identifier` instead.
    pub content_hash: Option<String>,
    pub file_path: std::path::PathBuf,
}

// ---------------------------------------------------------------------------
// CrawlConfig  [task 3.6]
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrawlConfig {
    pub rate_limit_ms: u64,
    pub max_depth: u32,
    pub respect_robots: bool,
    pub user_agent: String,
}

// ---------------------------------------------------------------------------
// Tests  [tasks 3.9, 3.15, 3.16]
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{from_str, json, to_string};

    #[test]
    fn license_status_redistributability() {
        assert!(LicenseStatus::CC0.is_redistributable());
        assert!(LicenseStatus::CCBYSA4.is_redistributable());
        assert!(LicenseStatus::CCBY4.is_redistributable());
        assert!(LicenseStatus::PublicDomain.is_redistributable());
        assert!(!LicenseStatus::Unverified.is_redistributable());
        assert!(!LicenseStatus::NonRedistributable.is_redistributable());
    }

    #[test]
    fn cultural_sensitivity_default_is_unknown() {
        assert_eq!(CulturalSensitivity::default(), CulturalSensitivity::Unknown);
    }

    #[test]
    fn doc_class_default_is_fulltext() {
        assert_eq!(DocClass::default(), DocClass::Fulltext);
    }

    #[test]
    fn cultural_sensitivity_roundtrip() {
        for variant in [
            CulturalSensitivity::Public,
            CulturalSensitivity::Reserved,
            CulturalSensitivity::Restricted,
            CulturalSensitivity::Unknown,
        ] {
            let s = to_string(&variant).unwrap();
            let back: CulturalSensitivity = from_str(&s).unwrap();
            assert_eq!(variant, back);
        }
    }

    #[test]
    fn doc_class_roundtrip() {
        for variant in [DocClass::Fulltext, DocClass::Metadata] {
            let s = to_string(&variant).unwrap();
            let back: DocClass = from_str(&s).unwrap();
            assert_eq!(variant, back);
        }
    }

    #[test]
    fn provenance_backward_compat_missing_sensitivity() {
        // Pre-v0.2.0 JSONL without the cultural_sensitivity field must still load.
        let legacy = json!({
            "url": "https://example.org/",
            "source_domain": "example.org",
            "license": "cc0",
            "crawl_timestamp": "2026-04-19T00:00:00Z",
            "lang": "id",
            "redistributable": true
        });
        let rec: ProvenanceRecord = serde_json::from_value(legacy).unwrap();
        assert_eq!(rec.cultural_sensitivity, CulturalSensitivity::Unknown);
    }

    #[test]
    fn extracted_doc_backward_compat_missing_doc_class() {
        // Pre-v0.2.0 JSONL without the doc_class field must still load.
        let legacy = json!({
            "text": "hello",
            "title": "H",
            "lang": "en",
            "license_hint": null,
            "word_count": 1
        });
        let doc: ExtractedDoc = serde_json::from_value(legacy).unwrap();
        assert_eq!(doc.doc_class, DocClass::Fulltext);
    }
}
