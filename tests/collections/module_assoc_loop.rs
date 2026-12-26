//! §7.8, §7.9: a module associative array keeps its keys inside a compiled function.

#[test]
fn loop_in_function_updates_module_associative_array() {
    let src = r#"
module top;
  typedef bit [39:0] index_t;
  logic [7:0] cells[index_t];

  function automatic void fill(index_t start);
    for (int j=0; j<2; j++) begin
      index_t k=start+j;
      cells[k]=8'(j*17+int'(start[7:0])+4);
      $display("T|write %h %0d %h", k, cells.num(), cells[k]);
    end
  endfunction

  initial begin
    fill(40'h8100000021);
    fill(40'h1100000021);
    $display("T|read %0d %h %h", cells.num(), cells[40'h8100000022], cells[40'h1100000021]);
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
        [
            "T|write 8100000021 1 25",
            "T|write 8100000022 2 36",
            "T|write 1100000021 3 25",
            "T|write 1100000022 4 36",
            "T|read 4 36 25"
        ]
    );
}
