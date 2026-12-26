//! §7.6, §7.8: an associative element can be a whole fixed array.

#[test]
fn copy_fixed_rows_preserves_other_keys_and_wide_values() {
    let src = r#"
module top;
  typedef struct packed { bit [7:0] label; bit [71:0] value; } tile_t;
  class picture;
    tile_t pixels[int][3];
    function void set_color(int layer, int column, tile_t color);
      tile_t temp[3]=pixels[layer];
      temp[column]=color;
      pixels[layer]=temp;
      temp[column]='0;
    endfunction
  endclass
  initial begin
    picture pic=new;
    pic.pixels[6][2]=80'hcd;
    pic.set_color(6,0,80'h8a000000000000000042);
    pic.set_color(1,1,80'h4277);
    pic.set_color(6,1,80'h23);
    $display("T|rows %0d %h %h %h",pic.pixels.num(),pic.pixels[6][0],pic.pixels[6][1],pic.pixels[6][2]);
    $display("T|other %h %h %h",pic.pixels[1][0],pic.pixels[1][1],pic.pixels[1][2]);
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
            "T|rows 2 8a000000000000000042 00000000000000000023 000000000000000000cd",
            "T|other 00000000000000000000 00000000000000004277 00000000000000000000"
        ]
    );
}
