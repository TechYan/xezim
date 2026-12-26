//! §7.2, §8.25: the width of a packed member follows the typedef specialization.

#[test]
fn first_write_uses_specialized_layout_for_each_element() {
    let src = r#"
virtual class types #(int W=8);
  typedef struct packed { bit [15:0] mode; logic [W-1:0] sample_data; } packet_t;
endclass
module top;
  typedef types#(72) formats;
  typedef struct packed { logic [9:0] ticks; formats::packet_t payload; } word_t;
  typedef struct { string name; word_t word; } report_t;
  class sampler;
    typedef struct { int num; formats::packet_t payload; bit [127:0] lut[2]; int state; } data_t;
    data_t slots[];
    function new;
      slots=new[4];
    endfunction
    function void push(int idx, const ref report_t arg);
      slots[idx].num=idx;
      slots[idx].payload=arg.word.payload;
      $display("T|push %0d %h %h",idx,arg.word.payload,slots[idx].payload);
      slots[idx].state=1;
    endfunction
  endclass
  initial begin
    sampler s=new;
    report_t msg;
    msg.word.payload=88'hda5beeff00112233445566;
    s.push(1,msg);
    msg.word.payload=88'h123456789abcdef0abcdef;
    s.push(1,msg);
    s.push(2,msg);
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
            "T|push 1 da5beeff00112233445566 da5beeff00112233445566",
            "T|push 1 123456789abcdef0abcdef 123456789abcdef0abcdef",
            "T|push 2 123456789abcdef0abcdef 123456789abcdef0abcdef"
        ]
    );
}
