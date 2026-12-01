use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "systrace",
    version,
    about = "A lightweight Linux CLI system profiler",
    long_about = "SysTrace monitors Linux system resources and provides system diagnostics.",
    after_help = "EXAMPLES:
  systrace
  systrace --system --format json
  systrace --cpu --interval 2
  systrace --memory
  systrace --disk
  systrace --network --interface eth0
  systrace --process --sort memory
  systrace --process --filter-process firefox"
)]
pub struct Cli {
    /// Display the complete system overview
    #[arg(long, visible_alias = "all")]
    system: bool,

    /// Enable continuous CPU monitoring
    #[arg(long)]
    cpu: bool,

    /// Enable continuous memory monitoring
    #[arg(long)]
    memory: bool,

    /// Enable continuous disk monitoring
    #[arg(long)]
    disk: bool,

    /// Enable network traffic monitoring
    #[arg(long)]
    network: bool,

    /// Monitor only the specified network interface
    #[arg(long, value_name = "NAME")]
    interface: Option<String>,

    /// Include the loopback interface
    #[arg(long)]
    include_loopback: bool,

    /// Enable threshold-based resource alerts
    #[arg(long)]
    alerts: bool,

    /// CPU utilization alert threshold (percent)
    #[arg(long, default_value_t = 80.0)]
    cpu_threshold: f64,

    /// Memory utilization alert threshold (percent)
    #[arg(long, default_value_t = 80.0)]
    memory_threshold: f64,

    /// Filesystem utilization alert threshold (percent)
    #[arg(long, default_value_t = 90.0)]
    disk_threshold: f64,

    /// Network throughput alert threshold (MB/s, combined RX + TX)
    #[arg(long, default_value_t = 100.0)]
    network_threshold: f64,

    /// Enable continuous process monitoring
    #[arg(long)]
    process: bool,

    /// Sort processes by CPU or memory utilization
    #[arg(long, value_parser = ["cpu", "memory"], default_value = "cpu")]
    sort: String,

    /// Filter processes by name
    #[arg(long, value_name = "NAME")]
    filter_process: Option<String>,

    /// Monitoring refresh interval in seconds
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u64).range(1..))]
    interval: u64,

    /// Export a diagnostic JSON report to this path
    #[arg(long, value_name = "PATH")]
    report: Option<PathBuf>,

    /// System overview output format
    #[arg(long, value_parser = ["table", "json"], default_value = "table")]
    format: String,
}

pub fn run() {
    let cli = Cli::parse();

    if !crate::system_metrics::is_linux() {
        eprintln!("Error: SysTrace requires a Linux environment.");
        std::process::exit(1);
    }

    let modes = [
        cli.system,
        cli.cpu,
        cli.memory,
        cli.disk,
        cli.network,
        cli.process,
        cli.alerts,
    ];

    if modes.iter().filter(|&&mode| mode).count() > 1 {
        eprintln!("Error: Choose only one monitoring mode.");
        std::process::exit(2);
    }

    if cli.alerts
        && [
            cli.cpu_threshold,
            cli.memory_threshold,
            cli.disk_threshold,
            cli.network_threshold,
        ]
        .iter()
        .any(|value| !value.is_finite() || *value <= 0.0)
    {
        eprintln!("Error: alert thresholds must be finite positive numbers.");
        std::process::exit(2);
    }

    if cli.interface.is_some() && !cli.network {
        eprintln!("Error: --interface requires --network.");
        std::process::exit(2);
    }

    if cli.include_loopback && !cli.network {
        eprintln!("Error: --include-loopback requires --network.");
        std::process::exit(2);
    }

    if (cli.sort != "cpu" || cli.filter_process.is_some()) && !cli.process {
        eprintln!("Error: --sort and --filter-process require --process.");
        std::process::exit(2);
    }

    if cli.report.is_some() && (cli.cpu || cli.memory || cli.disk || cli.network || cli.process) {
        eprintln!("Error: --report is only available in system overview mode.");
        std::process::exit(2);
    }

    if cli.format != "table" && (cli.cpu || cli.memory || cli.disk || cli.network || cli.process) {
        eprintln!("Error: --format is only available in system overview mode.");
        std::process::exit(2);
    }

    if cli.alerts {
        if let Err(error) = crate::system_metrics::alerts::monitor(
            cli.interval,
            cli.cpu_threshold,
            cli.memory_threshold,
            cli.disk_threshold,
            cli.network_threshold,
        ) {
            eprintln!("Alert monitoring failed: {error}");
            std::process::exit(1);
        }
        return;
    }

    if cli.process {
        if let Err(error) = crate::process_monitoring::process::monitor(
            cli.interval,
            &cli.sort,
            cli.filter_process.as_deref(),
        ) {
            eprintln!("Process monitoring failed: {error}");
            std::process::exit(1);
        }
        return;
    }

    if cli.network {
        if let Err(error) = crate::system_metrics::network::monitor(
            cli.interval,
            cli.interface.as_deref(),
            cli.include_loopback,
        ) {
            eprintln!("Network monitoring failed: {error}");
            std::process::exit(1);
        }
        return;
    }

    if cli.disk {
        if let Err(error) = crate::system_metrics::disk::monitor(cli.interval) {
            eprintln!("Disk monitoring failed: {error}");
            std::process::exit(1);
        }
        return;
    }

    if cli.memory {
        if let Err(error) = crate::system_metrics::memory::monitor(cli.interval) {
            eprintln!("Memory monitoring failed: {error}");
            std::process::exit(1);
        }
        return;
    }

    if cli.cpu {
        if let Err(error) = crate::system_metrics::cpu::monitor(cli.interval) {
            eprintln!("CPU monitoring failed: {error}");
            std::process::exit(1);
        }
        return;
    }

    let info = crate::system_metrics::collect();

    if let Some(path) = &cli.report {
        if let Err(error) = crate::reports::export_json(&info, path) {
            eprintln!("Report export failed: {error}");
            std::process::exit(1);
        }
        println!("Diagnostic report written to {}", path.display());
    }

    if cli.format == "json" {
        match serde_json::to_string_pretty(&info) {
            Ok(json) => println!("{json}"),
            Err(error) => {
                eprintln!("Serialization failed: {error}");
                std::process::exit(1);
            }
        }
    } else {
        crate::system_metrics::display(&info);
    }
}
