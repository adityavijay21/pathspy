# pathspy

A powerful CLI tool for debugging command resolution, PATH conflicts, and binary issues on macOS and Linux.

## Features

- 🔍 Resolve exact executable paths with symlink following
- 📊 Detect shadowed binaries in PATH
- 🔗 Identify shell aliases and functions
- 🩺 Diagnose execution issues (permissions, broken symlinks)
- 🎨 Multiple output formats (pretty, JSON, short)
- ⚡ Fast async scanning with optional caching

## Installation

### Via Homebrew (macOS/Linux)
```bash
brew install pathspy
```

### From Source
```bash
cargo install --git https://github.com/adityavijay21/pathspy
```

## Usage
```bash
# Inspect a command
pathspy python

# Show all matching binaries in PATH
pathspy python --all

# Detect conflicts
pathspy conflicts

# List PATH directories
pathspy path

# Trace command issues
pathspy trace python

# List shell aliases
pathspy aliases

# JSON output
pathspy python --json
```

## License

MIT
