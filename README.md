# PaSim Components

**Open, versioned component definitions for virtual hardware and multiphysics simulation.**

[![Build & tests](https://github.com/D3ADD3V3R/PaSim-Components/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/D3ADD3V3R/PaSim-Components/actions/workflows/ci.yml)
[![Coverage workflow](https://github.com/D3ADD3V3R/PaSim-Components/actions/workflows/coverage.yml/badge.svg?branch=main)](https://github.com/D3ADD3V3R/PaSim-Components/actions/workflows/coverage.yml)
[![Line coverage](https://raw.githubusercontent.com/D3ADD3V3R/PaSim-Components/coverage-badge/coverage.svg)](https://github.com/D3ADD3V3R/PaSim-Components/actions/workflows/coverage.yml)
[![Rust 1.101.0](https://img.shields.io/badge/Rust-1.101.0-dea584?logo=rust)](rust-toolchain.toml)
[![License: Apache 2.0](https://img.shields.io/badge/License-Apache%202.0-blue)](LICENSE)

PaSim — Virtual Hardware Studio is being developed as a high-performance hardware and multiphysics simulation environment. This repository provides a public, independently buildable component catalog, a versioned JSON manifest schema and an offline validation tool.

> **Development status:** v0.1.0, manifest v1. The included definitions are illustrative metadata, not executable or physically validated simulation models.

## What this repository provides

- A [Draft 2020-12 JSON Schema](schema/component-v1.schema.json) for versioned component manifests.
- A Rust validation library and the `pasim-component-check` command-line tool.
- Explicit component identity, provenance, licensing, directed ports, compatible physical quantities and bounded parameters.
- Exact signed integer parameter values represented as decimal strings, without floating-point rounding.
- Original example definitions and negative validation fixtures.
- Independent operation without PaSim SDK, private source or a running simulation engine.

## Quick start

Install [Rustup](https://rustup.rs/). The checked-in toolchain file selects Rust 1.101.0.

~~~sh
git clone https://github.com/D3ADD3V3R/PaSim-Components.git
cd PaSim-Components
cargo fetch --locked
cargo test --locked --offline
cargo run --locked --offline --bin pasim-component-check -- examples/component.example.json
~~~

The validator accepts one or more local manifest files. It exits successfully only if all files are valid and returns a nonzero exit code for a validation or file error. After dependency fetching, validation and testing do not require a network connection.

## Reference catalog

| Definition | Interface | Parameters |
| --- | --- | --- |
| [Resistor](examples/component.example.json) | Voltage input, current output | Resistance (mOhm) |
| [Voltage source](examples/voltage-source.component.json) | Voltage output | Nominal voltage (mV) |
| [Temperature probe](examples/temperature-probe.component.json) | Absolute temperature input | Reference temperature (mK) |

The directed ports are signal metadata; they are not physical circuit nets, equations or KiCad pin mappings.

### Example manifest

~~~json
{
  "schema_version": 1,
  "id": "example.voltage_source",
  "version": "0.1.0",
  "metadata": {
    "name": "Illustrative voltage source",
    "description": "Voltage output metadata only",
    "author": "PaSim contributors",
    "origin": "original",
    "license": "Apache-2.0",
    "validation": "illustrative-only"
  },
  "ports": [
    { "id": "voltage", "direction": "output", "quantity": "voltage", "unit": "V" }
  ],
  "parameters": [
    { "id": "nominal", "unit": "mV", "minimum": "-5000", "default": "3300", "maximum": "5000" }
  ],
  "assets": []
}
~~~

See [the manifest specification](docs/MANIFEST_V1.md) for the complete field contract and semantic validation rules.

## Validation pipeline

~~~mermaid
flowchart LR
    M["Manifest bytes"] --> J["Size limit and JSON parsing"]
    J --> S["Version and JSON Schema"]
    S --> U["Unique IDs and exact bounds"]
    U --> R["Valid identity"]
    J -.-> E["Diagnostic"]
    S -.-> E
    U -.-> E
~~~

The tool validates the bundled schema, unit compatibility, provenance declarations, identifier uniqueness, range constraints and input size. It does not open or execute component assets or verify intellectual property ownership or physical model accuracy.

## Verification

Native CI builds and tests the repository independently on Windows x64 (MSVC), Linux x64 and macOS ARM64 (Apple Silicon). It checks formatting, Clippy, Rustdoc, the original catalog and rejection of invalid manifests.

~~~sh
cargo fmt --all -- --check
cargo build --locked --offline
cargo clippy --all-targets --locked --offline -- -D warnings
cargo test --locked --offline
cargo doc --no-deps --locked --offline
~~~

Coverage is measured separately on Linux x64 using [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov). The badge shows the last published successful line coverage measurement on main. JSON and HTML reports remain available in the Coverage workflow artifacts for 30 days. Rustdoc tests run in regular CI but are excluded from the stable coverage number. High coverage does not demonstrate physical accuracy or prove that a manifest describes a valid circuit.

To reproduce locally:

~~~sh
rustup component add llvm-tools-preview
cargo install cargo-llvm-cov --version '=0.9.4' --locked
cargo fetch --locked
cargo llvm-cov --locked --offline --html
~~~

## Contributing component definitions

1. Read the [manifest contract](docs/MANIFEST_V1.md) and [asset policy](ASSET_POLICY.md).
2. Supply an original data-only definition with explicit provenance and an appropriate unique namespaced ID.
3. Validate it locally and add positive or negative fixtures for new behavior.
4. Open a focused pull request; do not claim model verification without supporting evidence.

Manifest v1 requires an empty assets list. Vendor models, firmware, CAD files, executable payloads and physical solver implementations are deliberately outside the current contract. See [AGENTS.md](AGENTS.md).

## Related project

[PaSim SDK](https://github.com/D3ADD3V3R/PaSim-Sdk) provides the separate Rust backend source contract and independent compatibility fixtures. Neither repository requires the proprietary PaSim host.

## License

[Apache License 2.0](LICENSE) covers the repository's original code, schema and example definitions. Third-party dependencies retain their own licenses. Asset redistribution and physical validation require separate evidence.
