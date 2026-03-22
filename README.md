# http-monitor

A small Rust tool to monitor HTTP endpoints defined in `monitorables.json`.

Features
- Status checks: ensure an endpoint returns an expected HTTP status.
- Duration checks: ensure requests complete within a configured maximum duration.

Getting started

Prerequisites:
- Rust toolchain (rustc + cargo)

Build and run

```bash
cd /home/sai_phyo_hein/rust-projects/http-monitor
cargo build --release
cargo run
```

Configuration

The project reads `monitorables.json` (in the project root) containing a list of monitorable entries. Two supported types:

- `Status` — expects a URL and an `expected_status` (e.g., 200).
- `Duration` — expects a URL and a `max_duration` (in seconds when deserialized to a Duration).

Example `monitorables.json` (simplified):

```json
[
  { "Status": { "url": "https://example.com", "expected_status": 200 } },
  { "Duration": { "url": "https://example.org", "max_duration": 2 } }
]
```

Notes
- The project uses Serde for deserialization of `monitorables.json` into internal types.
- Some helper constructors were removed because instances are created via deserialization.

Reference

This project was built with guidance from the following tutorial:
https://www.youtube.com/watch?v=NXUDvt7JjtI&t=8s

License

Use or modify as you like.
