use std::process::Command;

#[test]
fn test_help_flag() {
    let output = Command::new("cargo")
        .args(["run", "--", "--help"])
        .output()
        .expect("Failed to run");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Terminal BAM file viewer"));
    assert!(stdout.contains("--reference"));
}

#[test]
fn test_missing_bam() {
    let output = Command::new("cargo")
        .args(["run", "--", "nonexistent.bam"])
        .output()
        .expect("Failed to run");
    assert!(!output.status.success());
}
