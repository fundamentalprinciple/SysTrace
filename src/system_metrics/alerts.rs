//! Threshold-based alerts for CPU, memory, filesystem, and network usage.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::thread;
use std::time::Duration;

fn cpu_counters() -> io::Result<(u64, u64)> {
    let content = fs::read_to_string("/proc/stat")?;
    let line = content.lines().next().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "missing aggregate CPU counters")
    })?;
    let values: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .map(str::parse)
        .collect::<Result<_, _>>()
        .map_err(io::Error::other)?;
    if values.len() < 4 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid CPU counters",
        ));
    }
    let idle = values[3].saturating_add(*values.get(4).unwrap_or(&0));
    Ok((values.iter().copied().sum(), idle))
}

fn memory_percent() -> io::Result<f64> {
    let content = fs::read_to_string("/proc/meminfo")?;
    let mut total = 0_u64;
    let mut available = 0_u64;

    for line in content.lines() {
        if let Some(value) = line.strip_prefix("MemTotal:") {
            total = value
                .split_whitespace()
                .next()
                .unwrap_or("0")
                .parse()
                .unwrap_or(0);
        } else if let Some(value) = line.strip_prefix("MemAvailable:") {
            available = value
                .split_whitespace()
                .next()
                .unwrap_or("0")
                .parse()
                .unwrap_or(0);
        }
    }

    if total == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "missing total memory",
        ));
    }

    Ok(total.saturating_sub(available) as f64 / total as f64 * 100.0)
}

fn network_bytes() -> io::Result<u64> {
    let content = fs::read_to_string("/proc/net/dev")?;
    Ok(content
        .lines()
        .skip(2)
        .filter_map(|line| {
            let (name, stats) = line.split_once(':')?;
            if name.trim() == "lo" {
                return None;
            }
            let values: Vec<u64> = stats
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<_, _>>()
                .ok()?;
            (values.len() >= 9).then(|| values[0].saturating_add(values[8]))
        })
        .fold(0_u64, u64::saturating_add))
}

fn check(active: &mut HashSet<String>, label: &str, value: f64, threshold: f64, unit: &str) {
    let exceeded = value >= threshold;

    if exceeded && active.insert(label.to_string()) {
        eprintln!(
            "\x1b[1;31m[ALERT]\x1b[0m {label}: {value:.4}{unit} (threshold: {threshold:.4}{unit})"
        );
    } else if !exceeded {
        active.remove(label);
    }
}

/// Monitor resource usage and alert when configured thresholds are reached.
pub fn monitor(
    interval: u64,
    cpu_threshold: f64,
    memory_threshold: f64,
    disk_threshold: f64,
    network_threshold: f64,
) -> io::Result<()> {
    let mut active_alerts = HashSet::new();
    let (mut previous_cpu_total, mut previous_cpu_idle) = cpu_counters()?;
    let mut previous_network = network_bytes()?;

    println!("SysTrace Alert Monitor | Refresh: {interval}s");
    println!(
        "Thresholds: CPU {cpu_threshold:.1}% | Memory {memory_threshold:.1}% | Disk {disk_threshold:.1}% | Network {network_threshold:.1} MB/s"
    );

    loop {
        thread::sleep(Duration::from_secs(interval));

        let (cpu_total, cpu_idle) = cpu_counters()?;
        let total_delta = cpu_total.saturating_sub(previous_cpu_total);
        let idle_delta = cpu_idle.saturating_sub(previous_cpu_idle);
        let cpu_usage = if total_delta > 0 {
            total_delta.saturating_sub(idle_delta) as f64 / total_delta as f64 * 100.0
        } else {
            0.0
        };

        previous_cpu_total = cpu_total;
        previous_cpu_idle = cpu_idle;
        check(
            &mut active_alerts,
            "CPU utilization",
            cpu_usage,
            cpu_threshold,
            "%",
        );
        check(
            &mut active_alerts,
            "Memory utilization",
            memory_percent()?,
            memory_threshold,
            "%",
        );

        for filesystem in super::collect_filesystems() {
            if filesystem.total_bytes == 0 {
                continue;
            }
            let used = filesystem
                .total_bytes
                .saturating_sub(filesystem.available_bytes);
            let percent = used as f64 / filesystem.total_bytes as f64 * 100.0;
            if percent >= disk_threshold {
                check(
                    &mut active_alerts,
                    &format!("Disk {}", filesystem.mount_point),
                    percent,
                    disk_threshold,
                    "%",
                );
            }
        }

        let network = network_bytes()?;
        let rate_mb =
            network.saturating_sub(previous_network) as f64 / interval as f64 / (1024.0 * 1024.0);
        previous_network = network;
        check(
            &mut active_alerts,
            "Network throughput (RX + TX)",
            rate_mb,
            network_threshold,
            " MB/s",
        );
    }
}
