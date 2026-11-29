# TARGET

<p align="center">
  <img src="assets/icon.ico" alt="TARGET" width="128">
</p>

<h1 align="center">TARGET</h1>

<p align="center">
  A fast and lightweight desktop harness built with <b>Rust</b> and <b>HTML</b>.
</p>

---

## About

**TARGET** is a modern desktop application built with a Rust backend and an HTML-based interface.

Rust provides native performance, memory safety, and reliability, while HTML keeps the UI flexible and easy to maintain. The project is designed to be simple to build, extend, and package for Windows.

## Tech Stack

| Layer | Technology |
|---|---|
| Backend | Rust |
| Frontend | HTML |
| Build system | Cargo |
| Installer | WiX Toolset |

## Features

- Native Rust-powered core
- Lightweight HTML interface
- Fast and reliable builds with Cargo
- Windows MSI installer support
- Clean and modular project structure
- Easy local development workflow

## Project Structure

```text
TARGET/
├── src/            # Rust source code
├── ui/             # HTML interface
├── assets/         # Application assets
├── wix/            # WiX installer configuration
├── build.rs        # Rust build script
├── Cargo.toml      # Project configuration
├── Cargo.lock      # Locked dependencies
└── LICENSE         # License
```

## Requirements

Before building the project, install:

- [Rust](https://www.rust-lang.org/tools/install)
- [Cargo](https://doc.rust-lang.org/cargo/)
- [WiX Toolset](https://wixtoolset.org/) — required only for building the MSI installer

## Build

To build the application, run:

```bash
cargo build 2>&1
```

The compiled binary will be located at:

```text
target/debug/
```

For an optimized release build:

```bash
cargo build --release 2>&1
```

The release binary will be located at:

```text
target/release/
```

## Create MSI Installer

To build a Windows MSI installer, run:

```bash
cargo wix 2>&1
```

The generated installer will be located in:

```text
target/wix/
```

## Run in Development

To run the application locally:

```bash
cargo run 2>&1
```

To check the project for errors without building an executable:

```bash
cargo check 2>&1
```

## License

This project is licensed under the terms of the [LICENSE](LICENSE) file.
