use std::{env, process};
const K: f64 = 1.380_649e-23;

fn midpoint_ps(kohm: f64, ff: f64) -> f64 { 2.0_f64.ln() * kohm * ff }
fn zero_defect_probability(density: f64, area: f64) -> f64 { (-density * area).exp() }
fn shifts(bits: &[u8]) -> Vec<u8> {
    let mut reg = 0;
    bits.iter().map(|bit| { reg = ((reg << 1) | bit) & 15; reg }).collect()
}
fn translate([x0, y0, x1, y1]: [i32; 4], dx: i32, dy: i32) -> [i32; 4] {
    [x0+dx, y0+dy, x1+dx, y1+dy]
}
fn intersects(a: [i32; 4], b: [i32; 4]) -> bool {
    a[0].max(b[0]) < a[2].min(b[2]) && a[1].max(b[1]) < a[3].min(b[3])
}
fn add4(a: u8, b: u8) -> (u8, u8, u8) {
    let total = a+b;
    let result = total & 15;
    (result, u8::from(total > 15), u8::from(!(a ^ b) & (a ^ result) & 8 != 0))
}
fn controller(events: &[bool]) -> Vec<&'static str> {
    let names = ["fetch", "read", "compute", "write"];
    let mut state = 0;
    events.iter().map(|&ready| {
        let event = names[state];
        if state != 0 || ready { state = (state + 1) % 4; }
        event
    }).collect()
}
fn c_element(a: u8, b: u8, q: u8) -> u8 { if a==b { a } else { q } }
fn dot(a: &[i32], b: &[i32]) -> i32 {
    assert_eq!(a.len(),b.len());
    a.iter().zip(b).map(|(x,y)|x*y).sum()
}
fn tests() {
    assert!((midpoint_ps(2., 50.)-69.314_718_055_994_53).abs()<1e-9);
    assert_eq!(zero_defect_probability(0.,1.),1.);
    assert!(zero_defect_probability(0.2,1.)<zero_defect_probability(0.2,0.5));
    assert_eq!(shifts(&[1,0,1,1,0]),[1,2,5,11,6]);
    assert!(intersects([0,0,4,2],[3,0,7,2]));
    assert!(!intersects([0,0,4,2],[4,0,8,2]));
    for a in 0..16 {
        for b in 0..16 {
            let sa = a as i8 - if a >= 8 {16} else {0};
            let sb = b as i8 - if b >= 8 {16} else {0};
            assert_eq!(add4(a,b),((a+b)%16,(a+b)/16,u8::from(!(-8..=7).contains(&(sa+sb)))));
        }
    }
    assert_eq!(controller(&[false,true,false,false,false]),["fetch","fetch","read","compute","write"]);
    for a in 0..2 { for b in 0..2 { for q in 0..2 {
        assert_eq!(c_element(a,b,q),(a & b) | ((a | b) & q));
    } } }
    assert_eq!(dot(&[1,2,3],&[4,5,6]),32);
    assert_eq!(K*600.*2.0_f64.ln(),2.0*(K*300.*2.0_f64.ln()));
}
fn rows() -> Vec<String> {
    let rect=[0,0,4,2];
    let (y,carry,ov)=add4(7,1);
    vec![
        format!("1 midpoint_ps={:.2}",midpoint_ps(2.,50.)),
        format!("2 yield={:.4}",zero_defect_probability(0.2,1.)),
        format!("3 shifted={}",shifts(&[1,0,1,1]).iter().map(|x|format!("{x:04b}")).collect::<Vec<_>>().join(",")),
        format!("4 overlap={} touch={}",u8::from(intersects(rect,translate(rect,3,0))),u8::from(intersects(rect,translate(rect,4,0)))),
        format!("5 result={y} carry={carry} overflow={ov}"),
        format!("6 trace={}",controller(&[false,true,false,false,false]).join(",")),
        format!("7 setup_slack_ps={} hold_state={}",1000-70-700-80,c_element(0,1,1)),
        format!("8 dot={}",dot(&[1,2,3],&[4,5,6])),
        format!("9 erasure_j_per_bit={:.6e}",K*300.*2.0_f64.ln()),
    ]
}
fn main() {
    tests();
    let rows=rows();
    let args: Vec<_>=env::args().skip(1).collect();
    if args.is_empty() {
        for line in rows {println!("{line}");}
    } else if let [case]=args.as_slice() {
        if let Ok(ch @ 1..=9)=case.parse::<usize>() {println!("{}",rows[ch-1]); return;}
        eprintln!("usage: vlsi [chapter 1–9]");
        process::exit(2);
    } else {
        eprintln!("usage: vlsi [chapter 1–9]");
        process::exit(2);
    }
}
