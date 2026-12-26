//! §4.4.2, §16.5.1. A process waiting on a task-local nonblocking assignment can drive a clock in a later delta. A second unrelated clock must not delay the assertion.

#[test]
fn sample_the_original_slot_on_a_clock_driven_by_a_local_nba_waiter() {
    let src = r#"
interface driver;
  bit level;
  function void step();
    level=!level;
  endfunction
endinterface
interface watch(input wire c);
  logic [7:0] n=0;
  always @(posedge c) n<=n+1;
  assert property (@(posedge c) 1'b1)
    $display("T|sample %0d %0d",$time,$sampled(n));
endinterface
module top;
  driver d();
  bit enable=1;
  wire clk=enable ? d.level : 0;
  watch w(clk);
  bit mark;
  task sync_tick; bit flip; flip<=!flip; @(flip); endtask
  class oscillator;
    virtual driver src;
    task run();
      repeat(8) begin
        #5;
        sync_tick(); src.step();
      end
    endtask
  endclass
  initial begin
    oscillator o=new;
    o.src=d;
    o.run();
  end
  bit tick;
  always #4 tick=!tick;
  initial #43 $finish;
endmodule
"#;
    let result = xezim::simulate(src, 100).unwrap();
    let lines: Vec<_> = result
        .output
        .iter()
        .map(|line| line.message.trim())
        .collect();
    assert_eq!(
        lines,
        [
            "T|sample 5 0",
            "T|sample 15 1",
            "T|sample 25 2",
            "T|sample 35 3"
        ]
    );
}
