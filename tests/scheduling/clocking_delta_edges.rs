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
    let result = xezim::simulate(src, 100).unwrap();
    let lines: Vec<_> = result
        .output
        .iter()
        .map(|line| line.message.trim())
        .collect();
    assert_eq!(lines, ["T|2 2 11 0", "T|6 3 11 0"]);
}
