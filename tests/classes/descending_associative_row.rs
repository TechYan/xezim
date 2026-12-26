//! §7.4.5, §7.6, §7.8.6: a missing row defaults to X and copying follows declared bounds.

#[test]
fn copy_rows_in_declared_order() {
    let src = r#"
module top;
  class storage;
    logic [7:0] rows[string][4:2];
    function void put(string key, int column, logic [7:0] value);
      logic [7:0] line[0:2]=rows[key];
      $display("T|before %0d %02h %02h %02h",rows.num(),line[0],line[1],line[2]);
      line[column]=value;
      rows[key]=line;
    endfunction
  endclass
  initial begin
    storage db=new;
    logic [7:0] v[3];
    db.rows["abc"][4]=8'h1a;
    db.rows["abc"][2]=8'h6e;
    db.put("abc",1,8'hab);
    db.put("xyz",0,8'hd2);
    v=db.rows["abc"];
    $display("T|order %0d %0d %0d %0d",$left(db.rows,2),$right(db.rows,2),$left(db.rows["abc"]),$increment(db.rows,2));
    $display("T|after %0d %h %h %h",db.rows.num(),v[0],v[1],v[2]);
    $display("T|direct %h %h %h",db.rows["xyz"][4],db.rows["xyz"][3],db.rows["xyz"][2]);
    db.rows["uvw"]=v;
    $display("T|back %0d %h %h %h",db.rows.num(),db.rows["uvw"][4],db.rows["uvw"][3],db.rows["uvw"][2]);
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
            "T|before 1 1a xx 6e",
            "T|before 1 xx xx xx",
            "T|order 4 2 4 1",
            "T|after 2 1a ab 6e",
            "T|direct d2 xx xx",
            "T|back 3 1a ab 6e"
        ]
    );
}
