//! §6.6, §7.2.1, §7.4, §27.5. Hierarchical selects on a generated
//! net use the packed field layout and the declared index order.

#[test]
fn wire_fields_and_array_elements_in_generate_scopes() {
    let source = r#"
typedef struct packed { logic [6:0] shade; logic done; } tile_t;

module top;
  if (1) begin : bank
    wire tile_t sample = 8'h9d;
    wire [1:2][3:0] colors = 8'h7a;
    wire tile_t chips [3:2];
    assign chips[3] = 8'h84;
    assign chips[2] = 8'h7d;
  end
  for (genvar i=0; i<2; i++) begin : side
    wire tile_t sample = i ? 8'hb5 : 8'h3e;
  end
  initial begin
    #1;
    $display("T|single %h %h %b", bank.sample, bank.sample.shade, bank.sample.done);
    $display("T|grid %h %h", bank.colors[1], bank.colors[2]);
    $display("T|row %h %h %b", bank.chips[3], bank.chips[2].shade, bank.chips[2].done);
    $display("T|left %h %h %b", side[0].sample, side[0].sample.shade, side[0].sample.done);
    $display("T|right %h %h %b", side[1].sample, side[1].sample.shade, side[1].sample.done);
    $finish;
  end
endmodule
"#;
    let sim = xezim::simulate(source, 100).expect("simulation");
    let lines: Vec<_> = sim.output.iter().map(|line| line.message.trim()).collect();
    assert_eq!(
        lines,
        [
            "T|single 9d 4e 1",
            "T|grid 7 a",
            "T|row 84 3e 1",
            "T|left 3e 1f 0",
            "T|right b5 5a 1",
        ]
    );
}
