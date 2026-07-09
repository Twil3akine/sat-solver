use std::io::{self, Read};
use std::time::Instant;

#[derive(Debug)]
struct SatProblem {
    n_vars: usize,
    n_clauses: usize,
    clauses: Vec<Vec<i32>>,
}
impl SatProblem {
    fn parse_dimacs(input: &str) -> Self {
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
                let clause: Vec<i32> = Self::parse_clause(line);

                clauses.push(clause);
            }
        }

        assert_eq!(clauses.len(), n_clauses);

        Self {
            n_vars,
            n_clauses,
            clauses,
        }
    }

    fn parse_clause(line: &str) -> Vec<i32> {
        let mut clause: Vec<i32> = Vec::new();

        for x in line.split_whitespace() {
            let lit: i32 = x.parse().unwrap();

            if lit == 0 {
                break;
            }

            clause.push(lit);
        }

        clause
    }

    fn eval_lit(lit: i32, mask: usize) -> bool {
        let var: usize = lit.abs() as usize;
        let bit: usize = var - 1;

        let value = ((mask >> bit) & 1) == 1;

        if lit > 0 { value } else { !value }
    }

    fn eval_clause(clause: &[i32], mask: usize) -> bool {
        clause.iter().any(|&lit| Self::eval_lit(lit, mask))
    }

    fn eval_formula(&self, mask: usize) -> bool {
        self.clauses
            .iter()
            .all(|clause| Self::eval_clause(clause, mask))
    }

    fn eval_formula_with_trace(&self, mask: usize) -> bool {
        for (i, clause) in self.clauses.iter().enumerate() {
            let ok = Self::eval_clause(clause, mask);

            eprintln!("clause {} {:?} => {}", i + 1, clause, ok);

            if !ok {
                return false;
            }
        }

        true
    }

    fn solve(&self, trace: bool) -> Option<usize> {
        for mask in 0..(1 << self.n_vars) {
            if trace {
                eprintln!("try mask = {mask:b}");
                eprintln!("{}", assignment_string(mask, self.n_vars));
            }

            let ok = if trace {
                self.eval_formula_with_trace(mask)
            } else {
                self.eval_formula(mask)
            };

            if trace {
                eprintln!("result = {ok}");
                eprintln!("---");
            }

            if ok {
                return Some(mask);
            }
        }

        None
    }
}

fn assignment_string(mask: usize, n_vars: usize) -> String {
    let mut s: String = String::new();

    for i in 0..n_vars {
        let value: bool = ((mask >> i) & 1) == 1;
        s.push_str(&format!("x{} = {}\n", i + 1, value));
    }

    s
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let start = Instant::now();

    let problem = SatProblem::parse_dimacs(&input);

    let elapsed = start.elapsed();

    println!("vars = {}", problem.n_vars);
    println!("clauses = {}", problem.n_clauses);
    println!("{:?}", problem.clauses);
    eprintln!("---");

    match problem.solve(true) {
        Some(mask) => {
            println!("\nSAT");

            for i in 0..problem.n_vars {
                let value = ((mask >> i) & 1) == 1;
                println!("x{} = {}", i + 1, value);
            }
        }
        None => {
            println!("\nUNSAT");
        }
    }

    eprintln!("elapsed: {:.3} ms", elapsed.as_secs_f64() * 1000.0);
}
