//! §8.4, §11.4.11: selecting a class handle from an associative array
//! preserves its identity. Include the case with no null arm.

use super::spec_width_paths::check_cli_paths;

const SOURCE: &str = r#"
class Item;
  int value;
  function new(int v); value=v; endfunction
endclass

class Lookup;
  Item table_by_key[Item];

  function void add(Item key, Item target);
    table_by_key[key] = target;
  endfunction

  function void check(Item a, Item b, Item chosen);
    Item result;
    result = table_by_key.exists(a) ? table_by_key[a] : null;
    $display("T|nullable %0d",result==chosen);
    result = table_by_key.exists(b) ? table_by_key[a] : table_by_key[b];
    $display("T|two %0d",result==chosen);
    $display("T|equal %0d",table_by_key[a]==table_by_key[b]);
    result = table_by_key.exists(chosen) ? table_by_key[chosen] : null;
    $display("T|missing %0d",result==null);
  endfunction
endclass

module top;
  Lookup owner;
  Item a,b,x,pad,y;
  initial begin
    owner=new;
    a=new(1);
    b=new(2);
    x=new(3);
    pad=new(4);
    y=new(5);
    owner.add(a,x);
    owner.add(b,y);
    owner.check(a,b,x);
  end
endmodule
"#;

#[test]
fn a_conditional_preserves_a_selected_handle_in_both_method_tiers() {
    let expected = ["T|nullable 1", "T|two 1", "T|equal 0", "T|missing 1"];
    check_cli_paths(SOURCE, &[("XEZIM_COMPILE_METHODS", "0")], &expected);
    check_cli_paths(SOURCE, &[("XEZIM_METHOD_TIER", "0")], &expected);
}
