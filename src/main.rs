//! Command-line entry point for validation of local component manifest files.

use std::{
    env, fs,
    io::{self, Read},
    path::Path,
    process::ExitCode,
};

use pasim_components::{MAX_MANIFEST_BYTES, ManifestValidator};

fn main() -> ExitCode {
    let paths: Vec<_> = env::args_os().skip(1).collect();
    if paths.is_empty() {
        eprintln!("Usage: pasim-component-check <manifest.json> [...]");
        return ExitCode::from(2);
    }
    let validator = match ManifestValidator::new() {
        Ok(validator) => validator,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let mut valid = true;
    for path in paths {
        let path = Path::new(&path);
        match read_manifest(path) {
            Ok(bytes) => match validator.validate(&bytes) {
                Ok(identity) => println!(
                    "{}: {} @ {} is valid",
                    path.display(),
                    identity.id,
                    identity.version
                ),
                Err(error) => {
                    valid = false;
                    eprintln!("{}: {error}", path.display());
                }
            },
            Err(error) => {
                valid = false;
                eprintln!("{}: {error}", path.display());
            }
        }
    }
    if valid {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn read_manifest(path: &Path) -> io::Result<Vec<u8>> {
    if !fs::metadata(path)?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a regular file",
        ));
    }
    let file = fs::File::open(path)?;
    let mut bytes = Vec::new();
    file.take(MAX_MANIFEST_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}
