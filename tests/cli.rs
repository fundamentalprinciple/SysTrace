use std::fs;
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_systrace"))
        .args(args)
        .output()
        .expect("failed to execute SysTrace")
}

#[test]
fn help_displays_supported_options() {
    let output = run(&["--help"]);
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(output.status.success());
    for option in [
        "--cpu",
        "--memory",
        "--disk",
        "--network",
        "--process",
        "--alerts",
        "--report",
        "--format",
    ] {
        assert!(stdout.contains(option), "missing option: {option}");
    }
}

#[test]
fn version_command_succeeds() {
    let output = run(&["--version"]);

    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("systrace"));
}

#[test]
fn conflicting_monitoring_modes_are_rejected() {
    let output = run(&["--cpu", "--memory"]);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Choose only one monitoring mode"));
}

#[test]
fn interface_without_network_mode_is_rejected() {
    let output = run(&["--interface", "eth0"]);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--interface requires --network"));
}

#[test]
fn zero_interval_is_rejected() {
    let output = run(&["--cpu", "--interval", "0"]);

    assert!(!output.status.success());
}

#[test]
fn invalid_output_format_is_rejected() {
    let output = run(&["--system", "--format", "yaml"]);

    assert!(!output.status.success());
}

#[test]
fn report_is_exported_as_versioned_json() {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();

    let path = std::env::temp_dir().join(format!(
        "systrace-test-{}-{timestamp}.json",
        std::process::id()
    ));
    let path_string = path.to_str().unwrap();

    let output = run(&["--report", path_string]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let contents = fs::read_to_string(&path).expect("report was not created");
    let report: serde_json::Value =
        serde_json::from_str(&contents).expect("report is not valid JSON");

    assert_eq!(report["schema_version"], 1);
    assert!(report["generated_at_unix"].as_u64().is_some());
    assert!(report["system"]["hostname"].is_string());
    assert!(report["system"]["kernel_version"].is_string());
    assert!(report["system"]["architecture"].is_string());
    assert!(report["system"]["memory"].is_object());
    assert!(report["system"]["filesystems"].is_array());

    fs::remove_file(path).unwrap();
}

#[test]
fn report_is_rejected_in_monitoring_mode() {
    let output = run(&["--cpu", "--report", "/tmp/systrace-invalid-report.json"]);

    assert!(!output.status.success());
}
