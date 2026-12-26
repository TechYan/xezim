//! §7.6, §7.10.2 and §13.5.1: a dynamic array passed to a queue method
//! is copied by value, whether it belongs to another object or is local.

#[test]
fn pushing_an_array_property_copies_the_row_from_its_owner() {
    let src = r#"
typedef bit [67:0] elem;
class packet;
  elem data[];
endclass
class driver;
  elem fifo[$][];
  function void save(packet p);
    elem tmp[];
    tmp = p.data;
    $display("T|in %0d %h", p.data.size(),p.data[0]);
    fifo.push_back(p.data);
    fifo.push_back(tmp);
    $display("T|size %0d %0d %0d", fifo.size(),fifo[0].size(),fifo[1].size());
    $display("T|out %h %h",fifo[0][0],fifo[1][1]);
    p.data[0]=0;
    tmp[1]=0;
    $display("T|independent %h %h",fifo[0][0],fifo[1][1]);
    fifo[1]=p.data;
    $display("T|updated %0d %h",fifo[1].size(),fifo[1][1]);
    fifo.delete(0);
    $display("T|pop %0d %0d %h",fifo.size(),fifo[0].size(),fifo[0][1]);
  endfunction
endclass
module top;
  packet p;
  driver d;
  initial begin
    p=new;
    d=new;
    p.data=new[2];
    p.data[0]=68'h80000000000000017;
    p.data[1]=68'h1000000000000002b;
    d.save(p);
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
            "T|in 2 80000000000000017",
            "T|size 2 2 2",
            "T|out 80000000000000017 1000000000000002b",
            "T|independent 80000000000000017 1000000000000002b",
            "T|updated 2 1000000000000002b",
            "T|pop 1 2 1000000000000002b",
        ]
    );
}
