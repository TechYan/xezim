//! §6.21, §7.10, §12.7.3: automatic struct members are fresh on every call.

#[test]
fn repeated_calls_keep_queue_iteration_and_deletion() {
    let src = r#"
module top;
  typedef struct { string key; int val; } row_t;
  typedef row_t rows_t[$];
  typedef struct { rows_t left; rows_t right; } frame_t;
  function automatic void visit(int n);
    frame_t v;
    row_t r;
    r.key="a";
    for(int j=0; j<n; ++j) begin r.val=10*j; v.left.push_back(r); end
    $display("T|n=%0d %0d %0d",n,v.left.size(),v.right.size());
    foreach(v.left[i]) $display("T|left %0d %0d %0d",i,v.left[i].val,v.left.size());
    v.left.delete();
    $display("T|del %0d",v.left.size());
    foreach(v.left[i]) $display("T|empty %0d %0d",i,v.left.size());
    foreach(v.right[i]) $display("T|right %0d %0d",i,v.right.size());
  endfunction
  initial begin visit(3);visit(2);visit(0); end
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
            "T|n=3 3 0",
            "T|left 0 0 3",
            "T|left 1 10 3",
            "T|left 2 20 3",
            "T|del 0",
            "T|n=2 2 0",
            "T|left 0 0 2",
            "T|left 1 10 2",
            "T|del 0",
            "T|n=0 0 0",
            "T|del 0"
        ]
    );
}
