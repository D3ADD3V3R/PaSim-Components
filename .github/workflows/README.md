# Components CI

The workflow builds and validates this checkout independently on native Windows x64, Linux x64 and macOS ARM64. After fetching locked Cargo dependencies, build, format, lint, test, Rustdoc and catalog validation run offline. Both valid and invalid fixtures are checked; a valid manifest is not evidence that a physical model has been verified.
