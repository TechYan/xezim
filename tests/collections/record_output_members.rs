//! §7.2, §7.10, §13.5.2: nested collections are copied through successive output arguments.

#[test]
fn copy_nested_collections_through_function_outputs_before_deletion() {
    let src = r#"
module top;
  typedef struct { string label; int q[$]; } slot_t;
  typedef slot_t slots_t[$];
  typedef struct { string name; int id; slots_t pending; } group_t;
  typedef struct { longint unsigned k; } rowkey_t;
  class store;
    typedef struct { int index; group_t data; } line_t;
    line_t rows[longint unsigned];
    function void add(longint unsigned key);
      line_t line;
      slot_t s;
      line.data.id=key;
      rows[key]=line;
      s.label="blue";
      s.q.push_back(42);
      rows[key].data.pending.push_back(s);
      $display("T|row %0d %s %0d",rows[key].data.id,rows[key].data.pending[0].label,rows[key].data.pending[0].q[0]);
    endfunction
    function bit lookup(rowkey_t key, output group_t item);
      group_t blank;
      item=blank;
      if (!rows.exists(key.k)) return 0;
      item=rows[key.k].data;
      $display("T|lookup %0d %0d %s %0d",item.id,item.pending.size(),item.pending[0].label,item.pending[0].q[0]);
      return 1;
    endfunction
    function bit consume(rowkey_t key, output group_t item);
      if (!lookup(key,item)) return 0;
      rows.delete(key.k);
      return 1;
    endfunction
  endclass
  initial begin
    store t=new;
    rowkey_t key;
    group_t item;
    key.k=57;
    t.add(key.k);
    if(t.consume(key,item))
      $display("T|out %0d %0d %s %0d",item.id,item.pending.size(),item.pending[0].label,item.pending[0].q[0]);
    if(!t.consume(key,item))
      $display("T|empty %0d",item.pending.size());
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
            "T|row 57 blue 42",
            "T|lookup 57 1 blue 42",
            "T|out 57 1 blue 42",
            "T|empty 0"
        ]
    );
}
