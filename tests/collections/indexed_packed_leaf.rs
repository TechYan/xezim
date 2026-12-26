//! §7.2, §7.8, §7.10, §11.5.1: a nested packed member is sliced from its containing value.

#[test]
fn packed_fields_below_collection_elements_use_the_declared_layout() {
    let src = r#"
module top;
  typedef struct packed { bit [8:0] kind; bit [34:0] addr; bit [22:0] index; bit [3:0] last; } header_t;
  typedef struct packed { bit [39:0] data; bit [7:0] flags; } datum_t;
  typedef struct { header_t header; datum_t items[$]; bit valid; } body_t;
  typedef struct { int count; body_t body; } row_t;
  class Directory;
    row_t records[longint unsigned];
    row_t entries[$];
    int calls;
    function longint unsigned next_key();
      calls++;
      return 9;
    endfunction
    function void put(longint unsigned k, body_t b);
      row_t r;
      r.body=b;
      r.count=4;
      records[k]=r;
      entries.push_back(r);
      $display("T|copy %h %h %h %h %h",r.body.header, r.body.header.index,r.body.items[0].flags,r.body.items[0].data,r.body.valid);
    endfunction
    function void check(longint unsigned k);
      header_t h=records[k].body.header;
      datum_t d=records[k].body.items[0];
      $display("T|temp %h %h %h %h",h,h.index,d.flags,d.data);
      $display("T|aa %h %h %h %h %h",records[k].body.header,records[k].body.header.index,records[k].body.items[0].flags,records[k].body.items[0].data,records[k].body.valid);
      $display("T|q %h %h %h %h %h",entries[0].body.header,entries[0].body.header.index,entries[0].body.items[0].flags,entries[0].body.items[0].data,entries[0].body.valid);
      $display("T|once %h",records[next_key()].body.header.index);
      $display("T|calls %0d",calls);
    endfunction
  endclass
  Directory dir=new;
  initial begin
    body_t b;
    datum_t d;
    b.header={9'h1fe,35'h53abcdef1,23'h410ace,4'h3};
    b.valid=1;
    d.data=40'hf2a0b0c0d0;
    d.flags=8'hf9;
    b.items.push_back(d);
    dir.put(9,b);
    dir.check(9);
    $display("T|outside %h %h %h %h %h",dir.records[9].body.header,dir.records[9].body.header.index,dir.records[9].body.items[0].flags,dir.records[9].body.items[0].data,dir.records[9].body.valid);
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
            "T|copy 7fa9d5e6f78c10ace3 410ace f9 f2a0b0c0d0 1",
            "T|temp 7fa9d5e6f78c10ace3 410ace f9 f2a0b0c0d0",
            "T|aa 7fa9d5e6f78c10ace3 410ace f9 f2a0b0c0d0 1",
            "T|q 7fa9d5e6f78c10ace3 410ace f9 f2a0b0c0d0 1",
            "T|once 410ace",
            "T|calls 1",
            "T|outside 7fa9d5e6f78c10ace3 410ace f9 f2a0b0c0d0 1"
        ]
    );
}
