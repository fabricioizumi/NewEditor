# Tree Editor

A cross-platform, Tree-sitter based code editor inspired by VS Code, Emacs, and IntelliJ IDEA.

## Features

- **Tree-sitter** parsing and highlighting foundation
- Efficient large file handling with **ropey**
- Plugin system (trait-based, easy to extend)
- Native **Git** plugin (status, branch)
- Multiple built-in themes (VS Code Dark+/Light+, Darcula, Emacs Classic)
- **Interactive Terminal** (real PTY with bash/PowerShell via portable-pty)
- **Richer Web/Mobile Preview panel** with direct commands for Flutter, adb, and browser open
- Tree-sitter highlighting with queries for Rust, C, C++, CMake, Dart (extendable)
- Customizable UI via themes
- Cross-platform: Rust → Windows, Linux, macOS, ARM, ARM64, x86_64

## Building

### Prerequisites
- Rust 1.80+ (https://rustup.rs)
- For Windows cross-compilation from Linux: `cargo install cross` or use GitHub Actions

### Linux x86_64
```bash
cargo build --release
# Binary: target/release/tree-editor
```

### Windows x86_64 (from Linux)
```bash
rustup target add x86_64-pc-windows-gnu
# Install mingw
sudo apt install gcc-mingw-w64
cargo build --release --target x86_64-pc-windows-gnu
```

Or use `cross`:
```bash
cargo install cross
cross build --release --target x86_64-pc-windows-gnu
```

### ARM / ARM64
```bash
rustup target add aarch64-unknown-linux-gnu
# or armv7-unknown-linux-gnueabihf
cargo build --release --target aarch64-unknown-linux-gnu
```

## Installers

### Linux (simple AppImage or binary)
After building, you can package with:
- `cargo install cargo-deb` then `cargo deb` for .deb
- Or just distribute the binary

### Windows
Use `cargo-wix` or Inno Setup / NSIS on the .exe.

## Extending

### Adding a language
1. Add the `tree-sitter-XXX` crate to Cargo.toml
2. Register in `language.rs`
3. Add highlight queries (see tree-sitter-highlight docs)

### Plugins
Implement the `Plugin` trait and register in `main.rs`.

### Themes
Add to `Theme::all_defaults()` or load from JSON/TOML.

## Notes
This is a solid foundation / prototype. Full production features (LSP autocomplete, full highlighting queries for all languages, multi-cursor, terminal, debugger, etc.) can be added incrementally. Tree-sitter + ropey makes large files and incremental parsing fast.

For complete language support matching all requested languages, additional grammar crates or vendored grammars are needed.
