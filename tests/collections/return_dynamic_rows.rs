//! §7.6 and §13.4: returning a ragged array preserves every row.

#[test]
fn keep_dynamic_row_lengths_across_a_method_return() {
    let src = r#"
typedef logic vector_t[];
typedef vector_t table_t[];
class decoder;
  function table_t unpack_bits(input logic data[]);
    table_t rows;
    int k=0;
    rows=new[3];
    for(int i=2;i>=0;--i) begin
      rows[i]=new[i+1];
      for(int j=0;j<rows[i].size();++j) rows[i][j]=data[k++];
    end
    $display("T|in %0d %0d %0d %0d %b%b%b",rows.size(),rows[0].size(),rows[1].size(),rows[2].size(),rows[0][0],rows[1][1],rows[2][2]);
    return rows;
  endfunction
endclass
module top;
  decoder d;
  table_t m;
  initial begin
    logic data[]='{0,1,1,1,0,1};
    d=new;
    m=d.unpack_bits(data);
    $display("T|out %0d %0d %0d %0d %b%b%b",m.size(),m[0].size(),m[1].size(),m[2].size(),m[0][0],m[1][1],m[2][2]);
  end
endmodule
"#;
    let result = xezim::simulate(src, 100).unwrap();
    let lines: Vec<_> = result
        .output
        .iter()
        .map(|line| line.message.trim())
        .collect();
    assert_eq!(lines, ["T|in 3 1 2 3 101", "T|out 3 1 2 3 101"]);
}
