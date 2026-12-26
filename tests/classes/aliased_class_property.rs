//! §6.18, §8.25: a typedef names a specialization in both formals and properties.

#[test]
fn specialized_fields_keep_both_property_widths() {
    let src = r#"
package layouts;
  class format_t #(int N=8);
    typedef struct packed { logic [3:0] kind; logic [6:0] id; logic [N-1:0] payload; } word_t;
  endclass
  typedef format_t #(61) wide_t;
  typedef format_t #(5) small_t;
  class holder;
    wide_t::word_t data;
    small_t::word_t other;
  endclass
endpackage
module top;
  import layouts::*;
  function automatic void save(input wide_t::word_t value);
    holder h=new;
    $display("T|initial %0d %0d", $bits(h.data), $bits(h.other));
    h.data=value;
    h.other={4'hb,7'h12,5'h1a};
    $display("T|width %0d %0d %0d", $bits(value), $bits(h.data), $bits(h.other));
    $display("T|data %h %h %h %h", value, h.data, h.data.kind, h.data.id);
    $display("T|other %h %h %h", h.other, h.other.kind, h.other.id);
  endfunction
  initial save({4'ha,7'h23,61'h1});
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
            "T|initial 72 16",
            "T|width 72 72 16",
            "T|data a46000000000000001 a46000000000000001 a 23",
            "T|other b25a b 12"
        ]
    );
}
