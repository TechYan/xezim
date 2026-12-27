//! §7.2.1, §8.4, §13.4.1. A packed field used in a return expression
//! is a slice, even when the low bits of its containing value coincide
//! with the handle of an object having a same-named array. Resolving the
//! return type must not evaluate a selector a second time.

use super::reproducer_paths::check_method_paths;

#[test]
fn return_a_packed_field_in_the_presence_of_a_same_named_array() {
    let source = r#"
typedef struct packed { bit lit; longint unsigned row; } tile;
typedef bit lamps[3];
class cabinet;
  lamps lit;
  function new();
    lit[1] = 1;
  endfunction
endclass
class window;
  int reads;
  function bit select_row(longint unsigned n);
    tile t = {1'b1, n};
    reads += int'(t.lit);
    return t.lit;
  endfunction
  function lamps read_all(cabinet c);
    return c.lit;
  endfunction
endclass
module top;
  tile tiles[2];
  int here;
  function automatic bit step();
    return tiles[here++].lit;
  endfunction
  function automatic bit outside(tile t);
    return t.lit;
  endfunction
  initial begin
    cabinet c = new;
    window w = new;
    int count = 0, seen = 0;
    lamps row;
    bit selected;
    tiles[0] = {1'b1, 64'd12};
    tiles[1] = '0;
    selected = step();
    $display("TEST_step %0d %0d", selected, here);
    for (int i = 0; i < 32; i++) begin
      tile t = {1'b1, 32'd0, i};
      count += int'(w.select_row(i));
      seen += int'(outside(t));
    end
    row = w.read_all(c);
    $display("TEST_lit %0d %0d %b%b%b", count, seen, row[0], row[1], row[2]);
    $display("TEST_direct %0d", w.reads);
  end
endmodule
"#;
    check_method_paths(
        source,
        "top",
        &["TEST_step 1 1", "TEST_lit 32 32 010", "TEST_direct 32"],
    );
}
