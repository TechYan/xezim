//! §20.6.2: the size of a fixed subarray is a property of its declaration.

#[test]
fn fixed_unpacked_indices_do_not_run_in_size_queries() {
    let src = r#"
module top;
  typedef bit [2:0][7:0] word_t;
  word_t matrix [1:3][-2:1][2:1];
  int calls;
  function automatic int pick();
    calls++;
    return 2;
  endfunction
  initial begin
    int i=3;
    $display("T|size %0d %0d %0d %0d %0d",$bits(matrix),$bits(matrix[3]),$bits(matrix[1][-2]),$bits(matrix[1][-2][1]),$bits(matrix[1][-2][1][0]));
    $display("T|const %0d %0d %0d",$bits(matrix[pick()]),$bits(matrix[i++][-2]),$bits(matrix[i][-2][2][2][5]));
    $display("T|deep %0d %0d %0d",$bits(matrix[pick()][0][1]),$bits(matrix[pick()][0][1][1]),$bits(matrix[pick()][0][1][1][2]));
    $display("T|calls %0d %0d", calls,i);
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
            "T|size 576 192 48 24 8",
            "T|const 192 48 1",
            "T|deep 24 8 1",
            "T|calls 0 3"
        ]
    );
}
