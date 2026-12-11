use septc::{
    self, evaluate,
    interpreter::{Interpreter, Value},
};

// very basic testing
#[test]
fn test() {
    let tests = [
        // integer tests
        ("integer tests", "1 + 1", Ok(Value::Integer(2))),
        ("integer tests", "1 + 2 * 3", Ok(Value::Integer(7))),
        ("integer tests", "3 / 5", Ok(Value::Integer(0))),
        ("integer tests", "6 * 4", Ok(Value::Integer(24))),
        ("integer tests", "99 / 100 * 4", Ok(Value::Integer(0))),
        ("integer tests", "67 / 0", Err(())),
        // floating tests
        ("floating tests", "1.0 + 1.0", Ok(Value::Float(2.0))),
        ("floating tests", "4.0 * 4.0", Ok(Value::Float(16.0))),
        ("floating tests", "3 / 6.0", Ok(Value::Float(0.5))),
        ("floating tests", "6 / 0.0", Ok(Value::Float(f64::INFINITY))),
        (
            "floating tests",
            "3 * 8 + 12 - 4 / 4 + 0.0",
            Ok(Value::Float(35.0)),
        ),
        // bracket tests
        ("bracket tests", "(1 + 48) * 6", Ok(Value::Integer(49 * 6))),
        ("bracket tests", "1 + (2 * -(3 - 3))", Ok(Value::Integer(1))),
        (
            "bracket tests",
            "3 / (0.0 + 0)",
            Ok(Value::Float(f64::INFINITY)),
        ),
    ];

    println!("testing septc...");

    let mut passed = 0;
    let mut failed = 0;
    let total = tests.len();

    let mut current = 1;

    for test in tests.iter() {
        current += 1;

        let value = evaluate(test.1, "", &mut Interpreter::new());
        match &test.2 {
            Ok(expected) => match value {
                Ok(value) => {
                    if value == *expected {
                        passed += 1;
                        println!(
                            "{:<30} {}",
                            format!("[{}] test #{} -", test.0, current),
                            "\x1b[32mpassed\x1b[0m"
                        );
                    } else {
                        failed += 1;
                        println!(
                            "{:<30} {}",
                            format!("[{}] test #{} -", test.0, current),
                            "\x1b[31mfailed\x1b[0m"
                        );
                        println!("    expected {:#}", expected);
                        println!("    got {:#}", value);
                    }
                }
                Err(_) => {
                    failed += 1;
                    println!(
                        "{:<30} {}",
                        format!("[{}] test #{} -", test.0, current),
                        "\x1b[31mfailed\x1b[0m"
                    );
                    println!("    expected {:#}", expected);
                    println!("    got error");
                }
            },
            Err(_) => match value {
                Ok(value) => {
                    failed += 1;
                    println!(
                        "{:<30} {}",
                        format!("[{}] test #{} -", test.0, current),
                        "\x1b[31mfailed\x1b[0m"
                    );
                    println!("    expected error");
                    println!("    got {:#}", value);
                }
                Err(_) => {
                    passed += 1;
                    println!(
                        "{:<30} {}",
                        format!("[{}] test #{} -", test.0, current),
                        "\x1b[32mpassed\x1b[0m"
                    );
                }
            },
        }
    }

    println!("septc test results ({} total): ", total);
    println!("passed: {:<15}", passed);
    println!("failed: {:<15}", failed);
}
