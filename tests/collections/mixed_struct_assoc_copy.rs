//! §7.2.2, §7.8, §7.10, §13.5.2. Preserve both collection fields, including when the formal and actual share a name.

#[test]
fn copy_string_keys_and_queues_through_output_and_inout() {
    let src = r#"
module top;
  typedef int tags_t[string];
  typedef struct { tags_t tags; int elements[$]; int id; } record_t;
  function automatic void revise(inout record_t r);
    r.id += 5;
    r.tags["west"] += r.tags["east"];
    r.elements.push_back(r.tags["west"]);
  endfunction
  task automatic replace(output record_t r);
    r.id = 18;
    r.tags["west"] = 3;
    r.elements.push_back(99);
  endtask
  class maker;
    function void write(output record_t x);
      x.tags["east"]=8;
      x.tags["west"]=15;
      x.elements.push_back(61);
      x.id=4;
      revise(x);
    endfunction
  endclass
  initial begin
    maker m=new;
    record_t r;
    r.tags["north"]=99;
    r.elements.push_back(1);
    m.write(r);
    $display("T|write %0d %0d %0d %0d %0d %0d",r.id,r.tags.num(),r.tags["west"],r.elements.size(),r.elements[0],r.elements[1]);
    revise(r);
    $display("T|revise %0d %0d %0d %0d %0d",r.id,r.tags.num(),r.tags["west"],r.elements.size(),r.elements[2]);
    replace(r);
    $display("T|replace %0d %0d %0d %0d %0d",r.id,r.tags.num(),r.tags["west"],r.elements.size(),r.elements[0]);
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
            "T|write 9 2 23 2 61 23",
            "T|revise 14 2 31 3 31",
            "T|replace 18 1 3 1 99"
        ]
    );
}
