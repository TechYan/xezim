//! §7.2.2, §7.10, §8.12: copying a structure preserves independent queue elements.

#[test]
fn copy_queue_fields_through_indexed_handles() {
    let src = r#"
module top;
  typedef struct { string name; int count; int codes[$]; } cell_t;
  typedef cell_t items_t[$];
  typedef struct { string label; int id; items_t kept,items; } block_t;
  class bucket;
    block_t last;
    virtual function void put(block_t x);
      last=x;
    endfunction
    function void fill(int seed);
      block_t b;
      cell_t c;
      c.name="alpha";
      c.count=seed;
      c.codes.push_back(9);
      b.id=seed+1;
      b.items.push_back(c);
      put(b);
      $display("T|fill %0d %0d %s %0d",last.id,last.items.size(),last.items[0].name,last.items[0].count);
    endfunction
  endclass
  class shop;
    bucket rack[2];
    function new;
      rack[0]=new;
      rack[1]=new;
    endfunction
  endclass
  shop s;
  task automatic peek();
    block_t b;
    b=s.rack[0].last;
  endtask
  function automatic cell_t read_it();
    block_t b=s.rack[0].last;
    block_t d;
    d=s.rack[0].last;
    b.items[0].codes.push_back(10);
    $display("T|direct %0d %0d %s %0d",s.rack[0].last.id,s.rack[0].last.items.size(),
             s.rack[0].last.items[0].name,s.rack[0].last.items[0].count);
    $display("T|declare %0d %0d %s %0d",b.id,b.items.size(),b.items[0].name,b.items[0].count);
    $display("T|assign %0d %0d %s %0d",d.id,d.items.size(),d.items[0].name,d.items[0].count);
    $display("T|nested %0d %0d %0d",b.items[0].codes.size(),d.items[0].codes.size(),d.items[0].codes[0]);
    return b.items[0];
  endfunction
  initial begin
    cell_t result;
    s=new;
    s.rack[0].fill(42);
    peek();
    result=read_it();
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
            "T|fill 43 1 alpha 42",
            "T|direct 43 1 alpha 42",
            "T|declare 43 1 alpha 42",
            "T|assign 43 1 alpha 42",
            "T|nested 2 1 9"
        ]
    );
}
