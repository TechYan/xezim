//! IEEE 1800-2017 §6.22.1 / §8.25: declaration identity survives artifact loading.
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new(files: &[(&str, &str)]) -> Self {
        let path = std::env::temp_dir().join(format!(
            "xezim-type-identity-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        for (name, source) in files {
            std::fs::write(path.join(name), source).unwrap();
        }
        Self(path)
    }
    fn run(&self, args: &[&str]) -> Vec<String> {
        let mut command = Command::new(env!("CARGO_BIN_EXE_xezim"));
        command.args(args).arg("--error-exit").current_dir(&self.0);
        for (name, _) in std::env::vars_os() {
            if name.to_string_lossy().starts_with("XEZIM_") {
                command.env_remove(name);
            }
        }
        let out = command.output().unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.status.success(), "{args:?}\n{text}");
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|line| line.starts_with("T|"))
            .map(str::to_owned)
            .collect()
    }
    fn check_all_paths(&self, files: &[&str], expected: &[&str]) {
        let mut source = vec!["--no-cache", "-s", "top"];
        source.extend_from_slice(files);
        assert_eq!(self.run(&source), expected);
        for _ in 0..2 {
            let mut cached = vec!["--cache-dir", "cache", "-s", "top"];
            cached.extend_from_slice(files);
            assert_eq!(self.run(&cached), expected);
        }
        let mut compile = vec!["--compile", "--no-cache", "-s", "top", "-o", "design.xez"];
        compile.extend_from_slice(files);
        assert!(self.run(&compile).is_empty());
        assert!(Path::new(&self.0.join("design.xez")).is_file());
        assert_eq!(self.run(&["--simulate", "design.xez"]), expected);
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn imported_package_types_share_statics_on_cold_cache_and_artifact_paths() {
    Fixture::new(&[("input.sv", include_str!("package_scoped_type_args.sv"))]).check_all_paths(
        &["input.sv"],
        &[
            "T|enum|1",
            "T|enum_val|1",
            "T|struct|1",
            "T|vec|1",
            "T|class|1",
            "T|pclass|1",
            "T|pclass_other|0",
            "T|q_w|0",
        ],
    );
}

#[test]
fn identical_package_class_bodies_keep_distinct_declaration_identity() {
    let source = r#"
package p; class C; endclass class G#(int N=1); endclass endpackage
package q; class C; endclass class G#(int N=1); endclass endpackage
class db#(type T=int);
  static bit hit;
  static function void put();hit=1;endfunction
  static function bit has();return hit;endfunction
endclass
module top; initial begin
  db#(p::C)::put(); db#(p::G#(3))::put();
  $display("T|classes|%0d|%0d",db#(p::C)::has(),db#(q::C)::has());
  $display("T|generic|%0d|%0d|%0d",db#(p::G#(3))::has(),db#(q::G#(3))::has(),db#(p::G#(4))::has());
end endmodule
"#;
    Fixture::new(&[("input.sv", source)])
        .check_all_paths(&["input.sv"], &["T|classes|1|0", "T|generic|1|0|0"]);
}

#[test]
fn separate_enum_declarations_with_identical_file_offsets_do_not_share_statics() {
    // The enum AST, including byte spans, is identical in the two files.
    // They remain distinct nominal types; only real imported aliases match.
    let package = "package p; typedef enum int { A=0,B=1 } E; endpackage\n";
    let local = "           typedef enum int { A=0,B=1 } E;\n";
    assert_eq!(package.find("enum"), local.find("enum"));
    let top = format!(
        r#"{local}
class db#(type T=int);
 static bit hit;
 static function void put();hit=1;endfunction
 static function bit has();return hit;endfunction
endclass
module top; initial begin
 db#(p::E)::put();
 $display("T|nominal|%0d|%0d",db#(p::E)::has(),db#(E)::has());
end endmodule
"#
    );
    Fixture::new(&[("p.sv", package), ("local.sv", &top)])
        .check_all_paths(&["p.sv", "local.sv"], &["T|nominal|1|0"]);
}

/// §6.8, §7.2.1, §7.5.1, §8.25. A member named through a typedef of a
/// specialization keeps its declared width when a new process reads the
/// design. The unrelated class makes a lookup by bare member name ambiguous.
#[test]
fn specialized_field_of_a_new_page_survives_a_design_round_trip() {
    let source = r#"
package printshop;
  class press #(int W = 3);
    typedef struct packed { logic [W-1:0] tint; logic [7:0] ink; } stamp;
  endclass
  typedef press#(45) mural;
  typedef struct { mural::stamp design_value; int slot; } draft;
  class album;
    typedef struct { mural::stamp art; int number; } page;
    page pages[];
    function void save(const ref draft d);
      int i = d.slot;
      pages[i].number = i;
      pages[i].art = d.design_value;
      $display("T|copy %0d %h %h", $bits(pages[i].art), pages[i].art, pages[i].art.tint);
    endfunction
    function void test();
      draft d;
      pages = new[2];
      $display("T|blank %0d %b", $bits(pages[1].art), $isunknown(pages[1].art));
      pages[1].art = 53'h123456789abcde;
      $display("T|print %0d %h %h %h", $bits(pages[1].art),
               pages[1].art, pages[1].art.tint, pages[1].art.ink);
      d.slot = 0;
      d.design_value = 53'h1acb0076554433;
      save(d);
    endfunction
  endclass
endpackage
class label;
  typedef int stamp;
endclass
module top;
  import printshop::*;
  initial begin
    album a = new;
    a.test();
  end
endmodule
"#;
    Fixture::new(&[("input.sv", source)]).check_all_paths(
        &["input.sv"],
        &[
            "T|blank 53 1",
            "T|print 53 123456789abcde 123456789abc de",
            "T|copy 53 1acb0076554433 1acb00765544",
        ],
    );
}

/// §7.2.1, §7.5, §7.8, §8.25. The local element type refers to a
/// specialization from another package. An interface uses a different
/// specialization under the same unqualified typedef name.
#[test]
fn indexed_packed_members_keep_their_declaring_specialization() {
    let source = r#"
package colors;
  virtual class stripe #(int W = 5);
    typedef struct packed { logic [W-1:0] tint; bit [19:0] mark; } pigment;
  endclass
endpackage
interface pen;
  typedef colors::stripe#(3) dot;
  typedef dot::pigment pigment;
endinterface
package studio;
  import colors::*;
  typedef stripe#(57) band;
  class palette;
    typedef struct { band::pigment patch; int number; } entry;
    entry pages[];
    entry archive[int];
    function void fill();
      pages = new[2];
      pages[1].patch = 77'h1a123456789abcdef012;
      archive[3].patch = 77'h1acb004567890abcdeff;
      $display("T|archive %0d %h %h", $bits(archive[3].patch),
               archive[3].patch, archive[3].patch.tint);
      $display("T|swatch %0d %h %h", $bits(pages[1].patch),
               pages[1].patch, pages[1].patch.tint);
    endfunction
  endclass
endpackage
module top;
  import studio::*;
  initial begin
    palette p = new;
    p.fill();
  end
endmodule
"#;
    Fixture::new(&[("input.sv", source)]).check_all_paths(
        &["input.sv"],
        &[
            "T|archive 77 1acb004567890abcdeff 1acb004567890ab",
            "T|swatch 77 1a123456789abcdef012 1a123456789abcd",
        ],
    );
}
