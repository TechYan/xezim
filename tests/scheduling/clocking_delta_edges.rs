//! §4.4, §14.4, §14.13: a clock can change twice before Observed.

#[test]
fn clocking_wait_reads_settled_inputs_when_clock_returns_to_its_original_level() {
    let src = r#"
module top;
  bit req, ack, pulse;
  int count;
  always @(posedge req) ack <= 1;
  always @(posedge req or posedge ack) pulse <= ~pulse;
  always @(pulse) count++;
  clocking cb @(edge pulse);
    input #0 count, req, ack;
    input #1step pulse;
  endclocking
  initial begin
    #2 req=1;
    #2 req=0;
    #2 req=1;
    #2 $finish;
  end
  initial repeat (3) begin
    @(cb);
    $display("T|%0t %0d %b%b %b", $time, cb.count, cb.req, cb.ack, cb.pulse);
  end
endmodule
"#;
    let sim = xezim::simulate(src, 100).unwrap();
    let observed: Vec<_> = sim.output.iter().map(|line| line.message.trim()).collect();
    assert_eq!(observed, ["T|2 2 11 0", "T|6 3 11 0"]);
}

enum Mode {
    Default,
    Early,
    EarlyEnv,
}

// A separate process for each setting keeps simulator options local to this test.
fn samples(src: &str, mode: Mode) -> Vec<String> {
    use std::io::Write;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static ID: AtomicUsize = AtomicUsize::new(0);
    let file = std::env::temp_dir().join(format!(
        "clock_skew_{}_{}.sv",
        std::process::id(),
        ID.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::File::create_new(&file)
        .unwrap()
        .write_all(src.as_bytes())
        .unwrap();
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_xezim"));
    cmd.args(["--simulate", "--no-cache", "-s", "top"])
        .env_remove("XEZIM_EARLY_CLOCKVARS");
    match mode {
        Mode::Default => {}
        Mode::Early => {
            cmd.arg("--early-clockvars");
        }
        Mode::EarlyEnv => {
            cmd.env("XEZIM_EARLY_CLOCKVARS", "1");
        }
    }
    let out = cmd.arg(&file).output().unwrap();
    std::fs::remove_file(file).unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .filter(|line| line.starts_with("T|"))
        .map(|line| line.trim_end().to_owned())
        .collect()
}

/// §14.4, §14.13: a raw clock edge and the named event need not schedule
/// their readers together. The default keeps the prior sample. The option
/// exposes the available samples on the first rise and fall.
#[test]
fn raw_edges_read_both_blocks_at_their_own_skew() {
    let src = r#"
interface loom(input logic tick, input logic [3:0] pattern);
  clocking up @(posedge tick);
    default input #1step;
    input tick, pattern;
  endclocking
  clocking down @(negedge tick);
    input tick, pattern;
  endclocking
endinterface
module readback(loom link);
  always @(link.tick) if ($time != 0) begin
    $display("T|raw %0t %b %b %h",$time,link.tick,
       link.tick ? link.up.tick : link.down.tick,
       link.tick ? link.up.pattern : link.down.pattern);
  end
endmodule
module top;
  bit clk;
  logic [3:0] data;
  loom channel(clk,data);
  readback rb(channel);
  initial begin
    #1 data=4'ha;
    #3 clk<=1;
    #1 data=4'h8;
    #3 clk<=0;
    #1 data=4'h3;
    #3 clk<=1;
    #1 data=4'h2;
    #3 clk<=0;
    #1 $finish;
  end
endmodule
"#;
    assert_eq!(
        samples(src, Mode::Default),
        [
            "T|raw 4 1 0 x",
            "T|raw 8 0 0 x",
            "T|raw 12 1 0 a",
            "T|raw 16 0 1 8"
        ]
    );
    let expected = [
        "T|raw 4 1 0 a",
        "T|raw 8 0 1 8",
        "T|raw 12 1 0 3",
        "T|raw 16 0 1 2",
    ];
    assert_eq!(samples(src, Mode::Early), expected);
    assert_eq!(samples(src, Mode::EarlyEnv), expected);
}

/// §14.4, §14.5, §14.13: a slice and an expression use the pre-edge
/// sample. The explicit #0 alias updates after the NBA, at which point
/// the named clocking event can wake its waiter.
#[test]
fn zero_skew_and_bound_inputs_update_in_different_regions() {
    let src = r#"
module top;
  bit clk;
  logic [7:0] data;
  clocking press @(posedge clk);
    input #1step clk;
    input #1step ahead = data[7:4];
    input #1step total = data + 8'd1;
    input #0 latest = data;
  endclocking
  always @(posedge clk) begin
    $display("T|raw %0d %b %h %h %h",$time,press.clk,press.ahead,press.total,press.latest);
    data<=data+8'd2;
  end
  initial repeat (2) begin
    @(press);
    $display("T|block %0d %b %h %h %h",$time,press.clk,press.ahead,press.total,press.latest);
  end
  initial begin
    data=8'h2d;
    #2 clk=1;
    #1 clk=0;
    #1 data=8'h9c;
    #2 clk=1;
    #2 $finish;
  end
endmodule
"#;
    assert_eq!(
        samples(src, Mode::Early),
        [
            "T|raw 2 0 2 2e xx",
            "T|block 2 0 2 2e 2f",
            "T|raw 6 0 9 9d 2f",
            "T|block 6 0 9 9d 9e"
        ]
    );
}

/// §14.4, §14.5: an alias and a direct input of the same net can
/// have different skews. The first #0 read still has its default value
/// when only the direct input has been sampled.
#[test]
fn input_alias_waits_for_its_own_sample() {
    let src = r#"
module top;
  bit clk;
  logic [7:0] data;
  clocking view @(posedge clk);
    input data;
    input #0 current = data;
  endclocking
  always @(posedge clk) begin
    $display("T|raw %h %h",view.data,view.current);
    data<=data+1;
  end
  initial repeat(2) begin
    @(view);
    $display("T|named %h %h",view.data,view.current);
  end
  initial begin
    data=8'h34;
    #3 clk=1;
    #1 clk=0;
    #1 data=8'h41;
    #2 clk=1;
    #2 $finish;
  end
endmodule
"#;
    assert_eq!(
        samples(src, Mode::Early),
        [
            "T|raw 34 xx",
            "T|named 34 35",
            "T|raw 41 35",
            "T|named 41 42"
        ]
    );
}

/// §14.3, §14.4: a zero default still permits the block to have
/// unpacked #1step inputs and explicit nonzero skews.
#[test]
fn individual_skews_override_zero_for_arrays_and_history() {
    let src = r#"
module top;
  timeunit 1ns;
  timeprecision 1ns;
  bit strobe;
  logic [3:0] row [0:1];
  logic [3:0] version;
  clocking swatch @(posedge strobe);
    default input #0;
    input #1step row;
    input #3 prior = version;
    input version;
  endclocking
  always @(posedge strobe)
    $display("T|raw %0d %h%h %h %h",$time,swatch.row[0],swatch.row[1],swatch.prior,swatch.version);
  initial repeat(2) begin
    @(swatch);
    $display("T|named %0d %h%h %h %h",$time,swatch.row[0],swatch.row[1],swatch.prior,swatch.version);
  end
  initial begin
    #1 row[0]=4'h7; row[1]=4'h2; version=4'h1;
    #4 version=4'h2;
    #1 strobe<=1;
    #1 strobe<=0;row[1]=3;
    #2 version=4'h4;
    #3 version=4'h6;
    #1 strobe<=1;
    #1 $finish;
  end
endmodule
"#;
    assert_eq!(
        samples(src, Mode::Early),
        [
            "T|raw 6 72 1 x",
            "T|named 6 72 1 2",
            "T|raw 13 73 4 2",
            "T|named 13 73 4 6"
        ]
    );
}
