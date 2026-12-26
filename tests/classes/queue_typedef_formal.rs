//! §6.18, §13.5.2: a queue dimension declared on a typedef also applies to a ref formal.

#[test]
fn queue_typedef_of_structs_aliases_the_callers_members() {
    let src = r#"
package p;
  typedef struct { string id; int v; } entry;
  typedef entry entries[$];
  typedef struct { bit flag; int n; } rec;
  typedef struct { rec r; entries a,b; } frame;
  class Writer;
    function void put(const ref rec r, ref entries q, ref entries other);
      entry e;
      e.id="k"; e.v=r.n;
      q.delete();
      if (r.flag) begin
        q.push_back(e);
        other.push_back(e);
        e.v++;
        q.push_back(e);
      end
      $display("T|inside %0d %0d %0d %0d",r.flag,r.n,q.size(),other.size());
    endfunction
  endclass
  class Reader;
    Writer w = new;
    task run();
      for(int k=0;k<4;k++) begin
        frame f;
        f.r.flag=k[0];
        f.r.n=20+k;
        w.put(f.r,f.a,f.b);
        $display("T|outside %0d %0d %0d",k,f.a.size(),f.b.size());
        foreach(f.a[i]) $display("T|a %0d %s %0d",i,f.a[i].id,f.a[i].v);
        foreach(f.b[i]) $display("T|b %0d %s %0d",i,f.b[i].id,f.b[i].v);
        #1;
      end
    endtask
  endclass
endpackage
module top;
  import p::*;
  Reader r=new;
  initial begin
    r.run();
    $finish;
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
            "T|inside 0 20 0 0",
            "T|outside 0 0 0",
            "T|inside 1 21 2 1",
            "T|outside 1 2 1",
            "T|a 0 k 21",
            "T|a 1 k 22",
            "T|b 0 k 21",
            "T|inside 0 22 0 0",
            "T|outside 2 0 0",
            "T|inside 1 23 2 1",
            "T|outside 3 2 1",
            "T|a 0 k 23",
            "T|a 1 k 24",
            "T|b 0 k 23"
        ]
    );
}
