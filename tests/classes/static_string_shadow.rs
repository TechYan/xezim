//! §6.16, §8.9: a caller string has no bearing on a static property.

#[test]
fn static_members_keep_their_type_across_a_call() {
    let src = r#"
class Report;
  static int id = 0;
  static int count[string];
  static function void start();
    id = 32'h8000_0004;
  endfunction
  function void add(string key);
    count[key]++;
    $display("T|%h %0d %0d",id,count.num(),count["x"]);
  endfunction
  static function void dump();
    foreach(count[k]) begin
      $display("T|key %s %0d",k,count[k]);
      break;
    end
  endfunction
endclass
class Caller;
  task run();
    string id="ac", count="d";
    Report r = new;
    Report::start();
    r.add("x");
    Report::dump();
    $display("T|caller %s %s", id, count);
  endtask
endclass
module top;
  initial begin
    Caller c = new;
    c.run();
  end
endmodule
"#;
    let result = xezim::simulate(src, 100).unwrap();
    let lines: Vec<_> = result
        .output
        .iter()
        .map(|line| line.message.trim())
        .collect();
    assert_eq!(lines, ["T|80000004 1 1", "T|key x 1", "T|caller ac d"]);
}
