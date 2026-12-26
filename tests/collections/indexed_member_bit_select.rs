//! §6.16.3, §7.2, §11.5.1: select a bit or a character by the type of the member.

#[test]
fn vector_field_and_unrelated_string_use_their_own_select_widths() {
    let src = r#"
module top;
  string mask="OK";
  typedef struct { bit [17:0] mask; string name; } field_t;
  typedef field_t group_t[$];
  class counter;
    function void count(const ref group_t fields);
      foreach (fields[k]) begin
        int n=0;
        for (int j=0; j<18; j++)
          if (fields[k].mask[j]) n++;
        $display("T|%0d %0d %0d %h", k, $bits(fields[k].mask[1]), n, fields[k].name[1]);
      end
    endfunction
  endclass
  initial begin
    counter c=new();
    group_t q;
    field_t item;
    item.mask=18'h2ffff;
    item.name="ab";
    q.push_back(item);
    item.mask=18'h10004;
    item.name="cd";
    q.push_back(item);
    c.count(q);
    $display("T|%h",mask[1]);
  end
endmodule
"#;
    let result = xezim::simulate(src, 100).unwrap();
    let lines: Vec<_> = result
        .output
        .iter()
        .map(|line| line.message.trim())
        .collect();
    assert_eq!(lines, ["T|0 1 17 62", "T|1 1 2 64", "T|4b"]);
}
