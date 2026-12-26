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

/// §6.6.1, §11.5.1, §11.8.2. The high impedance arm releases all selected bits before resolution.
#[test]
fn conditional_fill_after_one_or_more_packed_indices() {
    let src = r#"
module top;
  typedef struct packed {
    logic [1:0][7:0] lane;
    logic [2:0][1:0][3:0] pane;
    logic [0:1][0:7] image;
  } tiles;
  tiles src;
  bit handoff, en;
  int sel=1;
  logic [3:0] word;
  wire [3:0] a,b,c,d,e;
  assign a = handoff ? 'z : (en ? src.lane[sel][3:0] : 4'd0);
  assign b = handoff ? 'z : src.lane[sel][7-:4];
  assign c = handoff ? 'z : src.image[0][2+:4];
  assign d = handoff ? 'z : src.pane[2][sel][3:0];
  assign e = handoff ? 'z : src.pane[2][sel +: 1];
  assign a = word;
  assign b = word;
  assign c = word;
  assign d = word;
  assign e = word;
  task automatic show;
    #1 $display("T|%0d %b %b %b %b %b",$time,a,b,c,d,e);
  endtask
  initial begin
    src='0;
    src.lane[1]=8'hc2;
    src.image[0]=8'h3c;
    src.pane[2][1]=4'hb;
    word='z;
    en=1;
    show();
    handoff=1;
    show();
    word=4'hf;
    show();
    handoff=0;
    show();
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
            "T|1 0010 1100 1111 1011 1011",
            "T|2 zzzz zzzz zzzz zzzz zzzz",
            "T|3 1111 1111 1111 1111 1111",
            "T|4 xx1x 11xx 1111 1x11 1x11",
        ]
    );
}
