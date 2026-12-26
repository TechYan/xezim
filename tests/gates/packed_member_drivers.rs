//! §6.6.1, §7.2.1, §11.5.1: member labels map onto the driven bits of a wire.

#[test]
fn packed_member_selects_participate_in_wire_resolution() {
    let src = r#"
module top;
  typedef struct packed { logic [6:2] upper; logic [1:4] lower; } fields_t;
  wire fields_t word;
  logic en=0;
  assign word=9'b10111_1101;
  assign word.upper[2] = en ? 1'b0 : 1'bz;
  assign word.lower[1:2] = en ? 2'b00 : 2'bzz;
  initial begin
    #1 $display("T|idle %b",word);
    en=1; #1 $display("T|both %b",word);
    en=0; #1 $display("T|free %b",word);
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
        ["T|idle 101111101", "T|both 1011xxx01", "T|free 101111101"]
    );
}
