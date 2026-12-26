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

// §7.5: an unallocated row is empty, including after another call
// allocated the same row. A flat return can share neither row metadata
// nor element storage with a nested return.
#[test]
fn alternate_empty_rows_and_flat_returns() {
    let src = r#"
typedef logic [7:0] word_t;
typedef word_t vector_t[];
typedef vector_t table_t[];
class decoder;
  function table_t ragged(int length);
    table_t items;
    items=new[3];
    if(length>1) items[0]=new[1];
    items[1]=new[length];
    items[2]=new[0];
    if(length>0) items[1][length-1]=8'hcx;
    return items;
  endfunction
  function vector_t flat();
    vector_t items;
    items=new[3];
    items[0]=8'd9;
    items[1]=8'd11;
    items[2]=8'd13;
    return items;
  endfunction
endclass
module top;
  decoder d;
  table_t m;
  vector_t v;
  initial begin
    d=new;
    for (int n=2;n>=0;n--) begin
      m=d.ragged(n);
      $display("T|%0d %0d %0d %0d %h",m.size(),m[0].size(),m[1].size(),m[2].size(),m[1][0]);
      v=d.flat();
      $display("T|flat %0d %0d %0d %0d",v.size(),v[0],v[1],v[2]);
    end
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
            "T|3 1 2 0 xx",
            "T|flat 3 9 11 13",
            "T|3 0 1 0 cx",
            "T|flat 3 9 11 13",
            "T|3 0 0 0 xx",
            "T|flat 3 9 11 13",
        ]
    );
}
