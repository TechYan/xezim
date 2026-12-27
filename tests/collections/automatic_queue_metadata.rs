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

fn readings(src: &str) -> Vec<String> {
    xezim::simulate(src, 100)
        .unwrap()
        .output
        .iter()
        .map(|line| line.message.trim().to_owned())
        .collect()
}

/// §6.21, §7.2.2, §9.4: a class task may be asleep between declaring
/// a fresh record and filling it. A copy in another task owns its queues.
#[test]
fn copying_a_same_named_record_does_not_inject_an_old_item_into_a_waiter() {
    let src = r#"
module top;
  typedef struct {int palette; int shades[$];} paint;
  typedef paint paints[$];
  typedef struct {int seq; paints layers; paints marks;} canvas;

  class Gallery;
    canvas current;
    function void add(input int seq, ref paints layers, ref paints marks);
      paint p;
      p.palette=seq*10;
      p.shades.push_back(seq+4);
      if (seq%2) layers.push_back(p);
      else marks.push_back(p);
    endfunction
    function void save(input canvas piece);
      current=piece;
    endfunction
    task run();
      fork
        forever begin
          canvas picture;
          #3;
          picture.seq=$time/3;
          add(picture.seq,picture.layers,picture.marks);
          save(picture);
        end
      join
    endtask
  endclass

  Gallery shop;
  task automatic study();
    repeat (2) begin
      #7;
      begin
        canvas picture=shop.current;
        $display("T|inspect %0d %0d %0d %0d",picture.seq,picture.layers.size(),
                   picture.marks.size(),picture.marks[0].shades.size());
      end
      #3;
      $display("T|gallery %0d %0d %0d",shop.current.seq,shop.current.layers.size(),
                 shop.current.marks.size());
      #2;
    end
  endtask
  initial begin
    shop=new;
    fork shop.run(); join_none
    study();
    $finish;
  end
endmodule
"#;
    assert_eq!(
        readings(src),
        [
            "T|inspect 2 0 1 1",
            "T|gallery 3 1 0",
            "T|inspect 6 0 1 1",
            "T|gallery 7 1 0"
        ]
    );
}

/// §6.21, §7.8, §7.10: overlap two calls and return from the older one first.
#[test]
fn overlapping_calls_keep_queue_elements_and_associative_entries() {
    let src = r#"
module top;
  typedef struct { int tone; int mix[$]; } pigment;
  typedef struct { int ref_no; pigment paints[$]; int costs[string]; } batch;
  task automatic reserve(int tone, int pause);
    batch box;
    pigment p;
    p.tone=tone;
    p.mix.push_back(tone+1);
    box.ref_no=tone+2;
    box.paints.push_back(p);
    box.costs["blue"]=tone+3;
    #pause;
    $display("T|box %0t %0d %0d %0d %0d %0d %0d",$time,tone,box.ref_no,
         box.paints.size(),box.paints[0].tone,box.paints[0].mix[0],box.costs["blue"]);
  endtask
  initial begin
    fork
      reserve(31,4);
      begin #1; reserve(63,6); end
    join
    $finish;
  end
endmodule
"#;
    assert_eq!(
        readings(src),
        ["T|box 4 31 33 1 31 32 34", "T|box 7 63 65 1 63 64 66"]
    );
}

/// §6.21, §7.5: each live record has its own array.
#[test]
fn overlapping_calls_keep_dynamic_array_bounds_and_values() {
    let src = r#"
module top;
  typedef struct { int base; int samples[]; } page;
  task automatic record(int mark, int pause);
    page book;
    book.base=mark;
    book.samples=new[2];
    book.samples[0]=mark+1;
    book.samples[1]=mark+2;
    #pause;
    $display("T|view %0t %0d %0d %0d %0d",$time,book.base,book.samples.size(),book.samples[0],book.samples[1]);
  endtask
  initial begin
    fork
      record(17,3);
      begin #1; record(85,4); end
    join
    $finish;
  end
endmodule
"#;
    assert_eq!(
        readings(src),
        ["T|view 3 17 2 18 19", "T|view 5 85 2 86 87"]
    );
}

/// §6.21, §23.9: leaving an inner scope reveals the outer queue.
#[test]
fn an_inner_block_restores_the_enclosing_member() {
    let src = r#"
module top;
  typedef struct { int code; int values[$]; } tray;
  task automatic stack();
    tray entry;
    entry.code=2;
    entry.values.push_back(4);
    begin
      tray entry;
      entry.code=9;
      entry.values.push_back(11);
      #2;
      $display("T|inner %0d %0d %0d",entry.code,entry.values.size(),entry.values[0]);
    end
    $display("T|outer %0d %0d %0d",entry.code,entry.values.size(),entry.values[0]);
  endtask
  initial begin
    stack();
    $finish;
  end
endmodule
"#;
    assert_eq!(readings(src), ["T|inner 9 1 11", "T|outer 2 1 4"]);
}

/// §6.21, §9.3.2: fork siblings and the parent share their captured declaration.
#[test]
fn fork_children_share_the_enclosing_queue() {
    let src = r#"
module top;
  typedef struct { int base; int numbers[$]; } bundle;
  task automatic share();
    bundle stack;
    stack.base=3;
    stack.numbers.push_back(7);
    fork
      begin #2; stack.numbers.push_back(11); end
      begin #4; $display("T|other %0d %0d %0d",stack.numbers.size(),stack.numbers[0],stack.numbers[1]); end
    join
    $display("T|parent %0d %0d %0d",stack.numbers.size(),stack.numbers[0],stack.numbers[1]);
  endtask
  initial begin
    share();
    $finish;
  end
endmodule
"#;
    assert_eq!(readings(src), ["T|other 2 7 11", "T|parent 2 7 11"]);
}

/// §6.21, §9.3.2: only one child declares a new record of the same name.
#[test]
fn a_sibling_can_still_update_a_shadowed_queue() {
    let src = r#"
module top;
  typedef struct { int id; int nums[$]; } record_t;
  task automatic store();
    record_t card;
    card.id=1;
    card.nums.push_back(27);
    fork
      begin
        #2;
        card.nums.push_back(31);
        $display("T|sibling %0d %0d %0d",card.nums.size(),card.nums[0],card.nums[1]);
      end
      begin
        record_t card;
        card.id=2;
        card.nums.push_back(82);
        #4;
        $display("T|hidden %0d %0d",card.nums.size(),card.nums[0]);
      end
    join
    $display("T|visible %0d %0d %0d",card.nums.size(),card.nums[0],card.nums[1]);
  endtask
  initial begin
    store();
    $finish;
  end
endmodule
"#;
    assert_eq!(
        readings(src),
        ["T|sibling 2 27 31", "T|hidden 1 82", "T|visible 2 27 31"]
    );
}

/// §6.21: restore all live recursive calls, including the suspended callers.
#[test]
fn recursion_unwinds_suspended_member_bindings_in_order() {
    let src = r#"
module top;
  typedef struct { int id; int items[$]; } catalog;
  task automatic visit(input int level);
    catalog page;
    page.id=level;
    page.items.push_back(4+level);
    if (level>0) visit(level-1);
    #1;
    $display("T|page %0t %0d %0d %0d",$time,page.id,page.items.size(),page.items[0]);
  endtask
  initial begin
    visit(2);
    $finish;
  end
endmodule
"#;
    assert_eq!(
        readings(src),
        ["T|page 1 0 1 4", "T|page 2 1 1 5", "T|page 3 2 1 6"]
    );
}

/// §6.21, §9.3.2: a captured queue outlives the call that declared it.
#[test]
fn a_detached_child_retains_its_own_activation() {
    let src = r#"
module top;
  typedef struct { int code; int counts[$]; } card;
  task automatic register_one(input int mark);
    card ticket;
    ticket.code=mark;
    ticket.counts.push_back(mark);
    fork
      begin #3; $display("T|retained %0d %0d %0d",ticket.code,ticket.counts.size(),ticket.counts[0]); end
    join_none
  endtask
  initial begin
    register_one(42);
    #1;
    register_one(72);
    #6;
    $finish;
  end
endmodule
"#;
    assert_eq!(readings(src), ["T|retained 42 1 42", "T|retained 72 1 72"]);
}

/// §6.21, §7.10: preallocated cells of a hidden module queue must not
/// receive an automatic field's writes, including the clears on deletion.
#[test]
fn automatic_fields_leave_module_array_cells_unchanged() {
    let src = r#"
module top;
  typedef struct { int tag; int nums[$]; } box_t;
  box_t item;
  task automatic note(input int n, input int pause);
    box_t item;
    item.tag = n;
    item.nums.push_back(n);
    item.nums.push_back(n+1);
    #pause;
    $display("T|local %0d %0d %0d %0d",item.tag,item.nums.size(),item.nums[0],item.nums[1]);
    item.nums.delete();
  endtask
  initial begin
    item.tag = 9;
    item.nums.push_back(81);
    item.nums.push_back(82);
    item.nums.push_back(83);
    fork
      note(13,3);
      begin #1; note(21,4); end
      begin
        #2;
        $display("T|other %0d %0d %0d %0d",item.tag,item.nums.size(),item.nums[0],item.nums[1]);
      end
    join
    $display("T|after %0d %0d %0d %0d",item.tag,item.nums.size(),item.nums[0],item.nums[2]);
    $finish;
  end
endmodule
"#;
    assert_eq!(
        readings(src),
        [
            "T|other 9 3 81 82",
            "T|local 13 2 13 14",
            "T|local 21 2 21 22",
            "T|after 9 3 81 83",
        ]
    );
}

/// §9.3.2, §20.6.1: the typedef of an automatic record remains visible
/// to a fork child when the declaring call is no longer active.
#[test]
fn type_queries_in_a_detached_child_see_the_captured_typedef() {
    let src = r#"
module top;
  typedef struct { int code; int counts[$]; } card;
  task automatic register_one(input int mark);
    card ticket;
    string kind;
    ticket.code=mark;
    ticket.counts.push_back(mark);
    kind=$typename(ticket);
    fork
      begin
        #3;
        $display("T|type %0d %0d %0d",ticket.code,kind==$typename(ticket),$typename(card)==$typename(ticket));
      end
    join_none
  endtask
  initial begin
    register_one(42);
    #1;
    register_one(72);
    #6;
    $finish;
  end
endmodule
"#;
    assert_eq!(readings(src), ["T|type 42 1 1", "T|type 72 1 1"]);
}
