//! §7.2.1, §13.5.1: reading or writing a field updates its packed struct even when nested inside an unpacked formal.

#[test]
fn packed_fields_alias_the_leaf_of_an_unpacked_formal() {
    let src = r#"
package p;
  typedef struct packed { logic [3:0] a, b; logic [3:0][2:0] rows; logic done; } fields_t;
  typedef struct { fields_t data; int count; } item_t;
  typedef struct { item_t first; } pair_t;
  class Reader;
    virtual task read(output item_t arg);
      #1;
      arg.count = 9;
      arg.data = '0;
      arg.data.a = 'ha;
      arg.data.b = 7;
      arg.data.rows[2] = 3;
      arg.data.done = 1;
      $display("T|%0d %h %h %h %b", $bits(arg.data.a), arg.data.a,
               arg.data.b, arg.data.rows[2], arg.data.done);
    endtask
  endclass
  task automatic copy(input item_t src, output pair_t dst);
    dst.first.data = '0;
    dst.first.data.a = src.data.b;
    dst.first.data.b = src.data.a;
    dst.first.data.done = src.data.done;
  endtask
endpackage
module top;
  import p::*;
  item_t item;
  pair_t result;
  Reader reader = new;
  initial begin
    reader.read(item);
    $display("T|%0d %h %h %h %b", item.count, item.data.a, item.data.b,
             item.data.rows[2], item.data.done);
    copy(item, result);
    $display("T|%h %h %b", result.first.data.a, result.first.data.b,
             result.first.data.done);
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
    assert_eq!(lines, ["T|4 a 7 3 1", "T|9 a 7 3 1", "T|7 a 1"]);
}
