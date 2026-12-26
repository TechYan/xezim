//! §13.4.1, §13.5.1: returned collection members survive argument binding.

#[test]
fn pass_a_returned_structure_directly_to_a_method() {
    let src = r#"
module top;
  typedef struct packed { bit [11:0] code; bit [31:0] key; } stamp_t;
  typedef struct { stamp_t stamp; int values[$]; bit valid; } chunk_t;
  class sink;
    function void push(chunk_t data);
      $display("T|rx %h %b %0d %0d",data.stamp,data.valid,data.values.size(),data.values[0]);
    endfunction
  endclass
  class source;
    sink dst;
    function new;
      dst=new;
    endfunction
    function chunk_t make(int key);
      chunk_t data;
      data.stamp.code=12'h9c3;
      data.stamp.key=key;
      data.valid=1;
      data.values.push_back(112);
      $display("T|tx %h %b %0d %0d",data.stamp,data.valid,data.values.size(),data.values[0]);
      return data;
    endfunction
    function void send(int k);
      chunk_t temp;
      dst.push(make(k));
      temp=make(k);
      dst.push(temp);
    endfunction
  endclass
  initial begin
    source s=new;
    s.send(15);
  end
endmodule
"#;
    let result = xezim::simulate(src, 100).unwrap();
    let lines: Vec<_> = result
        .output
        .iter()
        .map(|line| line.message.trim())
        .collect();
    let expected = [
        "T|tx 9c30000000f 1 1 112",
        "T|rx 9c30000000f 1 1 112",
        "T|tx 9c30000000f 1 1 112",
        "T|rx 9c30000000f 1 1 112",
    ];
    assert_eq!(lines, expected);
    super::spec_width_paths::check_cli_paths(src, &[("XEZIM_METHOD_TIER", "0")], &expected);
}
