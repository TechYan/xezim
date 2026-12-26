//! §7.6, §7.8.6, §13.4.1, §13.5.2. Missing 4-state elements read as X and the key is evaluated once.

#[test]
fn read_and_update_a_sparse_descending_row_once() {
    let src = r#"
module top;
  typedef logic [7:0] triple_t[3];
  logic [7:0] tab[int][7:5];
  int ticks;
  function automatic int key();
    ticks++;
    return 6;
  endfunction
  function automatic void examine(input triple_t vals);
    $display("T|arg %h %h %h",vals[0],vals[1],vals[2]);
  endfunction
  function automatic void change(inout triple_t vals);
    vals[2] = vals[0]+1;
  endfunction
  function automatic triple_t build(input logic [7:0] first);
    ticks++;
    return '{first,8'h21,8'h34};
  endfunction
  initial begin
    tab[6][7]=8'hab;
    examine(tab[key()]);
    examine(tab[1]);
    $display("T|count %0d %0d",tab.num(),ticks);
    change(tab[6]);
    $display("T|change %h %h %h",tab[6][7],tab[6][6],tab[6][5]);
    tab[7]=build(8'h22);
    $display("T|build %h %h %h %0d %0d",tab[7][7],tab[7][6],tab[7][5],tab.num(),ticks);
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
            "T|arg ab xx xx",
            "T|arg xx xx xx",
            "T|count 1 1",
            "T|change ab xx ac",
            "T|build 22 21 34 2 2"
        ]
    );
}
