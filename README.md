# PaSim-Components

Public data-only component definitions, their version-1 JSON Schema and an offline validator. The reference definitions are original illustrations, not simulated or physically validated models.

Build and test this checkout independently with the pinned Rust toolchain:

```sh
cargo fetch --locked
cargo test --locked --offline
cargo run --locked --offline --bin pasim-component-check -- examples/component.example.json examples/voltage-source.component.json examples/temperature-probe.component.json
```

The [manifest contract](docs/MANIFEST_V1.md) defines IDs, provenance, ports, units and exact parameter bounds. The JSON layout is in [the bundled schema](schema/component-v1.schema.json); the validator also checks constraints that require comparing fields. The [asset policy](ASSET_POLICY.md) explains why v1 has no external assets. No SDK or private host checkout is required.
