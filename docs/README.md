# PrismEngine CLI (`prism`)

`prism` is the command-line tool for creating, configuring, building, and updating multi-platform [PrismEngine](https://prismdocs.omgrod.me) games.

## Installation

Build from source using Cargo:

```sh
cargo build --release
```

The compiled binary will be located at `target/release/prism` (or `target/release/prism.exe` on Windows). Add it to your `PATH` to run `prism` from any directory.

## Quick Start

```sh
# Check your environment for required tools
prism doctor

# Create a new game project
prism init MyGame --author "YourName" --platforms desktop

# Enter the project directory
cd MyGame

# Build and run on Desktop
prism run desktop
```

## Documentation Index

- [Command Reference](./commands.md) — Full list of commands, options, and examples.
- [Supported Platforms](./platforms.md) — Platform targets and required SDKs/toolchains.
- [Updating PrismEngine](./updating.md) — Engine version management with Git tags, preserving local changes, and CI/CD usage.
- [Online Documentation](https://prismdocs.omgrod.me) — Also accessible via `prism docs`.
