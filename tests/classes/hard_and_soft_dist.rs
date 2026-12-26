//! §18.5.4, §18.5.14. The inline draw and the soft default have the same support. Use broad intervals to distinguish their weights, including a disabled guard.

#[test]
fn active_hard_weights_take_precedence_over_soft_defaults() {
    let src = r#"
module top;
  class token;
    rand bit chosen;
    int bias=50;
    constraint prefs { soft chosen dist {1 := bias, 0 := 100-bias}; }
  endclass
  class collector;
    int percent;
    function int sample(int n, bit use_setting);
      int count=0;
      token item=new;
      repeat(n) begin
        if (!item.randomize() with {
          if (use_setting) chosen dist {1 := percent, 0 := 100-percent};
        }) return -1;
        count+=item.chosen;
      end
      return count;
    endfunction
  endclass
  initial begin
    collector c=new;
    int low, high, plain;
    c.percent=10;
    low=c.sample(256,1);
    c.percent=90;
    high=c.sample(256,1);
    plain=c.sample(256,0);
    $display("T|weights %0d %0d %0d",low>0 && low<64,high>192 && high<256,
             plain>64 && plain<192);
    c.percent=0;
    $display("T|none %0d",c.sample(32,1));
    c.percent=100;
    $display("T|all %0d",c.sample(32,1));
  end
endmodule
"#;
    let result = xezim::simulate(src, 100).unwrap();
    let lines: Vec<_> = result
        .output
        .iter()
        .map(|line| line.message.trim())
        .collect();
    assert_eq!(lines, ["T|weights 1 1 1", "T|none 0", "T|all 32"]);
}
