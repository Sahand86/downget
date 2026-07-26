DownGet

A highly concurrent, async command-line download manager written in Rust.

This project was built as a deep-dive into systems programming, focusing on mastering asynchronous I/O, memory management (Stack/Heap), and low-level network control using the Tokio runtime.

Features:
- Parallel chunked downloading (Multi-part)
- Auto pause/resume (HTTP Range)
- Rate limiting & Exponential backoff retry
- SHA-256 checksum verification
- Scheduled downloads & Silent mode
- Auth (Basic/Bearer) & Proxy support

Usage:
cargo build --release
./target/release/downget start <URL> [OPTIONS]

Example:
./target/release/downget start https://example.com/file.zip --limit 1M --sha256 <HASH>

Options:
-o, --output <FILE>      Output file path
-l, --limit <SPEED>      Limit speed (e.g., 500K, 1M)
--sha256 <HASH>          Verify SHA-256 hash
--at <DATETIME>          Schedule download (YYYY-MM-DD HH:MM:SS)
-u, --user <USER:PASS>   Basic auth
-t, --token <TOKEN>      Bearer token
-x, --proxy <URL>        Proxy URL
-s, --silent             Silent mode
--delete-on-fail         Delete file if checksum fails
