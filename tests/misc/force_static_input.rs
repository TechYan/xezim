//! §6.21, §10.6, §13.3.2: a procedural continuous assignment reads
//! the shared storage of a static task even when its caller is parked.

fn check(src: &str, expected: &[&str]) {
    let result = xezim::simulate(src, 100).unwrap();
    let lines: Vec<_> = result
        .output
        .iter()
        .map(|line| line.message.trim())
        .collect();
    assert_eq!(lines, expected);
}

#[test]
fn force_reads_static_input_while_another_process_runs() {
    check(
        r#"
module slave(input bit clk);
  logic [7:0] current = 0;
  logic [7:0] captured = 0;
  always @(posedge clk) begin
    current <= '0;
    captured <= current;
  end
endmodule
module top;
  bit clk;
  always #1 clk = !clk;
  slave dut(clk);
  task static sample(input bit [7:0] value);
    force dut.current = value;
    @(negedge clk);
    $display("T|%h %h %h", value, dut.current, dut.captured);
    release dut.current;
  endtask
  initial begin
    sample(8'h58);
    sample(8'h39);
    $finish;
  end
endmodule
"#,
        &["T|58 58 58", "T|39 39 39"],
    );
}

#[test]
fn force_and_assign_follow_input_after_return_and_reentry() {
    check(
        r#"
module top;
  logic [7:0] held, driven;
  bit [7:0] mask;
  task drive(input bit [7:0] data, input bit enable);
    if (enable) begin
      force held = data ^ mask;
      assign driven = data;
    end
    #1 data = data + 1;
    #1 $display("T|task %h %h", held, driven);
  endtask
  initial begin
    drive(8'h29, 1);
    mask = '1;
    #1 $display("T|after %h %h", held, driven);
    drive(8'h83, 0);
    release held;
    deassign driven;
  end
endmodule
"#,
        &["T|task 2a 2a", "T|after d5 2a", "T|task 7b 84"],
    );
}
