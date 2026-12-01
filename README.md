# SysTrace

A lightweight Linux CLI system profiler built with Rust.

## Features

- CPU utilization monitoring (aggregate and per-core)
- Memory and swap usage monitoring
- Disk I/O and filesystem capacity statistics
- Network traffic monitoring by interface
- Process monitoring with CPU/memory sorting and name filtering
- Complete system overview
- Table and JSON output
- Configurable resource threshold alerts
- Versioned JSON diagnostic report export
- CLI argument validation and contextual errors

## Requirements

- Linux environment with `/proc` mounted
- Rust 1.85 or newer
- Cargo

SysTrace reads Linux kernel statistics from `/proc` and filesystem
statistics through `statvfs`. It is also usable in WSL2.

## Installation

Build from source:

    git clone https://github.com/fundamentalprinciple/SysTrace.git
    cd SysTrace
    cargo build --release

The executable is available at:

    ./target/release/systrace

To install it into Cargo's binary directory:

    cargo install --path .

Ensure `~/.cargo/bin` is in your `PATH`.

## Usage

### System overview

    systrace
    systrace --system
    systrace --all
    systrace --system --format json

The default output format is `table`. Use `json` for machine-readable
system information.

### Resource monitoring

Run one monitoring mode at a time:

    systrace --cpu
    systrace --memory
    systrace --disk
    systrace --network
    systrace --process

### Sampling interval

    systrace --cpu --interval 2
    systrace --memory --interval 5

`--interval` specifies the sampling interval in seconds. It defaults
to `1` and must be greater than zero.

### Network options

    systrace --network --interface eth0
    systrace --network --include-loopback

Loopback interfaces are excluded by default.
`--interface` filters monitoring to a specific interface.

### Process options

    systrace --process --sort cpu
    systrace --process --sort memory
    systrace --process --filter-process firefox

Process sorting defaults to CPU utilization.
Process name filtering is case-insensitive.

### Resource alerts

Monitor resource usage and print terminal alerts when thresholds are
reached:

    systrace --alerts

Configure thresholds:

    systrace --alerts --cpu-threshold 80
    systrace --alerts --memory-threshold 85
    systrace --alerts --disk-threshold 90
    systrace --alerts --network-threshold 100

All thresholds must be positive finite numbers.

| Option | Default | Unit |
|---|---:|---|
| `--cpu-threshold` | 80 | Percent |
| `--memory-threshold` | 80 | Percent |
| `--disk-threshold` | 90 | Percent used per filesystem |
| `--network-threshold` | 100 | MB/s combined RX and TX |

Set the sampling interval with `--interval`.

### Diagnostic report export

Export a system overview as a JSON report:

    systrace --report report.json

The report contains:

- `schema_version`: report schema version
- `generated_at_unix`: generation timestamp in UTC Unix seconds
- `system`: system overview containing hostname, kernel version,
  architecture, uptime, memory, and filesystem information

See [docs/REPORT_SCHEMA.md](docs/REPORT_SCHEMA.md) for the report schema.

### Help and version

    systrace --help
    systrace --version

## Development

Format and validate the project:

    cargo fmt --check
    cargo check
    cargo test
    cargo build --release

Run integration tests separately:

    cargo test --test cli

## Project Structure

    src/
    ├── main.rs
    ├── cli/
    ├── process_monitoring/
    ├── reports/
    └── system_metrics/

    tests/
    └── cli.rs

    docs/
    └── REPORT_SCHEMA.md

## License

MIT. See [LICENSE](LICENSE).
