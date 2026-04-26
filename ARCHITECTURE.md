# Kekawa — Architecture

## Design Principles

1. **Wide before deep** — Raw corpus first, schema later. No premature structuring.
2. **Provenance is non-negotiable** — Every document stores source URL, license,
   crawl timestamp, and language at ingest time. Never retroactively.
3. **Fail-safe crawling** — Respect robots.txt, rate limits, and ToS. Do not crawl
   sources whose license status is unverified without flagging.
4. **Flat storage first** — JSONL over database until schema is stable.
5. **Workspace crates** — Each concern is isolated. No monolithic binary.

---

## Phase Overview

```
Phase 1 (current): Corpus Builder
  Crawl → Extract → Normalize → Store (JSONL)

Phase 2 (future): Entity Extraction
  JSONL corpus → NER → Relationship Extraction → Entity Store

Phase 3 (future): Graph Construction
  Entity Store → Schema Mapping → Knowledge Graph (property graph or RDF)

Phase 4 (future): Graph API
  Knowledge Graph → Query API → Consumer applications
```

---

## Phase 1 Pipeline

```
┌─────────────────────────────────────────────────────────────┐
│                        kekawa-cli                           │
│  Entry point. Reads seed config. Orchestrates pipeline.     │
└────────────────────────┬────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│                      kekawa-crawler                         │
│  - Seed URL queue                                           │
│  - robots.txt parser + compliance                           │
│  - Configurable rate limiter (per domain)                   │
│  - Async HTTP fetch (tokio + reqwest)                       │
│  - Redirect following, retry with backoff                   │
│  - Source adapters: generic HTML, IA Metadata API           │
│  - Returns: RawPage { url, html, headers, crawl_timestamp } │
│         or: IaItem (for metadata-only sources)              │
└────────────────────────┬────────────────────────────────────┘
                         │
            ┌────────────┴────────────┐
         Fulltext                  Metadata
            │                         │
            ▼                         │
┌─────────────────────────────┐       │
│      kekawa-extractor       │       │
│  - HTML → clean text        │       │
│  - Language detection       │       │
│  - License signal extract   │       │
│  - Returns: ExtractedDoc    │       │
└────────────┬────────────────┘       │
             │                        │
             └────────────┬───────────┘
                          ▼
┌─────────────────────────────────────────────────────────────┐
│                       kekawa-store                          │
│  - Provenance tagging (source, license, crawl_ts, lang)     │
│  - Cultural sensitivity tagging (default: Unknown)          │
│  - DocClass routing (Fulltext vs Metadata)                  │
│  - Content hash deduplication (Fulltext only)               │
│  - Identifier dedup (Metadata records)                      │
│  - JSONL append writer (one file per source domain)         │
│  - License gate: redistributable vs non-redistributable     │
│  - Returns: StoredDoc { id, provenance, content_hash }      │
└─────────────────────────────────────────────────────────────┘
```

---

## Crate Responsibilities

### `kekawa-core`
Shared types used across all crates:
- `ProvenanceRecord` — url, source_domain, license, crawl_timestamp, lang, redistributable, cultural_sensitivity
- `RawPage` — url, html bytes, response headers, crawl_timestamp
- `ExtractedDoc` — text, title, lang, license_hint, word_count, doc_class
- `StoredDoc` — id (UUID), provenance, content_hash (SHA256), file_path
- `CrawlConfig` — rate_limit_ms, max_depth, respect_robots, user_agent
- `LicenseStatus` enum — `CC0`, `CCBYSA4`, `CCBY4`, `PublicDomain`, `Unverified`, `NonRedistributable`
- `CulturalSensitivity` enum — `Public`, `Reserved`, `Restricted`, `Unknown`
- `DocClass` enum — `Fulltext`, `Metadata`

### `kekawa-crawler`
- Async crawl engine (tokio)
- Per-domain rate limiting
- robots.txt fetch + parse + cache
- Redirect chain tracking
- Retry with exponential backoff
- URL frontier (BTreeSet, deduped)
- Source adapter trait — pluggable per-source logic
- Generic HTML source (default)
- IA Metadata API source (`archive.org/details/Bali`)

### `kekawa-extractor`
- HTML cleaning (scraper crate)
- Main content extraction (remove nav, footer, ads)
- Language detection
- License hint extraction from meta tags and page footer
- Runs only on `DocClass::Fulltext` inputs; bypassed for `DocClass::Metadata`

### `kekawa-store`
- JSONL writer (append-only, one file per domain)
- SHA256 content hash for dedup (Fulltext)
- Identifier-based dedup (Metadata)
- License gate enforcement
- Cultural sensitivity passed through unchanged (no automated classification)
- Corpus manifest file (index of all stored documents)

### `kekawa-cli`
- Seed config loading (TOML)
- Pipeline orchestration
- Progress reporting
- Resume from checkpoint

---

## Metadata vs. Fulltext Split

Not every source can be ingested at the fulltext level. The
`archive.org/details/Bali` lontar collection is the canonical example:
content is image scans of palm-leaf manuscripts in Balinese script, and OCR
for Balinese script is not production-grade. Scans are therefore not
ingestable as text.

For such sources, Kekawa ingests **metadata only** — item identifier, title,
date, contributor, source URL, category hints, language, subject tags, and
license flag — as a distinct document class from fulltext documents.

### Document classes

| Class | Content | Use |
|---|---|---|
| `Fulltext` | Extracted text + provenance | Standard Kekawa pipeline; feeds NER downstream |
| `Metadata` | Item metadata + provenance, no body text | Entity seeding for BKG; bypasses extractor |

The `ExtractedDoc` struct carries a `DocClass` discriminator. Metadata-only
records bypass the extractor and flow directly from crawler to store.

### Downstream contract

BKG (the Balinese Knowledge Graph built on top of Kekawa) consumes both
classes but treats them differently:
- `Fulltext` → NER + relation extraction pipeline
- `Metadata` → direct entity node seeding

This split is structural, not optional. Conflating the two would force BKG
to guess document type, contaminating entity resolution.

---

## Cultural Sensitivity

A dimension orthogonal to license. Captured in `ProvenanceRecord` via the
`CulturalSensitivity` enum:

| Variant | Meaning |
|---|---|
| `Public` | Openly shareable; no known cultural restriction |
| `Reserved` | Traditionally reserved; requires community or expert review |
| `Restricted` | Not for general publication even if technically available |
| `Unknown` | Default; not yet classified |

Kekawa does not attempt automated classification. All newly-ingested records
default to `Unknown`. Refinement happens downstream in BKG with domain
expert input. This is deliberate: automated classification of *wedha rahasya*
content by software without community consent would itself be a cultural
overreach.

---

## Document Schema (JSONL)

Each line in the corpus is a JSON object. The shape depends on `doc_class`.

### `Fulltext` record

```json
{
  "id": "uuid-v4",
  "doc_class": "fulltext",
  "url": "https://source.url/path",
  "source_domain": "id.wikipedia.org",
  "title": "Document title",
  "text": "Cleaned main content...",
  "lang": "id",
  "word_count": 1240,
  "license": "CC-BY-SA-4.0",
  "redistributable": true,
  "cultural_sensitivity": "unknown",
  "crawl_timestamp": "2026-04-19T00:00:00Z",
  "content_hash": "sha256:abc123..."
}
```

### `Metadata` record (no body text, no content_hash)

```json
{
  "id": "uuid-v4",
  "doc_class": "metadata",
  "url": "https://archive.org/details/bali-lontar-usada-tenung-300ppi",
  "source_domain": "archive.org",
  "source_identifier": "bali-lontar-usada-tenung-300ppi",
  "title": "Usada Tenung",
  "date": "1920",
  "contributor": "Dwijendra Foundation",
  "subject": ["usada", "medicine", "lontar", "balinese"],
  "language": ["ban", "kaw"],
  "license": "Unverified",
  "redistributable": false,
  "cultural_sensitivity": "unknown",
  "crawl_timestamp": "2026-04-19T00:00:00Z"
}
```

---

## Seed Config Schema (TOML)

```toml
[crawler]
user_agent = "kekawa/0.1.0 (Balinese Knowledge Graph; contact@kekawa.id)"
rate_limit_ms = 1000
max_depth = 3
respect_robots = true

[[sources]]
name = "wikipedia-id"
kind = "html"                 # default source adapter
url = "https://id.wikipedia.org/wiki/Mitologi_Bali"
license = "CC-BY-SA-4.0"
redistributable = true
lang = "id"

[[sources]]
name = "wikidata"
kind = "html"
url = "https://www.wikidata.org/wiki/Q..."
license = "CC0"
redistributable = true
lang = "mul"

[[sources]]
name = "archive-org-bali"
kind = "ia_metadata"          # IA Metadata API adapter
collection = "Bali"
redistributable = false       # default until per-item license verified
```

---

## Storage Layout

```
corpus/
├── manifest.jsonl              # Index of all stored documents
├── redistributable/            # CC-BY/CC0/PD — safe to publish
│   ├── wikipedia-id.jsonl      # Fulltext records
│   ├── wikidata.jsonl          # Fulltext records
│   └── wikisource-id.jsonl     # Fulltext records
└── non-redistributable/        # Unverified license — local only
    ├── unud-ejournal.jsonl     # Fulltext records
    ├── jayapangus.jsonl        # Fulltext records
    └── archive-org-bali.jsonl  # Metadata records (doc_class=metadata)
```

Document class is carried per-record in the `doc_class` field, not at the
file level. A single JSONL file may mix `Fulltext` and `Metadata` records
if a source produces both (none currently do, but the schema permits it).

---

## Versioning

SemVer.

`MAJOR.MINOR.PATCH`
- `0.x.x` — pre-stable, breaking changes allowed between minor versions
- `1.0.0` — stable corpus schema and CLI interface locked

## Changelog

Maintained in `CHANGELOG.md` per Keep a Changelog format.
