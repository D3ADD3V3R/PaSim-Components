# Components CI

The workflow builds and validates this checkout independently on native Windows x64, Linux x64 and macOS ARM64. After fetching locked Cargo dependencies, build, format, lint, test, Rustdoc and catalog validation run offline. Both valid and invalid fixtures are checked; a valid manifest is not evidence that a physical model has been verified.

The native matrix also builds and tests the release profile with the same locked offline dependency set. The separate Linux coverage workflow retains the README badge and reports. Neither workflow publishes a validator release.
