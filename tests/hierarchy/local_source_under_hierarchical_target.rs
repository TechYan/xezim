//! §6.21, §10.4, §23.6, §23.9. Naming an instance in an assignment
//! target does not qualify the source's block-local variables.

fn check(body: &str, expected: &[&str]) {
    let src = format!(
        r#"
interface meter;
  int value = 17;
  int shelf = 11;
endinterface
{body}
"#
    );
    let sim = xezim::simulate(&src, 100).expect("simulation");
    let lines: Vec<_> = sim.output.iter().map(|line| line.message.trim()).collect();
    assert_eq!(lines, expected);
}

#[test]
fn initial_block_local_is_the_source_of_a_hierarchical_write() {
    check(
        r#"
module top;
  meter d();
  initial begin
    int value;
    value = 9;
    d.value = value + 2;
    #1;
    $display("T|set %0d %0d", value, d.value);
  end
  initial begin
    #2;
    $display("T|late %0d", d.value);
    $finish;
  end
endmodule
"#,
        &["T|set 9 11", "T|late 11"],
    );
}

#[test]
fn a_nested_process_reads_its_local_even_after_a_qualified_operand() {
    check(
        r#"
module wrapper;
  meter d();
  initial begin
    static int value = 4;
    value = 9;
    #1;
    d.value = d.shelf + value;
    $display("T|sum %0d %0d", value, d.value);
    $finish;
  end
endmodule
module top;
  wrapper unit0();
endmodule
"#,
        &["T|sum 9 20"],
    );
}

#[test]
fn nba_captures_the_local_without_masking_another_instances_own_signal() {
    check(
        r#"
module child;
  int value = 27;
  meter reading();
  initial begin
    #1;
    reading.value = value + 4;
  end
endmodule
module top;
  meter d();
  child other();
  initial begin
    int value;
    value = 9;
    d.value <= value;
    value = 1;
    #2;
    $display("T|stored %0d %0d %0d", value, d.value, other.reading.value);
    $finish;
  end
endmodule
"#,
        &["T|stored 1 9 31"],
    );
}
