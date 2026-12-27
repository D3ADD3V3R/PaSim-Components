# Component manifest v1

The [JSON Schema](../schema/component-v1.schema.json) is a Draft 2020-12 data contract. The local validator adds uniqueness and exact numeric checks. It is not a loader, executable model, SDK ABI, or endorsement of physical behavior.

| Field | Contract |
|---|---|
| `schema_version` | `1`. Unsupported revisions are rejected; there is no silent migration. |
| `id` | Stable, lowercase namespace and name separated by dots, e.g. `example.resistor`. |
| `version` | Numeric `major.minor.patch` of the definition, independent of the schema. No pre-release syntax in v1. |
| `metadata` | Display name, description, author, original provenance, `Apache-2.0` and `illustrative-only` validation status. |
| `ports` | One to 64 directed signal declarations. IDs are unique in the list. Voltage uses V, current A and absolute temperature K; incompatible unit/quantity combinations are rejected (UNIT-01). These are not conservation-law engine ports or KiCad pin mappings. |
| `parameters` | Up to 64 uniquely named quantities. `minimum`, `default` and `maximum` are exact signed 64-bit decimal strings with inclusive bounds in order. Units are mOhm (milliohms), pF (picofarads), mK (millikelvins) and mV (millivolts). Only voltage permits a negative minimum. Use the spelled unit; no implicit conversion or rounding occurs. |
| `assets` | Empty list. See the [asset policy](../ASSET_POLICY.md) for v1 scope and future provenance requirements. |

Unknown fields, malformed JSON and manifests over 64 KiB are rejected. The schema checks the parsed JSON object; do not rely on duplicate JSON object members, which are not interoperable. The validator explicitly rejects duplicate port or parameter identifiers within their respective lists. It validates explicitly supplied local manifest files, never resolves a reference from a manifest, and uses no network or filesystem schema retrieval.

See the [resistor](../examples/component.example.json), [voltage source](../examples/voltage-source.component.json) and [temperature probe](../examples/temperature-probe.component.json) for original positive examples. The [wrong-unit fixture](../tests/fixtures/invalid-unit.component.json) is intentionally invalid and is not part of the catalog.

## Validator dependencies

[jsonschema 0.67.0](https://crates.io/crates/jsonschema/0.67.0) (MIT) checks the Draft 2020-12 contract directly rather than emulating JSON Schema in application code. [serde_json 1.0.157](https://crates.io/crates/serde_json/1.0.157) (MIT OR Apache-2.0) parses JSON and supplies the instance representation. Both are pinned crates.io releases and compiled into the validator. Neither the standard library nor a private host is used to implement JSON parsing or JSON Schema semantics.

The [lockfile](../Cargo.lock) records 74 external packages across all targets. The resolver enables no optional features on `jsonschema`, including no HTTP, file or asynchronous schema retrieval. Cargo resolution contains no HTTP/TLS stack or Tokio on the three native targets; an all-target lock entry for Tokio is a WebAssembly dependency of `js-sys`, not a native runtime requirement. These claims concern dependency resolution, not native test results on every platform.

The [repository license](../LICENSE) covers the original catalog and code, not each dependency. Use `cargo metadata --locked --offline --format-version 1` for the published dependency license metadata. Retain the selected permissive license texts and mandatory Unicode terms when preparing a distribution. A release notice bundle and a full advisory audit are separate from v1 manifest validation.
