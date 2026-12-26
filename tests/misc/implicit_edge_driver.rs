//! §6.10, §10.3: an implicit net can have a continuous driver.
//! Keep the missing-driver warning for an undriven edge in the same design.

#[test]
fn warn_only_about_undriven_implicit_edge_inputs() {
    let src = r#"
module sink(input wire sig); endmodule
module unit(input wire clk, rst, output reg [3:0] value);
  assign rst_int = rst;
  always @(posedge clk or negedge rst_int)
    if (!rst_int) value <= 0;
    else value <= value + 1;
endmodule
module top;
  bit clk, rst, flag;
  wire [3:0] q;
  unit u(clk,rst,q);
  sink unused(unknown_clk);
  always @(posedge unknown_clk) flag <= 1;
  always #1 clk=!clk;
  initial begin
    #2 $display("T|%b %h",u.rst_int,q);
    rst=1;
    #4 $display("T|%b %h",u.rst_int,q);
    rst=0;
    #2 $display("T|%b %h",u.rst_int,q);
    $finish;
  end
endmodule"#;
    let path = std::env::temp_dir().join(format!("xezim_implicit_edge_{}.sv", std::process::id()));
    std::fs::write(&path, src).unwrap();
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_xezim"))
        .args(["--simulate", "--no-cache", "-s", "top"])
        .arg(&path)
        .output()
        .unwrap();
    std::fs::remove_file(path).unwrap();
    let mut log = String::from_utf8_lossy(&result.stdout).into_owned();
    log.push_str(&String::from_utf8_lossy(&result.stderr));
    assert!(result.status.success(), "{log}");
    let rows: Vec<_> = log.lines().filter(|s| s.starts_with("T|")).collect();
    assert_eq!(rows, ["T|0 0", "T|1 2", "T|0 0"]);
    let warning = log
        .lines()
        .find(|s| s.contains("edge-block clock/reset"))
        .unwrap();
    assert!(warning.contains("'unknown_clk'"), "{warning}");
    assert!(!warning.contains("rst_int"), "{warning}");
}
