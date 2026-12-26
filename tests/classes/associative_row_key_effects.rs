//! §7.6, §7.8, §11.3.2: reading and writing a full row evaluates each key once.

#[test]
fn evaluate_fixed_row_keys_once() {
    let src = r#"
module top;
  class sampler;
    int hits;
    int data[int][2];
    function int tick();
      hits++;
      return 2;
    endfunction
    function void run();
      int row[2], tmp[2];
      int k=2;
      row[0]=31;
      row[1]=63;
      data[tick()]=row;
      $display("T|call %0d %0d %0d %0d",hits,data.num(),data[2][0],data[2][1]);
      tmp=data[tick()];
      $display("T|get %0d %0d %0d",hits,tmp[0],tmp[1]);
      row[0]=7;
      data[k++]=row;
      $display("T|increment %0d %0d %0d",k,data[2][0],data[2][1]);
    endfunction
  endclass
  initial begin
    sampler h=new;
    h.run();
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
        ["T|call 1 1 31 63", "T|get 2 31 63", "T|increment 3 7 63"]
    );
}
