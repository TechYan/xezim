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

/// §7.2.2, §8.4, §13.5.2: copying a structure out to an object
/// property copies the fields of each element of its queue.
#[test]
fn copy_back_to_a_structure_property_preserves_nested_queues() {
    let src = r#"
package studio;
  typedef struct { int id; byte colors[$]; } piece_t;
  typedef struct { int number; piece_t pieces[$]; } shelf_t;
  class cabinet;
    shelf_t shelf;
  endclass
  class curator;
    function void fill(output shelf_t target);
      piece_t part;
      target.number = 8;
      part.id = 23;
      part.colors.push_back(41);
      target.pieces.push_back(part);
    endfunction
    task adjust(inout shelf_t target);
      piece_t part;
      part.id = target.pieces[0].id + 1;
      part.colors.push_back(63);
      target.pieces.push_back(part);
    endtask
  endclass
endpackage
module top;
  import studio::*;
  initial begin
    cabinet c;
    curator u;
    c = new;
    u = new;
    u.fill(c.shelf);
    $display("T|fill %0d %0d %0d %0d",c.shelf.number,c.shelf.pieces.size(),c.shelf.pieces[0].id,c.shelf.pieces[0].colors[0]);
    u.adjust(c.shelf);
    $display("T|adjust %0d %0d %0d %0d",c.shelf.pieces.size(),c.shelf.pieces[0].id,c.shelf.pieces[1].id,c.shelf.pieces[1].colors[0]);
  end
endmodule

"#;
    let result = xezim::simulate(src, 100).unwrap();
    let lines: Vec<_> = result
        .output
        .iter()
        .map(|line| line.message.trim())
        .collect();
    assert_eq!(lines, ["T|fill 8 1 23 41", "T|adjust 2 23 24 63"]);
}

/// §7.2.2, §7.5, §7.10: saving a structure under a dynamic array
/// element copies its queue, including an empty replacement.
#[test]
fn copy_nested_structure_into_dynamic_array_element() {
    let src = r#"
package paints;
  typedef struct { int label; byte shades[$]; } sample_t;
  typedef struct { sample_t card; } page_t;
  class catalog;
    page_t pages[];
    function new;
      pages = new[2];
    endfunction
    function void save(int pos, sample_t s);
      pages[pos].card = s;
    endfunction
    function void show(int pos);
      $display("T|card %0d %0d %0d",pos,pages[pos].card.label,pages[pos].card.shades.size());
      if (pages[pos].card.shades.size())
        $display("T|shade %0d",pages[pos].card.shades[0]);
    endfunction
  endclass
endpackage
module top;
  import paints::*;
  initial begin
    catalog c;
    sample_t s;
    c = new;
    s.label = 7;
    s.shades.push_back(21);
    c.save(0,s);
    s.label = 8;
    s.shades[0] = 43;
    c.save(1,s);
    s.shades.delete();
    c.show(0);
    c.show(1);
    c.save(0,s);
    c.show(0);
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
            "T|card 0 7 1",
            "T|shade 21",
            "T|card 1 8 1",
            "T|shade 43",
            "T|card 0 8 0",
        ]
    );
}

/// §6.18, §7.6, §13.5.1: a collection formal retains the unpacked
/// dimensions of its typedef. An input is a copy, including when the
/// caller's automatic variable has the same name as the formal.
#[test]
fn function_inputs_copy_typedef_arrays_of_unpacked_structs() {
    let src = r#"
package field;
  typedef struct { bit [7:0] angle; bit [15:0] height; } kite;
  typedef kite breeze[];
  typedef breeze group_t;
  typedef kite ridge[2];
  typedef kite trail[$];
endpackage
module top;
  import field::*;
  function automatic int inspect(input breeze pack);
    int size = pack.size();
    $display("T|same %0d %0d %0d",size,pack[0].height,pack[1].height);
    if (size!=0) pack[0].height=0;
    return size;
  endfunction
  function automatic void read_all(input field::breeze incoming, input group_t second, input kite inline_items[]);
    $display("T|data %0d %0d %0d %0d %0d %0d",incoming.size(),incoming[0].height,second.size(),second[1].height,inline_items.size(),inline_items[0].height);
  endfunction
  function automatic void read_more(input trail path, input ridge rail);
    $display("T|more %0d %0d %0d %0d",path.size(),path[1].height,$size(rail),rail[1].height);
  endfunction
  task automatic visit();
    breeze pack;
    int n;
    ridge edge_items;
    trail path;
    pack=new[2];
    pack[0].height=44;
    pack[1].height=71;
    edge_items[1].height=31;
    path.push_back(pack[0]);
    path.push_back(pack[1]);
    n=inspect(pack);
    read_all(pack,pack,pack);
    read_more(path,edge_items);
    $display("T|after %0d %0d %0d %0d",n,pack.size(),pack[0].height,pack[1].height);
  endtask
  initial visit();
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
            "T|same 2 44 71",
            "T|data 2 44 2 71 2 44",
            "T|more 2 71 2 31",
            "T|after 2 2 44 71",
        ]
    );
}

/// §6.18, §13.5.1, §26.3: the package on a formal determines whether it
/// names an array or a single struct. Neither a same-named local array
/// nor the calling class's queue changes the declared type.
#[test]
fn qualified_formals_keep_their_own_unpacked_dimensions() {
    let src = r#"
package exhibit;
  typedef struct { int value; } piece_t;
  typedef piece_t sign_t;
  function automatic int read_value(sign_t piece);
    return piece.value;
  endfunction
endpackage
package gallery;
  typedef exhibit::piece_t sign_t[];
endpackage
module top;
  typedef exhibit::piece_t sign_t[];
  function automatic int first(gallery::sign_t line);
    return line[0].value;
  endfunction
  function automatic int scalar(exhibit::sign_t piece);
    return piece.value;
  endfunction
  class visitor;
    typedef int sign_t[$];
    function automatic int read(exhibit::piece_t p);
      return exhibit::read_value(p);
    endfunction
  endclass
  initial begin
    exhibit::sign_t one;
    sign_t many;
    visitor v;
    v = new;
    one.value = 14;
    many = new[1];
    many[0].value = 25;
    $display("signs %0d %0d %0d %0d", first(many), scalar(one),
             exhibit::read_value(one), v.read(one));
  end
endmodule
"#;
    let result = xezim::simulate(src, 100).unwrap();
    let lines: Vec<_> = result
        .output
        .iter()
        .map(|line| line.message.trim())
        .collect();
    assert_eq!(lines, ["signs 25 14 14 14"]);
}
