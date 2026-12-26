//! §7.2.2, §7.8, §13.5.2: associative members travel with output and inout records.

#[test]
fn copy_back_associative_members_across_call_frames() {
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
  initial begin
    scene art=new;
    colors_t c;
    key_t k=42'h2a010000008;
    if(art.apply(k,c))
      $display("T|out %0d %h %0d %h",c.warm.num(),c.warm[k],c.cold.num(),c.cold[k+1]);
    clear_warm(c);
    $display("T|function %0d %0d %h %h",c.warm.num(),c.cold.num(),c.cold[k+1],c.cold[6]);
    paint_over(c);
    $display("T|task %0d %h %0d",c.warm.num(),c.warm[18],c.cold.num());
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
            "T|function 0 2 907d 0042",
            "T|task 1 f385 0"
        ]
    );
}
