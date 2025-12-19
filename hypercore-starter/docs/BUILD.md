# Hypercore Build Guide

This document provides instructions for building Hypercore components, including the Rust libraries and Python wheels.

## Prerequisites

### Rust Setup

1. Install Rust using rustup:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. Ensure you have the stable toolchain:
   ```bash
   rustup default stable
   ```

3. Add required targets (if building for multiple platforms):
   ```bash
   # For macOS
   rustup target add x86_64-apple-darwin aarch64-apple-darwin
   
   # For Linux
   rustup target add x86_64-unknown-linux-gnu
   
   # For Windows
   rustup target add x86_64-pc-windows-msvc
   ```

### Python Setup

1. Install Python 3.9 or later:
   ```bash
   # On macOS
   brew install python@3.9
   
   # On Ubuntu
   sudo apt-get install python3.9 python3.9-dev python3.9-venv
   
   # On Windows
   # Download from python.org
   ```

2. Create a virtual environment:
   ```bash
   python3.9 -m venv venv
   source venv/bin/activate  # On Windows: venv\Scripts\activate
   ```

3. Install build dependencies:
   ```bash
   pip install maturin pytest
   ```

## Building Rust Components

### Building the Core Libraries

1. Clone the repository:
   ```bash
   git clone https://github.com/your-org/hypercore-starter.git
   cd hypercore-starter
   ```

2. Build all crates:
   ```bash
   cargo build --release
   ```

3. Run tests:
   ```bash
   cargo test --release
   ```

### Building Individual Crates

- Engine Core:
  ```bash
  cd crates/engine_core
  cargo build --release
  ```

- Settlement Core:
  ```bash
  cd crates/settlement_core
  cargo build --release
  ```

- Engine FFI:
  ```bash
  cd crates/engine_ffi
  cargo build --release
  ```

## Building Python Wheels

### Using Maturin

1. Build the wheel:
   ```bash
   maturin build -m crates/engine_ffi/Cargo.toml --release
   ```

2. Install the wheel:
   ```bash
   pip install target/wheels/*.whl
   ```

### Building for Multiple Python Versions

To build wheels compatible with multiple Python versions:

```bash
maturin build -m crates/engine_ffi/Cargo.toml --release --compatibility manylinux2014
```

### Building for Specific Python Version

To build for Python 3.9 specifically:

```bash
maturin build -m crates/engine_ffi/Cargo.toml --release --python /path/to/python3.9
```

## Cross-Compilation

### Linux to Windows

1. Install MinGW:
   ```bash
   sudo apt-get install mingw-w64
   ```

2. Add the Windows target:
   ```bash
   rustup target add x86_64-pc-windows-gnu
   ```

3. Build:
   ```bash
   cargo build --target x86_64-pc-windows-gnu --release
   ```

### macOS Universal Binaries

To build universal binaries for both Intel and Apple Silicon:

```bash
cargo build --target x86_64-apple-darwin --release
cargo build --target aarch64-apple-darwin --release
lipo -create -output target/release/libhypercore.dylib \
  target/x86_64-apple-darwin/release/libhypercore.dylib \
  target/aarch64-apple-darwin/release/libhypercore.dylib
```

## CI/CD Integration

The repository includes GitHub Actions workflows for automated building and testing:

- `.github/workflows/ci.yml`: Runs tests and builds wheels
- `.github/workflows/release.yml`: Creates releases with pre-built artifacts

## Troubleshooting

### Common Issues

1. **Missing Dependencies on Linux**:
   ```bash
   sudo apt-get install build-essential libssl-dev pkg-config
   ```

2. **Linking Errors**:
   - Ensure you have the latest Rust toolchain
   - Check for conflicting dependencies with `cargo tree`

3. **Python Wheel Building Issues**:
   - Ensure maturin is up to date: `pip install -U maturin`
   - Check Python development headers are installed

### Debugging Build Issues

1. Enable verbose output:
   ```bash
   RUST_BACKTRACE=1 cargo build -v
   ```

2. Check for warnings:
   ```bash
   cargo clippy
   ```

## Performance Optimization

For production builds, consider these optimizations:

1. Enable Link-Time Optimization (LTO):
   ```toml
   # In Cargo.toml
   [profile.release]
   lto = true
   ```

2. Enable codegen units:
   ```toml
   [profile.release]
   codegen-units = 1
   ```

3. Profile-guided optimization:
   ```bash
   # Generate profile
   RUSTFLAGS="-Cprofile-generate=/tmp/pgo-data" cargo build --release
   
   # Use the profile
   RUSTFLAGS="-Cprofile-use=/tmp/pgo-data" cargo build --release
   ```

## Documentation Generation

Generate documentation:

```bash
cargo doc --no-deps --open