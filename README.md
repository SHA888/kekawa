# Kekawa

> *Kekawa* — spider in Balinese. A crawler that weaves a knowledge web.

Kekawa is an open-source Balinese cultural knowledge corpus builder. It crawls,
extracts, and structures publicly available CC-BY-compatible sources into a
raw document corpus as the foundation for a Balinese Knowledge Graph.

## Status

`v0.1.0-dev` — Pre-alpha. Corpus pipeline under active development.

## Goal

Build the widest possible raw corpus of Balinese cultural knowledge — cosmology,
mythology, ritual, language, manuscripts — from CC-BY-compatible public sources,
before applying any graph schema or depth processing.

## Scope (Phase 1)

Wide-first. Crawl and ingest. Schema and graph construction follow in later phases.

**Seed sources (CC-BY compatible):**
- Wikipedia (EN/ID/Balinese) — CC-BY-SA 4.0
- Wikidata — CC0
- Wikisource ID — CC-BY-SA 4.0
- UNUD ejournal — per-article, provenance-tagged
- Jayapangus Press — per-article, provenance-tagged
- Perpusnas digital — pending license verification
- Kemdikbud cultural heritage portal — pending license verification
- ISI Denpasar repository — pending license verification
- archive.org/details/Bali — ~3,000 Balinese lontar scans (Dwijendra Foundation digitization), metadata-only ingest, per-item license flag

## Corpus License

All corpus documents are tagged with source provenance and license.
Only CC-BY, CC-BY-SA, CC0, or public domain content is included in
the redistributable corpus. Unverified sources are stored locally only,
flagged as `non-redistributable`.

Cultural sensitivity is tracked as a separate dimension from license. Some
Balinese textual traditions (tutur, pangiwa-panengen, certain usada) are
traditionally reserved knowledge (*wedha rahasya*). Public technical
availability does not imply community consent for re-indexing or re-publication.
All corpus records carry a `cultural_sensitivity` field (default `Unknown`)
for downstream review by BKG or domain experts before responsible publication.

## Software License

Apache-2.0. See [LICENSE](./LICENSE).

## Tech Stack

- **Language:** Rust
- **Storage (Phase 1):** JSONL flat files + provenance metadata
- **Storage (Phase 2+):** TBD — property graph or RDF triple store

## Project Structure

```
kekawa/
├── LICENSE
├── README.md
├── ARCHITECTURE.md
├── TODO.md
├── crates/
│   ├── kekawa-core/        # Shared types, provenance schema, config
│   ├── kekawa-crawler/     # HTTP fetcher, robots.txt, rate limiting
│   ├── kekawa-extractor/   # HTML → structured text extraction
│   ├── kekawa-store/       # JSONL writer, dedup, provenance tagging
│   └── kekawa-cli/         # CLI entry point
└── corpus/                 # Output directory (gitignored)
```

## Contributing

Contributions welcome. See TODO.md for current task status.
All contributors agree that submitted content is compatible with Apache-2.0.
