# File Compression Tool

🗜️ **File Compression Tool** is a simple Rust command-line utility that lets you compress and decompress files in Gzip format using the **flate2** crate. It provides an interactive menu, buffered I/O for performance, and clear status messages.

## Features

- **Compress** any file to `.gz` format  
- **Decompress** `.gz` archives back to their original form  
- Uses **BufReader** and **BufWriter** for efficient disk operations  
- Clear, interactive prompts and status feedback

## Prerequisites

- Rust toolchain (rustc & Cargo) installed: https://www.rust-lang.org/tools/install  
- The `flate2` crate (version `1.0`) listed in your `Cargo.toml`:
  ```toml
  [dependencies]
  flate2 = "1.0"
