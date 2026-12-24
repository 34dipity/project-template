# Security policy

## Reporting a vulnerability

To report a vulnerability, email [security@yasunobu.dev](mailto:security@yasunobu.dev).
You can also use [GitHub's private reporting form](https://github.com/34dipity/project-template/security/advisories/new).
Keep vulnerability details out of public issues.

The maintainers aim to acknowledge reports within 72 hours.
The maintainers and the reporter agree on a disclosure date based on severity and downstream impact.

## Scope

The policy covers the `tmpl` engine and the layer assets under `.template/layers/`.
Report issues in third-party crates to their maintainers.
The project maintainers track upstream fixes and update the dependencies.

## Supply chain

- Dependencies are pinned via `Cargo.lock` (committed) and updated weekly by Renovate, following the shared [34dipity/renovate-config](https://github.com/34dipity/renovate-config) preset.
  Renovate waits three days after a release before proposing it; minor and patch updates then merge automatically once CI passes, and major updates wait for a maintainer.
  We do not pre-emptively pin to specific patch versions in `Cargo.toml` — `cargo update`, run by Renovate's lock-file maintenance, is the regular cadence.
- GitHub Actions are pinned to commit SHAs and bumped by Renovate.
- Releases of the engine are not currently published to crates.io; the engine is built in-tree from source whenever a generated repository invokes `tmpl apply`.
