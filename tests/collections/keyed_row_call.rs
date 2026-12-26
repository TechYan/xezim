//! §7.6, §7.8.6, §13.4.1, §13.5.1. A sparse keyed row passed by value has its declared shape.

#[test]
fn pass_sparse_rows_and_copy_array_returns_in_declaration_order() {
    let src = r#"
module top;
  class board;
    typedef struct packed { bit [68:0] tick; bit [12:0] level; } cell_t;
    typedef cell_t band_t[3];
    cell_t values[string][3];
    function band_t fetch(input band_t saved);
      return saved;
    endfunction
    function void run();
      band_t a, b;
      values["x"][2] = 82'h20000_1111222233334444;
      a=fetch(values["x"]);
      b=fetch(values["y"]);
      $display("T|before %h %h %0d",a[2],b[2],values.num());
      a[0]=82'h10000_123456789abcdeff;
      values["y"]=fetch(a);
      a=fetch(values["x"]);
      b=fetch(values["y"]);
      $display("T|after %h %h %h %0d",a[0],b[0],b[2],values.num());
    endfunction
  endclass
  initial begin
    board obj=new;
    obj.run();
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
            "T|before 200001111222233334444 000000000000000000000 1",
            "T|after 000000000000000000000 10000123456789abcdeff 200001111222233334444 2"
        ]
    );
}
