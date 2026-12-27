//! §25.8/§25.9 — a virtual-interface property whose name MATCHES the interface
//! instance it is bound to (`virtual foo_if vif;` bound to `foo_if vif()`).
//!
//! The §25.8 redirect rewrites the root of a chain rooted at a bound virtual
//! interface to the bound instance path, and both callers (`eval_expr_ctx`,
//! `assign_value`) RE-ENTER on the rewrite. When property and instance share a
//! name the rewrite reproduces its input, so the re-entry never terminated:
//! `vif.rload` inside a method aborted the process with a stack overflow
//! (1 GB stack made no difference — unbounded recursion, not depth).
//!
//! That naming is the universal UVM convention — `uvm_config_db#(virtual
//! iface)::set(null, "*", "vif", vif)` paired with `virtual iface vif;` in the
//! component — so every config_db virtual-interface testbench aborted at its
//! first access (xezim#123). Rooting a resolved path ends the rewrite even
//! when the two names match. A member chain still needs to become an instance
//! path for collection method dispatch.
//!
//! Both spellings are pinned here because the crash reproduced on the WRITE
//! path first (`assign_value`) and on the read path independently.

use xezim::simulate;

/// Property and instance both named `vif`: read and write through the vif
/// inside a method must reach the interface instance, not recurse.
const SAME_NAME: &str = r#"
interface rnm_if;
  int rload;
  int other;
endinterface
module tb;
  rnm_if vif();
  class c;
    virtual rnm_if vif;
    task go();
      vif.rload = 42;          // write path (assign_value re-entry)
      vif.other = vif.rload + 1; // read path (eval_expr_ctx re-entry)
    endtask
  endclass
  c h;
  initial begin
    h = new();
    h.vif = vif;
    h.go();
  end
endmodule
"#;

/// The differently-named case must keep working: the rewrite is real there and
/// must still redirect to the bound instance.
const DIFF_NAME: &str = r#"
interface rnm_if;
  int rload;
endinterface
module tb;
  rnm_if the_if();
  class c;
    virtual rnm_if vif;
    task go();
      vif.rload = 7;
    endtask
  endclass
  c h;
  initial begin
    h = new();
    h.vif = the_if;
    h.go();
  end
endmodule
"#;

fn get(sim: &xezim::compiler::Simulator, name: &str) -> u64 {
    sim.get_signal(name)
        .or_else(|| sim.get_signal(&format!("tb.{}", name)))
        .unwrap_or_else(|| panic!("signal not found: {}", name))
        .to_u64()
        .unwrap_or_else(|| panic!("signal {} not u64-able", name))
}

#[test]
fn vif_property_named_like_instance_does_not_recurse() {
    let sim = simulate(SAME_NAME, 1000).expect("simulate failed");
    assert_eq!(get(&sim, "vif.rload"), 42, "write through same-named vif");
    assert_eq!(get(&sim, "vif.other"), 43, "read through same-named vif");
}

#[test]
fn vif_property_named_unlike_instance_still_redirects() {
    let sim = simulate(DIFF_NAME, 1000).expect("simulate failed");
    assert_eq!(get(&sim, "the_if.rload"), 7);
}

/// §25.9, §7.5.2, §7.10.2: collection methods through a class property
/// operate on the bound interface even when the names match. Rebinding
/// the same property must change the receiver at the same call sites.
#[test]
fn same_named_interface_collection_methods() {
    let sim = simulate(
        r#"
interface bank;
  int words[$];
  int slots[];
endinterface
class writer;
  virtual bank port;
  function void add();
    port.words.push_back(port.slots.size() + port.words.size());
    $display("T|sizes %0d %0d", port.words.size(), port.slots.size());
  endfunction
endclass
module top;
  bank port(), other();
  writer w;
  initial begin
    w = new;
    port.slots = new[4];
    other.slots = new[2];
    port.words.push_back(9);
    w.port = port;
    w.add();
    w.port = other;
    w.add();
    w.port = port;
    w.add();
    $display("T|words %0d %0d %0d %0d", port.words[0], port.words[1],
             port.words[2], other.words[0]);
  end
endmodule
"#,
        10,
    )
    .expect("simulate");
    let actual: Vec<_> = sim
        .output
        .iter()
        .map(|line| line.message.trim())
        .filter(|line| line.starts_with("T|"))
        .collect();
    assert_eq!(
        actual,
        [
            "T|sizes 2 4",
            "T|sizes 1 2",
            "T|sizes 3 4",
            "T|words 9 5 6 2"
        ]
    );
}

/// §25.9: a bound nested instance is absolute even when its first segment
/// matches the virtual property. Includes a 128-bit whole write and slices.
#[test]
fn vif_property_matches_nested_instance_root() {
    let sim = simulate(
        include_str!("../fixtures/vif_nested_instance_collision.sv"),
        1000,
    )
    .expect("simulate failed");
    let output = sim
        .output
        .iter()
        .map(|o| o.message.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        output.contains("PASS nested instance name collision"),
        "{output}"
    );
    assert!(!output.contains("Fatal"), "{output}");
}

/// §25.9: a resolved interface call must not reapply a same-named alias.
#[test]
fn vif_nested_return_through_colliding_property() {
    let sim = simulate(
        include_str!("../fixtures/vif_nested_return_collision.sv"),
        1000,
    )
    .expect("simulate failed");
    let output = sim
        .output
        .iter()
        .map(|o| o.message.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        output.contains("PASS") && !output.contains("Fatal"),
        "{output}"
    );
}

/// §7.5, §8.4, §25.9: the array belongs to an object in the interface.
/// The interface handle itself can be named like the instance or differently.
#[test]
fn indexed_writes_to_an_iface_resident_collection() {
    let src = r#"
interface holder;
  class rack;
    logic [15:0] samples[];
    logic [15:0] taken[$];
  endclass
  rack stock=new;
endinterface
class writer;
  virtual holder hub;
  task run();
    hub.stock.samples=new[2];
    hub.stock.samples[0]=16'h7091;
    hub.stock.samples[1]=16'h4386;
    $display("T|provision %0d %h %h",hub.stock.samples.size(),hub.stock.samples[0],hub.stock.samples[1]);
  endtask
endclass
module client(holder hub);
  function automatic logic read_one(int addr, int column);
    return hub.stock.samples[addr % hub.stock.samples.size()][column];
  endfunction
  initial begin
    #2;
    $display("T|lookup %0d %h %h %b %b",hub.stock.samples.size(),hub.stock.samples[0],hub.stock.samples[1],read_one(2,0),read_one(3,0));
    hub.stock.taken.push_back(hub.stock.samples[0]);
    $display("T|copy %0d %h",hub.stock.taken.size(),hub.stock.taken[0]);
  end
endmodule
module top;
  holder IF_NAME();
  client sink(IF_NAME);
  initial begin
    writer w=new;
    w.hub=IF_NAME;
    w.run();
    #3;
    $display("T|remote %0d %h %h",IF_NAME.stock.samples.size(),IF_NAME.stock.samples[0],IF_NAME.stock.samples[1]);
    $finish;
  end
endmodule
"#;
    for instance in ["hub", "other"] {
        let result = simulate(&src.replace("IF_NAME", instance), 100).unwrap();
        let lines: Vec<_> = result
            .output
            .iter()
            .map(|line| line.message.trim())
            .collect();
        assert_eq!(
            lines,
            [
                "T|provision 2 7091 4386",
                "T|lookup 2 7091 4386 1 0",
                "T|copy 1 7091",
                "T|remote 2 7091 4386",
            ],
            "{instance}"
        );
    }
}

/// §7.5, §7.8, §7.10, §11.5.1, §25.9. Select elements and a packed bit through the same handle.
#[test]
fn distinguish_collection_indices_from_packed_bit_indices_through_a_vif() {
    let src = r#"
interface rack_bus;
  class bin_store;
    logic [15:0] items[];
    bit [3:0] pieces[$];
    int counts[string];
    bit [7:0] flags;
  endclass
  bin_store view=new;
  function automatic void show();
    $display("T|out %0d %h %h %0d %0d %h",view.items.size(),view.items[1],view.pieces[0],view.counts.num(),view.counts["tea"],view.flags);
  endfunction
endinterface
class application;
  virtual rack_bus path;
  function void work();
    path.view.items=new[2];
    path.view.pieces.push_back(0);
    path.view.items[1]=16'ha53b;
    path.view.pieces[0]=4'h6;
    path.view.counts["tea"]=7;
    path.view.flags[4]=1;
  endfunction
endclass
module top;
  rack_bus port();
  initial begin
    application a=new;
    a.path=port;
    a.work();
    port.show();
    $finish;
  end
endmodule
"#;
    for name in ["path", "port"] {
        let result = simulate(&src.replace("path", name), 100).unwrap();
        let lines: Vec<_> = result
            .output
            .iter()
            .map(|line| line.message.trim())
            .collect();
        assert_eq!(lines, ["T|out 2 a53b 6 1 7 10"], "{name}");
    }
}
