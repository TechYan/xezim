//! §14.4, §14.13: a new edge in the same time slot refreshes #0 inputs once.

#[test]
fn reactive_nba_ticks_again_before_rearming_a_clocking_wait() {
    let src = r#"
module top;
  bit clk, data;
  int edges;
  always @(edge clk) edges++;
  clocking cb @(edge clk);
    input #0 edges;
    input #1step data;
  endclocking
  initial begin
    #2 clk = 1;
    #4 clk = 1;
    #2 $finish;
  end
  initial begin
    repeat (4) begin
      @(cb);
      $display("T|%0t %0d %b", $time, cb.edges, cb.data);
      if (edges == 1) begin
        data <= 1;
        clk <= 0;
      end
    end
  end
endmodule
"#;
    let result = xezim::simulate(src, 100).unwrap();
    let lines: Vec<_> = result
        .output
        .iter()
        .map(|line| line.message.trim())
        .collect();
    assert_eq!(lines, ["T|2 1 0", "T|2 2 0", "T|6 3 1"]);
}
