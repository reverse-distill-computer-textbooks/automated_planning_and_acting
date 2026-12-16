//! Finite paper-inspection model. State 0 is terminal success.
type Rows = [[u8; 2]; 2];

fn winning(rows: Rows, fair: bool) -> u8 {
    let mut keep = 7;
    loop {
        let mut reach = 1;
        loop {
            let mut next = reach;
            for (i, actions) in rows.iter().enumerate() {
                for &a in actions {
                    if a & !(if fair { keep } else { reach }) == 0 && a & reach != 0 {
                        next |= 1 << (i + 1);
                    }
                }
            }
            if next == reach { break; }
            reach = next;
        }
        if !fair || reach == keep { return reach; }
        keep = reach;
    }
}

fn path(edges: &[Vec<usize>; 3], s: usize, trail: u8, fair: bool) -> bool {
    if s == 0 { return true; }
    let bit = 1 << s;
    if trail & bit != 0 { return false; }
    let mut results = edges[s].iter().map(|&t| path(edges, t, trail | bit, fair));
    if fair { results.any(|x| x) } else { results.all(|x| x) }
}

fn oracle(rows: Rows, start: usize, fair: bool) -> bool {
    for a in 0..2 {
        for b in 0..2 {
            let edges: [Vec<usize>; 3] = [0, rows[0][a], rows[1][b]]
                .map(|mask| (0..3).filter(|i| mask & (1 << i) != 0).collect());
            let mut seen = [false; 3];
            let mut todo = vec![start];
            while let Some(s) = todo.pop() {
                if !seen[s] {
                    seen[s] = true;
                    todo.extend(edges[s].iter().copied());
                }
            }
            if (1..3).any(|s| seen[s] && edges[s].is_empty()) { continue; }
            if if fair {
                (0..3).all(|s| !seen[s] || path(&edges, s, 0, true))
            } else { path(&edges, start, 0, false) } {
                return true;
            }
        }
    }
    false
}

fn check() {
    for table in 0u16..4096 {
        let masks = [0, 3, 6, 9].map(|shift| ((table >> shift) & 7) as u8);
        let rows = [[masks[0], masks[1]], [masks[2], masks[3]]];
        for fair in [false, true] {
            let w = winning(rows, fair);
            for s in 1..3 {
                assert_eq!(w & (1 << s) != 0, oracle(rows, s, fair));
            }
        }
    }
    println!("8192 model/start pairs checked under both semantics");
}

fn main() {
    if std::env::args().any(|arg| arg == "--test") {
        check();
    } else {
        for (name, a, b) in [("Retry", 3, 0), ("Permanent fault", 7, 0), ("Paper fallback", 7, 1)] {
            let rows = [[a, b], [0, 0]];
            println!("{name}: strong={}, fair={}", (winning(rows, false) >> 1) & 1,
                     (winning(rows, true) >> 1) & 1);
        }
    }
}

#[test]
fn exhaustive() { check(); }
