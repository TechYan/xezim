//! §7.10, §12.7.3: foreach sees the current size of a copied queue member.

#[test]
fn foreach_skips_empty_members_after_an_element_copy() {
    let src = r#"
module top;
  typedef struct { string key; int val; } row_t;
  typedef row_t rows_t[$];
  typedef struct { rows_t left; rows_t right; } frame_t;
  class Store;
    frame_t list[$];
    function void put(frame_t item);
      list.push_back(item);
    endfunction
  endclass
  Store s;
  function automatic void visit(int index);
    frame_t v;
    v=s.list[index];
    $display("T|sizes %0d %0d",v.left.size(),v.right.size());
    foreach(v.left[i]) $display("T|left %0d %s %0d",i,v.left[i].key,v.left[i].val);
    foreach(v.right[i]) $display("T|right %0d %s %0d",i,v.right[i].key,v.right[i].val);
  endfunction
  initial begin
    row_t item;
    frame_t f;
    s=new;
    item.key="abc";
    item.val=5;
    f.left.push_back(item);
    s.put(f);
    visit(0);
    f.left.delete();
    f.right.push_back(item);
    s.put(f);
    visit(1);
    f.right.delete();
    s.put(f);
    visit(2);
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
            "T|sizes 1 0",
            "T|left 0 abc 5",
            "T|sizes 0 1",
            "T|right 0 abc 5",
            "T|sizes 0 0"
        ]
    );
}
