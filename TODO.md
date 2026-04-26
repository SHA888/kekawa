# Kekawa — TODO

Atomic task tracking. Format: `[ ]` open, `[x]` done, `[-]` blocked.
SemVer target per task group noted where applicable.

---

## v0.1.0 — Workspace Bootstrap

### 1. Repository Setup
- [x] 1.1 Initialize git repository
- [x] 1.2 Add `.gitignore` (target/, corpus/, .env)
- [x] 1.3 Add `CHANGELOG.md` (Keep a Changelog format, v0.1.0 entry)
- [x] 1.4 Add `CONTRIBUTING.md` (Apache-2.0 DCO, PR guidelines)
- [x] 1.5 Add GitHub Actions CI scaffold (cargo check, cargo test, cargo clippy)
- [x] 1.6 Add `rustfmt.toml` and `clippy.toml` baseline config

### 2. Cargo Workspace
- [x] 2.1 Create root `Cargo.toml` with workspace members declared
- [x] 2.2 Scaffold `crates/kekawa-core/` — lib crate with shared types
- [x] 2.3 Scaffold `crates/kekawa-crawler/` — lib crate with archive.org source stub
- [x] 2.4 Scaffold `crates/kekawa-extractor/` — empty lib crate
- [x] 2.5 Scaffold `crates/kekawa-store/` — empty lib crate
- [x] 2.6 Scaffold `crates/kekawa-cli/` — empty bin crate
- [x] 2.7 Verify `cargo check --workspace` passes clean (clippy -D warnings clean, fmt clean)
- [x] 2.8 Document `cargo install cargo-skill` as recommended dev tool in CONTRIBUTING.md

---

## v0.2.0 — Core Types

### 3. `kekawa-core` — Shared Types
- [ ] 3.1  Define `LicenseStatus` enum (CC0, CCBYSA4, CCBY4, PublicDomain, Unverified, NonRedistributable)
- [ ] 3.2  Define `ProvenanceRecord` struct
- [ ] 3.3  Define `RawPage` struct
- [ ] 3.4  Define `ExtractedDoc` struct
- [ ] 3.5  Define `StoredDoc` struct
- [ ] 3.6  Define `CrawlConfig` struct
- [ ] 3.7  Implement `serde` Serialize/Deserialize for all types
- [ ] 3.8  Implement `Display` for `LicenseStatus`
- [ ] 3.9  Add unit tests for all type serialization roundtrips
- [ ] 3.10 Add `is_redistributable()` method on `LicenseStatus`
- [ ] 3.11 Define `CulturalSensitivity` enum (Public, Reserved, Restricted, Unknown) with `Default = Unknown`
- [ ] 3.12 Define `DocClass` enum (Fulltext, Metadata) with `Default = Fulltext`
- [ ] 3.13 Add `cultural_sensitivity: CulturalSensitivity` field to `ProvenanceRecord` with `#[serde(default)]`
- [ ] 3.14 Add `doc_class: DocClass` field to `ExtractedDoc` with `#[serde(default)]`
- [ ] 3.15 Unit tests for serialization roundtrip of new types
- [ ] 3.16 Unit tests for backward compatibility: JSONL without new fields still deserializes

---

## v0.3.0 — Crawler

### 4. `kekawa-crawler` — HTTP + robots.txt
- [ ] 4.1 Add dependencies: `reqwest` (async, rustls), `tokio`, `url`, `robots-txt`
- [ ] 4.2 Implement `RobotsCache` — fetch, parse, cache per domain
- [ ] 4.3 Implement `is_allowed(url, user_agent) -> bool` using RobotsCache
- [ ] 4.4 Implement per-domain rate limiter (token bucket or fixed delay)
- [ ] 4.5 Implement `fetch_page(url, config) -> Result<RawPage>` async fn
  - [ ] 4.5.1 Set User-Agent from config
  - [ ] 4.5.2 Follow redirects (max 5)
  - [ ] 4.5.3 Retry on 429/503 with exponential backoff (max 3 retries)
  - [ ] 4.5.4 Capture response headers and final URL
  - [ ] 4.5.5 Reject non-HTML content types early
- [ ] 4.6 Implement URL frontier (BTreeSet-based, deduped)
- [ ] 4.7 Implement `CrawlEngine` — orchestrates frontier + fetch + rate limit
- [ ] 4.8 Define `SourceAdapter` trait for pluggable per-source logic
- [ ] 4.9 Add integration test: crawl a single known Wikipedia page
- [ ] 4.10 Add integration test: robots.txt disallow respected

### 5. Seed Config
- [ ] 5.1 Add dependency: `toml`, `serde`
- [ ] 5.2 Define `SeedSource` struct (name, kind, url, license, redistributable, lang)
- [ ] 5.3 Define `SeedConfig` struct (crawler settings + sources vec)
- [ ] 5.4 Implement `load_config(path) -> Result<SeedConfig>`
- [ ] 5.5 Write `seeds/default.toml` with initial verified CC sources:
  - [ ] 5.5.1 Wikipedia ID — Mitologi Bali
  - [ ] 5.5.2 Wikipedia EN — Balinese Hinduism
  - [ ] 5.5.3 Wikipedia EN — Balinese mythology
  - [ ] 5.5.4 Wikipedia EN — Wayang kulit
  - [ ] 5.5.5 Wikidata — Balinese deity entities
  - [ ] 5.5.6 Wikisource ID — relevant public domain texts
- [ ] 5.6 Add unit test for config loading and validation

---

## v0.4.0 — Extractor

### 6. `kekawa-extractor` — HTML → Clean Text
- [ ] 6.1 Add dependencies: `scraper`, `whichlang`
- [ ] 6.2 Implement `extract_main_content(html) -> String`
  - [ ] 6.2.1 Remove script, style, nav, footer, header tags
  - [ ] 6.2.2 Extract main article body
  - [ ] 6.2.3 Normalize whitespace
- [ ] 6.3 Implement `extract_title(html) -> Option<String>`
- [ ] 6.4 Implement `detect_language(text) -> String` (BCP-47 tag)
- [ ] 6.5 Implement `extract_license_hint(html) -> Option<LicenseStatus>`
  - [ ] 6.5.1 Check `<meta>` tags for license
  - [ ] 6.5.2 Check footer text for CC license strings
  - [ ] 6.5.3 Check `<link rel="license">` tag
- [ ] 6.6 Implement `extract(raw_page) -> Result<ExtractedDoc>` emitting `doc_class = Fulltext`
- [ ] 6.7 Add unit tests for each extractor fn with fixture HTML files
- [ ] 6.8 Add fixture: Wikipedia article HTML sample
- [ ] 6.9 Add fixture: Jayapangus Press article HTML sample

---

## v0.5.0 — Store

### 7. `kekawa-store` — JSONL Writer + Dedup
- [ ] 7.1  Add dependencies: `uuid`, `sha2`, `serde_json`, `chrono`
- [ ] 7.2  Implement `ContentHasher` — SHA256 of normalized text (Fulltext only)
- [ ] 7.3  Implement `DedupIndex` — in-memory hash set, persist to file
- [ ] 7.4  Implement `CorpusWriter`
  - [ ] 7.4.1 Determine output path by domain + redistributable flag
  - [ ] 7.4.2 Append JSONL line atomically
  - [ ] 7.4.3 Update manifest.jsonl entry
- [ ] 7.5  Implement `license_gate(doc) -> bool` — enforces redistributable split
- [ ] 7.6  Implement `store(extracted_doc, provenance) -> Result<StoredDoc>`
- [ ] 7.7  Add unit tests for dedup (same content, different URL)
- [ ] 7.8  Add unit tests for license gate enforcement
- [ ] 7.9  Add unit test for JSONL schema roundtrip
- [ ] 7.10 Route on `DocClass` — Fulltext goes through `ContentHasher`; Metadata uses `source_identifier` as dedup key
- [ ] 7.11 Extend `DedupIndex` to carry both hash-keyed and identifier-keyed entries
- [ ] 7.12 Pass through `cultural_sensitivity` unchanged (no automated classification in store)
- [ ] 7.13 Unit tests for Metadata-class routing and identifier dedup

---

## v0.6.0 — CLI

### 8. `kekawa-cli` — Entry Point
- [ ] 8.1 Add dependencies: `clap` (v4), `tracing`, `tracing-subscriber`
- [ ] 8.2 Implement `crawl` subcommand
  - [ ] 8.2.1 `--config <path>` — seed config file
  - [ ] 8.2.2 `--output <dir>` — corpus output directory
  - [ ] 8.2.3 `--dry-run` — fetch but do not store
  - [ ] 8.2.4 `--resume` — skip already-stored content hashes
- [ ] 8.3 Implement `inspect` subcommand
  - [ ] 8.3.1 `--corpus <dir>` — print manifest stats (counts by doc_class, license, sensitivity)
  - [ ] 8.3.2 `--doc <id>` — print single stored document
- [ ] 8.4 Implement structured logging (tracing crate, JSON output option)
- [ ] 8.5 Implement progress display (indicatif crate)
- [ ] 8.6 Implement checkpoint file (resume crawl from last frontier state)
- [ ] 8.7 Add end-to-end integration test: crawl Wikipedia ID seed → stored JSONL

---

## v0.7.0 — DevSecOps

### 9. CI/CD Pipeline
- [ ] 9.1 GitHub Actions: `cargo check --workspace` on PR
- [ ] 9.2 GitHub Actions: `cargo test --workspace` on PR
- [ ] 9.3 GitHub Actions: `cargo clippy -- -D warnings` on PR
- [ ] 9.4 GitHub Actions: `cargo fmt --check` on PR
- [ ] 9.5 GitHub Actions: `cargo audit` (supply chain security) on PR
- [ ] 9.6 Add `cargo-deny` config for license compliance of dependencies
- [ ] 9.7 Add Dependabot config for Cargo dependency updates
- [ ] 9.8 Add release workflow: tag `v*` → `cargo build --release` → GitHub Release

### 10. Security
- [ ] 10.1 Add `SECURITY.md` — responsible disclosure policy
- [ ] 10.2 Verify no credentials or PII in crawl output (corpus scan script)
- [ ] 10.3 Add User-Agent string with contact info (polite crawler standard)
- [ ] 10.4 Rate limit enforcement test — confirm no domain gets >1 req/sec default

---

## v0.8.0 — Archive.org IA Source

### 11. `kekawa-crawler` — Archive.org Metadata Source
- [ ] 11.1  Add `ia_metadata` feature flag to `kekawa-crawler/Cargo.toml`
- [ ] 11.2  Create `crates/kekawa-crawler/src/sources/mod.rs` with `pub mod archive_org;`
- [ ] 11.3  Implement `sources/archive_org.rs` — IA Metadata API client (reqwest + serde)
- [ ] 11.4  Implement collection enumeration for `details/Bali` using IA Scrape API
- [ ] 11.5  Parse per-item metadata JSON (identifier, title, date, contributor, mediatype, licenseurl, subject, language)
- [ ] 11.6  Map IA `licenseurl` → `LicenseStatus` (publicdomain, CC variants, Unverified for "believed not in copyright")
- [ ] 11.7  Default `cultural_sensitivity = Unknown` for all IA items (no URL-based heuristic)
- [ ] 11.8  Emit `DocClass::Metadata` records; no extractor pass
- [ ] 11.9  Dedup by IA `identifier` field (stable primary key within the source)
- [ ] 11.10 Handle pagination correctly (Scrape API `cursor` token, full ~3,000 items)
- [ ] 11.11 Respect IA rate limits (documented etiquette: max 30 req/min unauth; conservative default: 1 req / 2.5s)
- [ ] 11.12 Reuse workspace HTTP client from task 4.1 — do NOT spawn a second reqwest client
- [ ] 11.13 Implement `SourceAdapter` trait from task 4.8
- [ ] 11.14 Unit tests with recorded fixture responses (no network)
- [ ] 11.15 Integration test gated behind `--ignored` (hits real IA API, opt-in)
- [ ] 11.16 Document IA source in `crates/kekawa-crawler/src/sources/README.md`

---

## v1.0.0 — Stable Corpus Schema

### 12. Stabilization
- [ ] 12.1 Freeze JSONL document schema — no breaking changes after this
- [ ] 12.2 Publish corpus schema as JSON Schema file (`schema/document.schema.json`)
- [ ] 12.3 Publish initial redistributable corpus snapshot to Zenodo (CC-BY-SA-4.0)
- [ ] 12.4 Write `CORPUS.md` — sources, counts, license breakdown, sensitivity distribution, date snapshot
- [ ] 12.5 Tag `v1.0.0` release

---

## Backlog (Post v1.0.0)

- [ ] B1 Add Wikipedia API source adapter (structured ingest via MediaWiki API)
- [ ] B2 Add Wikidata SPARQL source adapter
- [ ] B3 Add PDF extraction support (Perpusnas lontar scans with OCR'd text, where available)
- [ ] B4 Add language-specific tokenizer for Balinese/Kawi text
- [ ] B5 Add NER pipeline (Phase 2 — entity extraction)
- [ ] B6 Evaluate graph backend (Neo4j, Oxigraph/RDF, or custom)
- [ ] B7 ISI Denpasar repository adapter (pending license verification)
- [ ] B8 UNUD ejournal adapter (pending license verification)
- [ ] B9 Additional IA collections beyond `details/Bali` (e.g., Sasak lontar from Lombok)
