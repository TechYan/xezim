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

/// §7.2.2, §7.10.2, §13.4.1. A call used directly by an insertion
/// method contributes the returned structure's collections exactly once.
/// Moving an older element must keep its independent member storage.
#[test]
fn returned_struct_members_survive_queue_methods() {
    let src = r#"
module top;
  typedef struct { int key; int digits[$]; byte unsigned points[]; int table_by_id[int]; } page_t;
  typedef page_t book_t[$];
  book_t book;
  int count;
  function automatic page_t make(int n);
    page_t r;
    count++;
    r.key=n;
    if (n!=0) begin
      r.digits.push_back(n+1);
      r.points=new[1];
      r.points[0]=n+2;
      r.table_by_id[13]=n+3;
    end
    return r;
  endfunction
  task automatic inspect;
    $display("T|size %0d %0d", book.size(),count);
    foreach (book[j]) begin
      $display("T|row %0d %0d %0d %0d %0d",j,book[j].key,book[j].digits.size(),book[j].points.size(),book[j].table_by_id.num());
      if (book[j].key)
        $display("T|body %0d %0d %0d",book[j].digits[0],book[j].points[0],book[j].table_by_id[13]);
    end
  endtask
  initial begin
    book.push_back(make(10));
    book.push_front(make(20));
    book.insert(1,make(30));
    book.push_back(make(0));
    inspect();
    book.delete();
    book.push_back(make(0));
    inspect();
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
            "T|size 4 4",
            "T|row 0 20 1 1 1",
            "T|body 21 22 23",
            "T|row 1 30 1 1 1",
            "T|body 31 32 33",
            "T|row 2 10 1 1 1",
            "T|body 11 12 13",
            "T|row 3 0 0 0 0",
            "T|size 1 5",
            "T|row 0 0 0 0 0",
        ]
    );
}

/// §7.2.2, §7.10.2, §8.4: a queue inside a structure property
/// stores its unpacked element member by member on the owning object.
#[test]
fn structure_property_queue_keeps_unpacked_elements() {
    let src = r#"
module top;
  typedef struct packed { logic [7:0] value; bit [3:0] channel; } color_t;
  typedef struct { int x; color_t shade; } dot_t;
  typedef dot_t trail_t[$];
  typedef struct { int scale; trail_t dots; } drawing_t;
  class pen;
    drawing_t drawing;
    function void add_point(int x);
      dot_t dot;
      dot.x = x;
      dot.shade = 12'h39b;
      drawing.dots.push_back(dot);
      dot.shade = 12'h000;
    endfunction
  endclass
  initial begin
    pen p;
    dot_t saved;
    p = new;
    p.add_point(17);
    saved = p.drawing.dots[0];
    $display("T|dots %0d %0d %h",p.drawing.dots.size(),p.drawing.dots[0].x,p.drawing.dots[0].shade.value);
    $display("T|saved %0d %h",saved.x,saved.shade);
  end
endmodule

"#;
    let result = xezim::simulate(src, 100).unwrap();
    let lines: Vec<_> = result
        .output
        .iter()
        .map(|line| line.message.trim())
        .collect();
    assert_eq!(lines, ["T|dots 1 17 39", "T|saved 17 39b"]);
}
