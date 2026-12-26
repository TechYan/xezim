//! §8.8, §8.25, §23.6: a dotted constructor target supplies its declared specialization.

#[test]
fn construct_module_handle_from_a_nested_method() {
    let src = r#"
package types;
  class mailbox_item #(int W=5);
    bit [W-1:0] tag;
    function new(int v); tag=v; endfunction
    function int get(); return tag; endfunction
  endclass
endpackage
module listener;
  import types::*;
  mailbox_item #(6) slot;
  function automatic int read_tag();
    if (slot==null) return -1;
    return slot.get();
  endfunction
endmodule
module top;
  import types::*;
  listener a();
  listener b();
  class binder;
    function void bind_slots();
      mailbox_item #(6) other=new(27);
      a.slot=new(42);
      b.slot=other;
      $display("T|from binder %0d %0d",a.slot!=null,b.slot!=null);
    endfunction
  endclass
  binder h=new;
  initial begin
    h.bind_slots();
    #1 $display("T|outer %0d %0d",a.slot!=null,b.slot!=null);
    $display("T|tags %0d %0d",a.read_tag(),b.read_tag());
  end
endmodule
"#;
    let result = xezim::simulate(src, 100).unwrap();
    let lines: Vec<_> = result
        .output
        .iter()
        .map(|line| line.message.trim())
        .collect();
    assert_eq!(lines, ["T|from binder 1 1", "T|outer 1 1", "T|tags 42 27"]);
}
