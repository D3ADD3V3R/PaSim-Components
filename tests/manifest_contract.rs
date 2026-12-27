//! Public v1 catalog and validator fixtures (UNIT-01).

use std::{path::Path, process::Command};

use pasim_components::{MANIFEST_SCHEMA, MAX_MANIFEST_BYTES, ManifestError, ManifestValidator};
use serde_json::{Value, json};

const RESISTOR: &[u8] = include_bytes!("../examples/component.example.json");
const SOURCE: &[u8] = include_bytes!("../examples/voltage-source.component.json");
const TEMPERATURE: &[u8] = include_bytes!("../examples/temperature-probe.component.json");

fn resistor() -> Value {
    serde_json::from_slice(RESISTOR).unwrap()
}

fn validate_edit(
    validator: &ManifestValidator,
    edit: impl FnOnce(&mut Value),
) -> Result<pasim_components::ManifestIdentity, ManifestError> {
    let mut manifest = resistor();
    edit(&mut manifest);
    validator.validate(&serde_json::to_vec(&manifest).unwrap())
}

#[test]
fn v1_schema_and_all_original_reference_definitions_are_valid() {
    let schema = serde_json::from_str::<Value>(MANIFEST_SCHEMA).unwrap();
    jsonschema::meta::validate(&schema).unwrap();
    let validator = ManifestValidator::new().unwrap();
    for (bytes, expected) in [
        (RESISTOR, "example.resistor"),
        (SOURCE, "example.voltage_source"),
        (TEMPERATURE, "example.temperature_probe"),
    ] {
        let identity = validator.validate(bytes).unwrap();
        assert_eq!(identity.id, expected);
        assert_eq!(identity.version, "0.1.0");
    }
}

#[test]
fn v1_rejects_bad_versions_ids_provenance_and_external_payloads() {
    let validator = ManifestValidator::new().unwrap();
    assert!(matches!(
        validate_edit(&validator, |value| value["schema_version"] = json!(2)),
        Err(ManifestError::UnsupportedVersion(2))
    ));
    for (pointer, replacement) in [
        ("/id", json!("Resistor")),
        ("/version", json!("1.00.0")),
        ("/metadata/license", json!("unknown")),
        ("/metadata/validation", json!("solver-verified")),
        (
            "/assets",
            json!([{"path": "../model.lib", "license": "Apache-2.0"}]),
        ),
    ] {
        let result = validate_edit(&validator, |value| {
            *value.pointer_mut(pointer).unwrap() = replacement;
        });
        assert!(
            matches!(result, Err(ManifestError::Schema { .. })),
            "{pointer}: {result:?}"
        );
    }
    assert!(matches!(
        validate_edit(&validator, |value| value["$ref"] =
            json!("https://example.invalid/schema")),
        Err(ManifestError::Schema { .. })
    ));
}

#[test]
fn unit_01_rejects_wrong_dimensions_and_duplicate_port_or_parameter_ids() {
    let validator = ManifestValidator::new().unwrap();
    assert!(matches!(
        validate_edit(&validator, |value| value["ports"][0]["unit"] = json!("A")),
        Err(ManifestError::Schema { .. })
    ));
    for collection in ["ports", "parameters"] {
        let result = validate_edit(&validator, |value| {
            let duplicate = value[collection][0].clone();
            value[collection].as_array_mut().unwrap().push(duplicate);
        });
        assert!(matches!(
            result,
            Err(ManifestError::DuplicateId { collection: actual, .. }) if actual == collection
        ));
    }
}

#[test]
fn unit_01_checks_exact_bounds_and_rejects_noncanonical_values() {
    let validator = ManifestValidator::new().unwrap();
    assert!(
        validate_edit(&validator, |value| {
            value["parameters"][0]["maximum"] = json!("9223372036854775807");
        })
        .is_ok()
    );
    assert!(matches!(
        validate_edit(&validator, |value| value["parameters"][0]["maximum"] =
            json!("9223372036854775808")),
        Err(ManifestError::IntegerOutOfRange {
            field: "maximum",
            ..
        })
    ));
    assert!(matches!(
        validate_edit(&validator, |value| value["parameters"][0]["default"] =
            json!("0")),
        Err(ManifestError::ParameterRange(_))
    ));
    assert!(matches!(
        validate_edit(&validator, |value| value["parameters"][0]["minimum"] =
            json!("-1")),
        Err(ManifestError::NegativeParameterMinimum(_))
    ));
    for invalid in [json!("1e3"), json!(1000), json!("-0")] {
        assert!(matches!(
            validate_edit(&validator, |value| value["parameters"][0]["default"] =
                invalid),
            Err(ManifestError::Schema { .. })
        ));
    }
}

#[test]
fn input_size_and_json_errors_are_reported_before_schema_work() {
    let validator = ManifestValidator::new().unwrap();
    assert!(matches!(
        validator.validate(&vec![b' '; MAX_MANIFEST_BYTES + 1]),
        Err(ManifestError::TooLarge)
    ));
    assert!(matches!(
        validator.validate(b"{"),
        Err(ManifestError::Json(_))
    ));
}

#[test]
fn native_validator_checks_files_and_returns_nonzero_for_a_bad_manifest() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let run = |paths: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_pasim-component-check"))
            .current_dir(root)
            .args(paths)
            .output()
            .unwrap()
    };
    let valid = run(&[
        "examples/component.example.json",
        "examples/voltage-source.component.json",
        "examples/temperature-probe.component.json",
    ]);
    assert!(
        valid.status.success(),
        "{}",
        String::from_utf8_lossy(&valid.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&valid.stdout).lines().count(), 3);

    let invalid = run(&["tests/fixtures/invalid-unit.component.json"]);
    assert_eq!(invalid.status.code(), Some(1));
    assert!(invalid.stdout.is_empty());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("schema violation at /ports/0"));
}
