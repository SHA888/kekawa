# Contributing to Kekawa

Thank you for your interest in contributing to Kekawa!

## Developer Certificate of Origin (DCO)

By contributing to this project, you certify that:

1. The contribution was created in whole or in part by you and you have the right to submit it under the Apache-2.0 license; or
2. The contribution is based upon previous work that, to the best of your knowledge, is covered under an appropriate open source license and you have the right under that license to submit that work with modifications, whether created in whole or in part by you; or
3. The contribution was provided directly to you by some other person who certified (1), (2), or (3) and you have not modified it.
4. You understand and agree that this project and the contribution are public and that a record of the contribution (including all personal information you submit with it) is maintained indefinitely and may be redistributed consistent with this project or the open source license(s) involved.

## How to Contribute

1. Fork the repository and create a feature branch.
2. Make your changes, ensuring tests pass (`cargo test --workspace`).
3. Ensure code is formatted (`cargo fmt --workspace`).
4. Ensure clippy is clean (`cargo clippy --workspace -- -D warnings`).
5. Open a pull request with a clear description of the change.

## Pre-commit Hooks

This repository provides `.pre-commit-config.yaml` for running automated checks locally before each commit.

Install [pre-commit](https://pre-commit.com/) and activate the hooks once per clone:

```bash
pip install pre-commit
pre-commit install
```

The hooks run `cargo check`, `cargo clippy` with warnings-as-errors, `cargo fmt`, and standard file sanity checks (trailing whitespace, YAML validity, large file detection) automatically on every commit.

## Recommended Dev Tools

- **cargo-skill** — workspace skill inventory. Install via `cargo install cargo-skill`.

## Pull Request Guidelines

- Keep changes focused and atomic.
- Add tests for new functionality.
- Update relevant documentation if behavior changes.
- Reference any related issues in the PR description.
