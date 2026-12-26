//! §7.2.2, §7.10: value copies preserve collection members below indexed records.

#[test]
fn nested_record_queues_survive_copy_and_deletion() {
    let src = r#"
module top;
  typedef struct { string name; int n; int children[$]; } sample_t;
  typedef sample_t stamps_t[$];
  typedef struct { string name; int tag; stamps_t stamps, unused; } group_t;
  typedef group_t output_t[$];
  class book;
    typedef struct { int id; group_t entries; } table_t;
    table_t inventory[longint unsigned];
    function void record(longint unsigned slot);
      table_t base;
      sample_t s;
      base.entries.tag=slot;
      inventory[slot]=base;
      if(slot==4) begin
        s.n=27;
        inventory[slot].entries.stamps.push_back(s);
      end
      if(slot==4)$display("T|stored %0d",inventory[slot].entries.stamps[0].n);
      $display("T|init %0d %0d",slot,inventory[slot].entries.stamps.size());
    endfunction
    function void finish_rows(ref output_t out);
      foreach(inventory[k]) begin
        group_t item=inventory[k].entries;
        $display("T|copy %0d %0d %0d %0d",k,inventory[k].entries.stamps.size(),item.tag,item.stamps.size());
        if(k==4)$display("T|seen %0d %0d",inventory[k].entries.stamps[0].n,item.stamps[0].n);
        out.push_back(item);
        $display("T|added %0d %0d",out[0].stamps.size(),out[0].stamps[0].n);
      end
      inventory.delete();
    endfunction
  endclass
  book h=new;
  output_t result;
  initial begin
    h.record(4); h.record(8);
    h.finish_rows(result);
    $display("T|done %0d %0d %0d %0d",result.size(),result[0].stamps.size(),result[0].stamps[0].n,result[1].stamps.size());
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
            "T|stored 27",
            "T|init 4 1",
            "T|init 8 0",
            "T|copy 4 1 4 1",
            "T|seen 27 27",
            "T|added 1 27",
            "T|copy 8 0 8 0",
            "T|added 1 27",
            "T|done 2 1 27 0"
        ]
    );
}
