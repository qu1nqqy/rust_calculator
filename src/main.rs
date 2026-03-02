mod calculator;
use calculator::parser::parse_args;
use calculator::operations::*;

fn main() {
    let (a, op, b) = parse_args();
    let result = match op.as_str() {
        "+" => add(a, b),
        "-" => subtract(a, b),
        "*" => multiply(a, b),
        "/" => divide(a, b),
        _ => panic!("Unknown operation!"),
    };
    println!("Result: {}", result);
}
