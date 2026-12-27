//! Offline validation of the bundled v1 component manifest contract (UNIT-01).
//!
//! The validator validates metadata, not physical behavior or rights ownership.
//! It does not open assets or compile schemas supplied by callers.

use std::{collections::BTreeSet, error::Error, fmt};

use serde_json::Value;

/// Maximum encoded size of a component manifest.
pub const MAX_MANIFEST_BYTES: usize = 64 * 1024;
/// Canonical version-1 JSON Schema, bundled in this package.
pub const MANIFEST_SCHEMA: &str = include_str!("../schema/component-v1.schema.json");

/// Identity from a successfully validated manifest.
#[derive(Debug, PartialEq, Eq)]
pub struct ManifestIdentity {
    /// Namespaced component identifier.
    pub id: String,
    /// Component model version, distinct from the schema version.
    pub version: String,
}

/// Failure to build the embedded schema validator.
#[derive(Debug)]
pub struct SchemaError(String);

impl fmt::Display for SchemaError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "invalid bundled component schema: {}", self.0)
    }
}

impl Error for SchemaError {}

/// Why an input was not accepted as a v1 manifest.
#[derive(Debug)]
pub enum ManifestError {
    /// The encoded input exceeded [MAX_MANIFEST_BYTES].
    TooLarge,
    /// The input was not valid JSON.
    Json(serde_json::Error),
    /// The input declared a different integer schema version.
    UnsupportedVersion(u64),
    /// An instance field failed the bundled schema.
    Schema {
        /// JSON Pointer to the invalid field; empty means the root.
        path: String,
        /// Validator diagnostic.
        message: String,
    },
    /// Two declarations in the same collection have the same ID.
    DuplicateId {
        /// Collection containing the conflict.
        collection: &'static str,
        /// Conflicting ID.
        id: String,
    },
    /// A decimal parameter does not fit the signed 64-bit value range.
    IntegerOutOfRange {
        /// Parameter whose bound or default is invalid.
        id: String,
        /// Invalid field name.
        field: &'static str,
    },
    /// The default is outside its declared inclusive range, or the bounds are reversed.
    ParameterRange(String),
    /// Resistance, capacitance and absolute temperature cannot have a negative minimum.
    NegativeParameterMinimum(String),
}

impl fmt::Display for ManifestError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge => write!(formatter, "manifest exceeds {MAX_MANIFEST_BYTES} bytes"),
            Self::Json(error) => write!(formatter, "invalid JSON: {error}"),
            Self::UnsupportedVersion(version) => write!(
                formatter,
                "unsupported schema version {version}; expected 1"
            ),
            Self::Schema { path, message } => {
                let path = if path.is_empty() { "<root>" } else { path };
                write!(formatter, "schema violation at {path}: {message}")
            }
            Self::DuplicateId { collection, id } => {
                write!(formatter, "duplicate {collection} ID: {id}")
            }
            Self::IntegerOutOfRange { id, field } => {
                write!(formatter, "parameter {id} {field} does not fit in i64")
            }
            Self::ParameterRange(id) => write!(
                formatter,
                "parameter {id} must satisfy minimum <= default <= maximum"
            ),
            Self::NegativeParameterMinimum(id) => {
                write!(formatter, "parameter {id} cannot have a negative minimum")
            }
        }
    }
}

impl Error for ManifestError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            _ => None,
        }
    }
}

/// Reusable validator for one bundled schema. No network or file references are resolved.
///
/// ```
/// use pasim_components::ManifestValidator;
/// let validator = ManifestValidator::new()?;
/// let resistor = include_bytes!("../examples/component.example.json");
/// assert_eq!(validator.validate(resistor)?.id, "example.resistor");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct ManifestValidator {
    schema: jsonschema::Validator,
}

impl ManifestValidator {
    /// Compiles the single trusted schema bundled in the crate.
    ///
    /// # Errors
    ///
    /// Returns [SchemaError] if the bundled document cannot be parsed or compiled.
    pub fn new() -> Result<Self, SchemaError> {
        let value: Value = serde_json::from_str(MANIFEST_SCHEMA)
            .map_err(|error| SchemaError(error.to_string()))?;
        let schema =
            jsonschema::draft202012::new(&value).map_err(|error| SchemaError(error.to_string()))?;
        Ok(Self { schema })
    }

    /// Validates one manifest from bytes, without opening files or modifying data.
    ///
    /// # Errors
    ///
    /// Rejects oversized or malformed JSON, unknown schema versions, invalid
    /// fields, duplicate identifiers and invalid parameter bounds.
    pub fn validate(&self, bytes: &[u8]) -> Result<ManifestIdentity, ManifestError> {
        if bytes.len() > MAX_MANIFEST_BYTES {
            return Err(ManifestError::TooLarge);
        }
        let document: Value = serde_json::from_slice(bytes).map_err(ManifestError::Json)?;
        if let Some(version) = document.get("schema_version").and_then(Value::as_u64)
            && version != 1
        {
            return Err(ManifestError::UnsupportedVersion(version));
        }
        self.schema
            .validate(&document)
            .map_err(|error| ManifestError::Schema {
                path: error.instance_path().to_string(),
                message: error.to_string(),
            })?;

        unique_items(&document, "ports")?;
        for parameter in unique_items(&document, "parameters")? {
            validate_parameter(parameter)?;
        }
        Ok(ManifestIdentity {
            id: string_field(&document, "id")?.to_owned(),
            version: string_field(&document, "version")?.to_owned(),
        })
    }
}

fn unique_items<'a>(
    document: &'a Value,
    collection: &'static str,
) -> Result<&'a [Value], ManifestError> {
    let items = document[collection]
        .as_array()
        .ok_or_else(|| inconsistent_field(collection))?;
    let mut ids = BTreeSet::new();
    for item in items {
        let id = string_field(item, "id")?;
        if !ids.insert(id) {
            return Err(ManifestError::DuplicateId {
                collection,
                id: id.to_owned(),
            });
        }
    }
    Ok(items)
}

fn validate_parameter(parameter: &Value) -> Result<(), ManifestError> {
    let id = string_field(parameter, "id")?;
    let number = |field| {
        string_field(parameter, field)?.parse::<i64>().map_err(|_| {
            ManifestError::IntegerOutOfRange {
                id: id.to_owned(),
                field,
            }
        })
    };
    let minimum = number("minimum")?;
    let default = number("default")?;
    let maximum = number("maximum")?;
    if minimum > default || default > maximum {
        return Err(ManifestError::ParameterRange(id.to_owned()));
    }
    // Voltage is the only signed parameter quantity in the v1 unit vocabulary.
    if minimum < 0 && string_field(parameter, "unit")? != "mV" {
        return Err(ManifestError::NegativeParameterMinimum(id.to_owned()));
    }
    Ok(())
}

fn string_field<'a>(value: &'a Value, field: &str) -> Result<&'a str, ManifestError> {
    value[field]
        .as_str()
        .ok_or_else(|| inconsistent_field(field))
}

fn inconsistent_field(field: &str) -> ManifestError {
    ManifestError::Schema {
        path: format!("/{field}"),
        message: "bundled schema and semantic validator disagree on this field".into(),
    }
}
