//! §7.4, §20.6.2: a fixed-size subarray retains the size of the remaining dimensions.

#[test]
fn indexed_unpacked_array_preserves_the_remaining_dimensions() {
    let src = r#"
module top;
  typedef logic [3:0] row_t [3:2];
  typedef logic [3:0] matrix_t [5][3:2];
  matrix_t saved;
  logic [3:0] cells [0:4][3:2];
  initial begin
    int j=2;
    $display("T|all %0d %0d %0d %0d",$bits(saved),$bits(saved[0]),$bits(saved[j]),$bits(saved[0][3]));
    $display("T|all %0d %0d %0d %0d",$bits(cells),$bits(cells[0]),$bits(cells[j]),$bits(cells[0][3]));
    $display("T|dims %0d %0d %0d", $size(saved[0]), $left(saved[0]), $right(saved[0]));
  end
endmodule
"#;
    let result = xezim::simulate(src, 100).unwrap();
    let lines: Vec<_> = result
        .output
        .iter()
        .map(|line| line.message.trim())
        .collect();
    assert_eq!(lines, ["T|all 40 8 8 4", "T|all 40 8 8 4", "T|dims 2 3 2"]);
}
