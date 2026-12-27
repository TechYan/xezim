//! §6.21, §7.2.1, §14.13, §23.9. A local and an instance can have the same
//! name. Resuming a task must preserve both the sampled value and the
//! field layout of the instance's clockvar.

const DESIGN: &str = r#"
typedef struct packed { logic [6:0] shade; logic done; } ink_t;
typedef struct { logic [1:0][3:0] tint; } swatch_t;
typedef struct { swatch_t ink; int meter; } card_t;

interface scale(input bit clk, input ink_t color);
  clocking cb @(posedge clk);
    input #1step color;
  endclocking
endinterface

module booth(input bit clk);
  wire ink_t line = 8'hb5;
  scale meter(clk, line);
endmodule

class reader;
  virtual scale tap;

  task read();
    int press = 9;
    @(tap.cb);
    $display("T|read %0d %h %h %b", press, tap.cb.color, tap.cb.color.shade, tap.cb.color.done);
  endtask

  task mix();
    card_t press;
    press.ink.tint = 8'h37;
    #4;
    $display("T|mix %h %h", press.ink.tint[1], press.ink.tint[0]);
  endtask
endclass

module top;
  bit clk;
  booth press(clk);
  initial begin
    reader r;
    r = new;
    r.tap = press.meter;
    fork
      r.read();
      begin #1; r.mix(); end
      begin #3; clk = 1; end
    join
    $finish;
  end
endmodule
"#;

fn check(design: &str, reading: &str) {
    let sim = xezim::simulate(design, 100).expect("simulation");
    let lines: Vec<_> = sim.output.iter().map(|line| line.message.trim()).collect();
    assert_eq!(lines, [reading, "T|mix 3 7"]);
}

#[test]
fn swapping_a_struct_local_preserves_a_nested_clockvars_fields() {
    check(DESIGN, "T|read 9 b5 5a 1");
}

#[test]
fn swapping_a_struct_local_preserves_four_state_clockvar_bits() {
    let source = DESIGN
        .replace("8'hb5", "8'b01z101xx")
        .replace("%h %h %b", "%b %b %b");
    check(&source, "T|read 9 01z101xx 01z101x x");
}

#[test]
fn a_local_member_and_an_interface_port_can_share_a_dotted_name() {
    let source = DESIGN
        .replace("int meter;", "int color;")
        .replace(
            "booth press(clk);",
            "wire ink_t source = 8'hb5; scale press(clk, source);",
        )
        .replace("r.tap = press.meter;", "r.tap = press;");
    check(&source, "T|read 9 b5 5a 1");
}

#[test]
fn an_instance_signal_keeps_its_layout_while_a_task_is_suspended() {
    let source = r#"
typedef struct packed { logic [6:0] shade; logic done; } ink_t;
typedef struct { int layer; } card_t;
module booth;
  wire ink_t line = 8'hb5;
endmodule
module top;
  booth press();
  task automatic a();
    int press = 9;
    #3;
    $display("T|a %0d", press);
  endtask
  task automatic b();
    card_t press;
    press.layer = 6;
    #4;
    $display("T|b %0d", press.layer);
  endtask
  initial begin
    fork
      a();
      begin #1; b(); end
      begin
        #4;
        $display("T|line %h %h %b", press.line, press.line.shade, press.line.done);
      end
    join
    $finish;
  end
endmodule
"#;
    let sim = xezim::simulate(source, 100).expect("simulation");
    let lines: Vec<_> = sim.output.iter().map(|line| line.message.trim()).collect();
    assert_eq!(lines, ["T|a 9", "T|line b5 5a 1", "T|b 6"]);
}
