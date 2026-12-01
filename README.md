# SysTrace

A lightweight Linux CLI system profiler built with Rust.

## Features

- CPU utilization monitoring
- Memory usage monitoring
- Disk and filesystem statistics
- Network traffic monitoring
- Process monitoring with CPU/memory sorting and name filtering
- Complete system overview
- Table and JSON output for system information
- Configurable monitoring intervals
- CLI argument validation and contextual errors

## Requirements

- Linux environment
- Rust 1.85 or newer
- Cargo

## Installation

    git clone https://github.com/fundamentalprinciple/SysTrace.git
    cd SysTrace
    cargo build --release

## Usage

### System overview

    systrace
    systrace --system
    systrace --all
    systrace --system --format json

### Resource monitoring

    systrace --cpu
    systrace --memory
    systrace --disk
    systrace --network
    systrace --process

### Sampling interval

    systrace --cpu --interval 2
    systrace --memory --interval 5

Interval is specified in seconds and defaults to 1.

### Network options

    systrace --network --interface eth0
    systrace --network --include-loopback

Loopback interfaces are excluded by default.

### Process options

    systrace --process --sort cpu
    systrace --process --sort memory
    systrace --process --filter-process firefox

Process sorting defaults to CPU utilization.

### Help

    systrace --help
    systrace --version

## Development

    cargo fmt --check
    cargo check
    cargo test

## Project Structure

    src/
    ├── main.rs
    ├── cli/
    ├── process_monitoring/
    ├── reports/
    └── system_metrics/

## License

MIT
