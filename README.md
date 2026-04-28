# Dev Tools

A desktop application for managing development tools and workflows.

## Features

- **Scala Project Management** - Manage and organize Scala projects
- **Docker Container Management** - Monitor and control Docker containers
- **Database Tools** - Database connection and management utilities
- **SBT Cleanup** - Clean up SBT caches and artifacts

## Installation

### From Releases

Download the latest release for your platform from the [Releases](https://github.com/dasunNimantha/dev-tools/releases) page.

### From Source

```bash
# Clone the repository
git clone https://github.com/dasunNimantha/dev-tools.git
cd dev-tools

# Build
cargo build --release

# Run
./target/release/dev-tools
```

## Development

### Setup Git Hooks

```bash
./scripts/setup-hooks.sh
```

This enables pre-commit hooks for automatic linting.

### Build

```bash
cargo build
```

### Run Tests

```bash
cargo test
```

## License

MIT
a