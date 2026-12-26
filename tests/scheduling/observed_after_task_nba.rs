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

/// §4.4.2, §16.5.1. Both edges use the original sample. More deltas leave each action count unchanged.
#[test]
fn late_edges_keep_the_same_sample_and_do_not_replay_earlier_clocks() {
    let src = r#"
module top;
  bit a, b;
  int count_a, count_b;
  logic [7:0] q = 3;
  task sync_tick;
    bit ready;
    ready <= !ready;
    @(ready);
  endtask
  class oscillator;
    task run();
      repeat(4) begin
        #5;
        a = 1;
        sync_tick(); b = 1;
        sync_tick(); sync_tick();
        #5;
        a = 0;
        sync_tick(); b = 0;
      end
    endtask
  endclass
  always @(posedge a) q <= q + 1;
  assert property (@(posedge a) 1'b1)
    begin count_a++; $display("T|a %0d %0d",$time,$sampled(q)); end
  assert property (@(posedge b) 1'b1)
    begin count_b++; $display("T|b %0d %0d",$time,$sampled(q)); end
  initial begin
    oscillator src=new;
    src.run();
    #2; $display("T|end %0d %0d",count_a,count_b); $finish;
  end
  bit tick;
  always #4 tick=!tick;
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
            "T|a 5 3",
            "T|b 5 3",
            "T|a 15 4",
            "T|b 15 4",
            "T|a 25 5",
            "T|b 25 5",
            "T|a 35 6",
            "T|b 35 6",
            "T|end 4 4",
        ]
    );
}
