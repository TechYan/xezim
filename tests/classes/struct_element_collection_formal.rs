//! §7.2.2, §7.10, §13.5.1: pass nested queues from an indexed class property by value.

#[test]
fn struct_actual_from_an_object_queue_copies_its_queue_member() {
    let src = r#"
module top;
  typedef int values_t[$];
  typedef struct { string key; values_t choices; } entry_t;
  class Store;
    entry_t entries[$];
  endclass
  Store s=new;
  function automatic void compare(entry_t a,b);
    $display("T|%s %s %0d %0d %b",a.key,b.key,a.choices.size(),b.choices.size(),
             a.choices==b.choices);
    b.choices.delete();
  endfunction
  initial begin
    entry_t val;
    val.key="one";
    s.entries.push_back(val);
    val.key="two";
    val.choices.push_back(42);
    s.entries.push_back(val);
    compare(val,s.entries[0]);
    compare(val,s.entries[1]);
    compare(s.entries[1],val);
    $display("T|kept %0d %0d",val.choices[0],s.entries[1].choices[0]);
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
            "T|two one 1 0 0",
            "T|two two 1 1 1",
            "T|two two 1 1 1",
            "T|kept 42 42"
        ]
    );
}
