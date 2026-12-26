//! §13.4.1: a range on a method return declares an integral result.

#[test]
fn implicit_packed_ranges_set_width_and_sign() {
    let src = r#"
module top;
 class P;
   static function [15:0] widen();
     return 8'h5a;
   endfunction
   static function signed [3:0] narrow();
     return 8'haf;
   endfunction
 endclass
 initial begin
   $display("T|%h %h %b", P::widen(), P::narrow(), P::narrow()<0);
 end
endmodule
"#;
    let result = xezim::simulate(src, 100).unwrap();
    let lines: Vec<_> = result
        .output
        .iter()
        .map(|line| line.message.trim())
        .collect();
    assert_eq!(lines, ["T|005a f 1"]);
}
