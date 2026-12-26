//! §7.2.2, §7.8, §8.4, §12.7.3, §13.5.2. A structure actual can belong to an object and its associative fields retain their key types.

#[test]
fn copy_associative_outputs_onto_an_object_and_iterate_their_keys() {
    let src = r#"
module top;
  typedef bit [41:0] key_t;
  typedef logic [15:0] pixels_t[key_t];
  typedef struct { pixels_t warm, cold; } colors_t;
  virtual class fill;
    pure virtual function bit paint(key_t k, output colors_t palette);
  endclass
  class brush extends fill;
    virtual function bit paint(key_t k, output colors_t palette);
      palette.warm[k]=16'h4a22;
      palette.cold[k+1]=16'h907d;
      $display("T|in %0d %h %0d %h",palette.warm.num(),palette.warm[k],palette.cold.num(),palette.cold[k+1]);
      return 1;
    endfunction
  endclass
  class scene;
    fill tools[int];
    function new();
      brush b=new;
      tools[3]=b;
    endfunction
    function bit apply(key_t k, output colors_t out);
      colors_t painted;
      if(!tools[3].paint(k,painted)) return 0;
      $display("T|middle %0d %h %0d %h",painted.warm.num(),painted.warm[k],painted.cold.num(),painted.cold[k+1]);
      out=painted;
      return 1;
    endfunction
  endclass
  function automatic void clear_warm(inout colors_t p);
    p.warm.delete();
    p.cold[6]=16'h42;
  endfunction
  task automatic paint_over(output colors_t v);
    v.warm[18]=16'hf385;
  endtask
  class card;
    colors_t ink;
    function void print();
      $display("T|inside %0d %0d",ink.warm.num(),ink.cold.num());
    endfunction
  endclass
  initial begin
    scene art=new;
    card image=new;
    key_t k=42'h2a010000008;
    if(art.apply(k,image.ink))
      $display("T|out %0d %h %0d %h",image.ink.warm.num(),image.ink.warm[k],image.ink.cold.num(),image.ink.cold[k+1]);
    image.print();
    foreach(image.ink.warm[spot]) $display("T|loop %h %h",spot,image.ink.warm[spot]);
    clear_warm(image.ink);
    $display("T|function %0d %0d %h %h",image.ink.warm.num(),image.ink.cold.num(),image.ink.cold[k+1],image.ink.cold[6]);
    paint_over(image.ink);
    $display("T|task %0d %h %0d",image.ink.warm.num(),image.ink.warm[18],image.ink.cold.num());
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
            "T|in 1 4a22 1 907d",
            "T|middle 1 4a22 1 907d",
            "T|out 1 4a22 1 907d",
            "T|inside 1 1",
            "T|loop 2a010000008 4a22",
            "T|function 0 2 907d 0042",
            "T|task 1 f385 0"
        ]
    );
}

/// §7.8, §12.7.3. Foreach keeps the key type of each field after output binding and a second copy.
#[test]
fn signed_and_unsigned_key_types_survive_an_object_property_copy() {
    let src = r#"
module top;
  typedef bit signed [41:0] x_t;
  typedef bit [8:0] y_t;
  typedef byte line_t [x_t];
  typedef struct { line_t row; int col[y_t]; } grid_t;
  class board;
    grid_t grid;
    function void show();
      foreach(grid.row[x])
        $display("T|inner %0d %0d %0d",$bits(x),x,grid.row[x]);
    endfunction
  endclass
  function automatic void put(output grid_t g);
    g.row[-2]=11;
    g.row[42'h10_0000_0007]=12;
    g.col[9'h1fc]=13;
  endfunction
  initial begin
    board p=new;
    board q=new;
    put(p.grid);
    foreach(p.grid.row[x])
      $display("T|outer %0d %0d %0d",$bits(x),x,p.grid.row[x]);
    foreach(p.grid.col[y])
      $display("T|col %0d %0d %0d",$bits(y),y,p.grid.col[y]);
    q.grid=p.grid;
    p.grid.row.delete();
    q.show();
    $display("T|counts %0d %0d",p.grid.row.num(),q.grid.row.num());
  end
endmodule
"#;
    let result = xezim::simulate(src, 100).unwrap();
    let mut lines: Vec<_> = result
        .output
        .iter()
        .map(|line| line.message.trim())
        .collect();
    // Inspect key types and values independently of iteration order.
    lines.sort_unstable();
    assert_eq!(
        lines,
        [
            "T|col 9 508 13",
            "T|counts 0 2",
            "T|inner 42 -2 11",
            "T|inner 42 68719476743 12",
            "T|outer 42 -2 11",
            "T|outer 42 68719476743 12",
        ]
    );
}
