//! §11.5.1, §11.6.1, §11.8.2: extend an unbased literal before resolving the wire.

#[test]
fn conditional_fill_uses_the_other_packed_member_slice_width() {
    let src = r#"
module top;
  typedef struct packed { logic [3:0] code; logic [7:0] tail; } pair_t;
  typedef struct packed { pair_t entry; logic valid; } item_t;
  item_t key;
  bit active=1;
  wire [7:0] bus;
  assign bus=active ? 'z : {key.entry.code,key.entry.tail[3:0]};
  assign bus=active ? 8'hd5 : 'z;
  initial begin
    key={4'h3,8'h8c,1'b1};
    #1 $display("T|%h %b %b",bus,active ? 'z : {key.entry.code,key.entry.tail[3:0]}, active ? '1 : key.entry.tail[2+:5]);
    active=0;
    #1 $display("T|%h %b %b",bus,active ? 'z : {key.entry.code,key.entry.tail[3:0]}, active ? '1 : key.entry.tail[2+:5]);
  end
endmodule
"#;
    let result = xezim::simulate(src, 100).unwrap();
    let lines: Vec<_> = result
        .output
        .iter()
        .map(|line| line.message.trim())
        .collect();
    assert_eq!(lines, ["T|d5 zzzzzzzz 11111", "T|3c 00111100 00011"]);
}
