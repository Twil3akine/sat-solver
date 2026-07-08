use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut n_vars: usize = 0;
    let mut n_clauses: usize = 0;
    let mut clauses: Vec<Vec<i32>> = Vec::new();

    for line in input.lines() {
        let line = line.trim();

        // 今の行が『空』or 『c から始まる』なら飛ばす
        if line.is_empty() || line.starts_with('c') {
            continue;
        }

        // p cnf 変数数 節数
        if line.starts_with('p') {
            let parts: Vec<&str> = line.split_whitespace().collect();

            assert_eq!(parts[0], "p");
            assert_eq!(parts[1], "cnf");

            n_vars = parts[2].parse().unwrap();
            n_clauses = parts[3].parse().unwrap();
        } else {
            let mut clause: Vec<i32> = Vec::new();

            for x in line.split_whitespace() {
                let lit: i32 = x.parse().unwrap();

                if lit == 0 {
                    break;
                }

                clause.push(lit);
            }

            clauses.push(clause);
        }
    }

    assert_eq!(clauses.len(), n_clauses);

    println!("vars = {n_vars}");
    println!("clauses = {n_clauses}");
    println!("{clauses:?}");
}
