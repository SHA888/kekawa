# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-04-27

### Added
- Initial workspace bootstrap with `kekawa-core`, `kekawa-crawler`, `kekawa-extractor`, `kekawa-store`, and `kekawa-cli` crates.
- Shared types: `ProvenanceRecord`, `RawPage`, `ExtractedDoc`, `StoredDoc`, `CrawlConfig`.
- `LicenseStatus` enum with redistributability checks.
- `CulturalSensitivity` and `DocClass` enums for provenance and document classification.
- Archive.org Bali collection metadata adapter stub.
- Seed config schema (TOML) for crawler sources.
- Document schema definitions for `Fulltext` and `Metadata` JSONL records.
- CI pipeline with `cargo check`, `cargo test`, `cargo clippy`, and `cargo fmt`.
