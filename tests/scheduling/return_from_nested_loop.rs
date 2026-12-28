//! §12.8 and §13.4: a return inside a nested loop exits the subroutine.
//! Count condition checks to catch a dropped return without hanging the test.

#[test]
fn return_exits_all_loops_before_another_test_or_step() {
    let src = r#"
module top;
  int checks;
  function automatic int seek(int which);
    int remaining = 1;
    while (checks++ < 4) begin
      case (which)
        1: for (int i=0; i<2; i++) return 1;
        2: while (remaining > 0) return 2;
        3: do return 3; while (remaining > 0);
        4: repeat (2) return 4;
        5: forever return 5;
      endcase
    end
    return 0;
  endfunction
  function automatic void find();
    int todo[$] = '{42, 9};
    while (checks++ < 4 && todo.size()) begin
      int entry = todo.pop_front();
      for(int i=0; i<2; i++)
        if (entry == 42 && i == 1) return;
    end
  endfunction
  initial begin
    find();
    $display("T|calls %0d",checks);
    for (int i = 1; i <= 5; i++) begin
      int value;
      checks=0;
      value=seek(i);
      $display("T|%0d %0d",value,checks);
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
    assert_eq!(
        lines,
        ["T|calls 1", "T|1 1", "T|2 1", "T|3 1", "T|4 1", "T|5 1"]
    );
}

/// §12.8: a task return skips the outer step. Ordinary breaks remain
/// local to the inner loop and a disable unwinds to its named block.
#[test]
fn task_return_skips_the_outer_step() {
    let src = r#"
module top;
  int steps, visits, tail;
  task automatic leave();
    for (steps = 0; steps < 3; steps++)
      repeat (2) return;
  endtask
  task automatic control();
    begin : stop
      repeat (3) begin
        repeat (2) break;
        visits++;
        if (visits == 2) repeat (2) disable stop;
      end
      visits = -1;
    end
    tail++;
  endtask
  initial begin
    leave();
    control();
    $display("steps=%0d visits=%0d tail=%0d", steps, visits, tail);
  end
endmodule
"#;
    let result = xezim::simulate(src, 100).unwrap();
    assert_eq!(result.output.len(), 1);
    assert_eq!(result.output[0].message.trim(), "steps=0 visits=2 tail=1");
}
