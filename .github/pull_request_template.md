## Description

Please include a summary of the changes and which issue (if any) is addressed.

Fixes #(issue)

## Type of Change

- [ ] Bug fix (non-breaking change which fixes an issue)
- [ ] New feature (non-breaking change which adds functionality)
- [ ] Breaking change (fix or feature that would cause existing functionality to not work as expected)
- [ ] Documentation update
- [ ] Performance improvement / Refactoring

## Architecture & FOSS Guidelines

- [ ] Separation of Concerns: Core logic is decoupled from UI presentation.
- [ ] Offline / Local First: Does not introduce mandatory cloud/network calls or telemetry.
- [ ] Cross-Platform: Tested or compatible across Windows, Linux, and macOS.
- [ ] Config & State: Does not hardcode local repository paths; uses standard config loaders.

## How Has This Been Tested?

Please describe the tests that you ran to verify your changes.

- [ ] Unit / Integration tests (`pytest`)
- [ ] GUI manual verification
- [ ] CLI manual verification (`insightron-cli`)
- [ ] Batch processing verification

## Checklist

- [ ] My code follows the style guidelines of this project (Ruff / PEP 8).
- [ ] I have performed a self-review of my own code.
- [ ] I have commented my code, particularly in hard-to-understand areas.
- [ ] I have made corresponding changes to the documentation (README / USER_MANUAL / docs).
- [ ] My changes generate no new warnings or unhandled exceptions.
