//! §13.5.2: only a bare name inherits the previous formal type.

#[test]
fn direction_starts_a_new_formal_type() {
    let src = r#"
module top;
  function automatic [10:0] pack_ansi(input [4:0] a, b, input x);
    pack_ansi = {a, b, x};
  endfunction
  function automatic [10:0] pack_old;
    input [4:0] a, b;
    input x;
    pack_old = {a, b, x};
  endfunction
  task automatic pack_task(input [4:0] a, b, input x, output [10:0] y);
    y = {a, b, x};
  endtask
  bit [4:0] n = 5'd17;
  wire [10:0] ansi = pack_ansi(n, 5'd3, 1'b1);
  wire [10:0] old_style = pack_old(n, 5'd3, 1'b1);
  logic [10:0] t;
  initial begin
    #1 pack_task(n, 5'd3, 1'b1, t);
    $display("T|%b %b %b", ansi, old_style, t);
    n = 5'd10;
    #1 $display("T|%b %b", ansi, old_style);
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
            "T|10001000111 10001000111 10001000111",
            "T|01010000111 01010000111"
        ]
    );
}
