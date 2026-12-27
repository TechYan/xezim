//! A periodic diagnostic must not overtake an earlier $display (§21.2.1)
//! in the CLI's combined log.

#[cfg(unix)]
#[test]
fn progress_follows_completed_display_lines() {
    use std::fs;
    use std::process::Command;

    let dir = std::env::temp_dir().join(format!("xezim_progress_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    // §20.17.1: cross a full progress interval within one simulation step.
    // Create the buffered writer only after the delay. No assumption about
    // simulation speed, the host's wall clock, or the number of diagnostics.
    let src = r#"
module top;
  initial begin
    int code;
    #4;
    code = $system("sleep 1");
    if (code != 0) $fatal(1, "delay failed");
    $display("BUFFERED @ %0d", $time);
    #1;
    $display("SECOND @ %0d", $time);
    #1;
    $finish;
  end
endmodule
"#;
    fs::write(dir.join("top.sv"), src).unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_xezim"))
        .current_dir(&dir)
        .env_remove("XEZIM_DUMP_INLINE")
        .env("XEZIM_PROGRESS", "1")
        .args([
            "--simulate",
            "--no-cache",
            "--error-exit",
            "--log",
            "run.log",
            "top.sv",
        ])
        .output()
        .expect("run simulator");
    let log = fs::read_to_string(dir.join("run.log")).unwrap();
    fs::remove_file(dir.join("run.log")).unwrap();
    fs::remove_file(dir.join("top.sv")).unwrap();
    let _ = fs::remove_dir(dir);
    assert!(run.status.success(), "{run:?}\n{log}");

    let lines: Vec<_> = log.lines().collect();
    let first = lines.iter().position(|s| *s == "BUFFERED @ 4");
    let second = lines.iter().position(|s| *s == "SECOND @ 5");
    let report = lines
        .iter()
        .rposition(|s| s.starts_with("[PROGRESS] wall=") && s.contains(" sim_time=4 "));
    assert!(
        matches!((first, report, second), (Some(a), Some(b), Some(c)) if a < b && b < c),
        "{log}"
    );
}
