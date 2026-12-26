//! §7.2.2, §7.10, §13.5.1: an unpacked struct copies each member, including a queue of other unpacked structs.

#[test]
fn queue_of_structs_survives_argument_and_element_copy() {
    let src = r#"
package api;
  typedef struct { string name; int code; } item_t;
  typedef item_t items_t[$];
  typedef struct { int id; items_t list; } frame_t;

  class Sink;
    frame_t store[$];
    function void write(input frame_t v);
      $display("T|write %0d %0d", v.id, v.list.size());
      store.push_back(v);
      $display("T|pushed %0d %0d", store[0].id, store[0].list.size());
    endfunction
  endclass
  class Sender;
    Sink s=new;
    function item_t make_item(int arg);
      item_t tmp;
      tmp.name="test";
      tmp.code=arg;
      return tmp;
    endfunction
    function void submit(input frame_t n);
      $display("T|submit %0d %0d", n.id, n.list.size());
      foreach(n.list[k]) $display("T|row %0d %s %0d",k, n.list[k].name, n.list[k].code);
      s.write(n);
    endfunction
    function void run();
      frame_t f;
      f.id=42;
      f.list.push_back(make_item(7));
      $display("T|run %0d %0d",f.id,f.list.size());
      submit(f);
      f.list.delete();
    endfunction
  endclass
endpackage
module top;
  import api::*;
  Sender a=new;
  initial begin
    frame_t result;
    a.run();
    result=a.s.store[0];
    $display("T|seen %0d %0d %s %0d",result.id,result.list.size(),result.list[0].name,result.list[0].code);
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
            "T|run 42 1",
            "T|submit 42 1",
            "T|row 0 test 7",
            "T|write 42 1",
            "T|pushed 42 1",
            "T|seen 42 1 test 7"
        ]
    );
}
