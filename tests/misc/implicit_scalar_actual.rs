//! §13.5.1, §13.5.2: implicitly typed scalar inputs are one-bit logic.

#[test]
fn implicit_inputs_truncate_wider_actuals() {
    let src = r#"
module top;
  class Packer;
    static function automatic [15:0] pack(input [3:0] n, m, input p, q);
      return {n,m,p,q};
    endfunction
  endclass
  function automatic [15:0] merge(input [3:0] n, m, input p, q);
    merge = {n,m,p,q};
  endfunction
  function automatic [15:0] tapped(input [3:0] n, m, input p, q);
    $display("T|function %b %b %b %b",n,m,p,q);
    tapped = {n,m,p,q};
  endfunction
  task automatic echo(input [3:0] n, m, input p, q);
    $display("T|task %b %b %b %b",n,m,p,q);
  endtask
  bit [4:0] x = 5'h19;
  bit [4:0] y = 5'h0e;
  wire [15:0] fast = merge(x,y,x,y);
  initial begin
    #1 echo(x,y,x,y);
    $display("T|%h %h %h",fast,merge(x,y,x,y),tapped(x,y,x,y));
    $display("T|class %h",Packer::pack(x,y,x,y));
    $finish;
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
            "T|task 1001 1110 1 0",
            "T|function 1001 1110 1 0",
            "T|027a 027a 027a",
            "T|class 027a"
        ]
    );
}
