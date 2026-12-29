# bankai

Manage versions and crates.io releases for Cargo projects.

## Install

Install the published CLI with Cargo:

```bash
cargo install bankai
```

The installed binary is `bnk`:

```bash
bnk --help
```

## Quick start

Run from a crate or workspace:

```bash
bnk bump patch
bnk --dry-run release --version 1.2.0
bnk publish
```

Add `--dry-run` to preview changes or publish commands without writing or publishing.

## Guides

- [Documentation index](README.md)
- [Versioning guide](guides/versioning.md)
- [Workspace guide](guides/workspaces.md)
- [Operator manual](manual.md)
