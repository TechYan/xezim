//! §7.2.2, §13.5.2: a structure formal owns its collection members.

#[test]
fn output_record_copies_queue_despite_unrelated_property() {
    let src = r#"
module top;
  typedef struct { int id; int values[$]; } entry_t;
  class unrelated;
    entry_t item;
  endclass
  class archive;
    typedef struct { int flags; entry_t item; } row_t;
    row_t rows[int];
    function void load();
      row_t row;
      row.item.id=4;
      rows[9]=row;
      rows[9].item.values.push_back(23);
    endfunction
    function void fetch(int key, output entry_t item);
      item=rows[key].item;
      $display("T|inside %0d %0d %0d",item.id,item.values.size(),item.values[0]);
    endfunction
  endclass
  initial begin
    archive saved=new;
    entry_t copy;
    saved.load();
    saved.fetch(9,copy);
    $display("T|out %0d %0d %0d",copy.id,copy.values.size(),copy.values[0]);
  end
endmodule
"#;
    let result = xezim::simulate(src, 100).unwrap();
    let lines: Vec<_> = result
        .output
        .iter()
        .map(|line| line.message.trim())
        .collect();
    assert_eq!(lines, ["T|inside 4 1 23", "T|out 4 1 23"]);
}
