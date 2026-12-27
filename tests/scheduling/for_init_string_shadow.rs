//! §6.21, §12.7.1: a loop variable has its declared type until the loop
//! exits, even if a string in the enclosing scope has the same name.

fn check(src: &str, expected: &[&str]) {
    let result = xezim::simulate(src, 100).unwrap();
    let lines: Vec<_> = result.output.iter().map(|s| s.message.trim()).collect();
    assert_eq!(lines, expected);
}

#[test]
fn numeric_loop_bound_hides_a_string_local() {
    check(
        r#"
module top;
  class ruler;
    function void measure;
      string mark="cm";
      int index[int];
      int count=0;
      for (int mark=254; mark<=255; mark++) begin
        index[mark]=count++;
        $display("T|mark %0d %0d %b",mark,$bits(mark),mark<8);
        if (count==4) break;
      end
      $display("T|unit %s %0d",mark,index.num());
    endfunction
  endclass
  initial begin
    ruler r;
    r=new;
    r.measure();
  end
endmodule
"#,
        &["T|mark 254 32 0", "T|mark 255 32 0", "T|unit cm 2"],
    );
}

#[test]
fn counter_type_survives_a_delay_and_restores_the_formal() {
    check(
        r#"
module top;
  task automatic print_run(input string row);
    int calls=0;
    for (int row=255; row<=256; row++) begin
      #1;
      $display("T|tick %0d %0d %b",row,$bits(row),row<8);
      calls++;
      if(calls==3) break;
    end
    $display("T|name %s %0d",row,row.len());
  endtask
  initial print_run("ink");
endmodule
"#,
        &["T|tick 255 32 0", "T|tick 256 32 0", "T|name ink 3"],
    );
}
