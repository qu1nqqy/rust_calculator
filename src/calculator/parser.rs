use std::env;

pub fn parse_args() -> (f64, String, f64) {
    let args: Vec<String> = env::args().collect();

    if args.len() != 4 { panic!("Usage: calculator <num1> <op> <num2>"); }

    let a = args[1].parse::<f64>().expect("Invalid number");
    let op = args[2].clone();
    let b = args[3].parse::<f64>().expect("Invalid number");

    return (a, op, b);
}