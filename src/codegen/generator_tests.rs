#[cfg(test)]
mod tests {
    use inkwell::context::Context;

    use crate::{codegen::generator::CodeGenerator, parse::parser::Parser, sema::analysis::Sema};

    fn generate(source: &str) -> String {
        let mut parser = Parser::new(source, "test.sept");
        let mut ast = parser.parse().expect("source should parse");
        let mut sema = Sema::new();
        let symbols = sema
            .annotate(&mut ast)
            .expect("source should pass semantic analysis");
        let context = Context::create();
        let mut codegen = CodeGenerator::new(&context, "test.sept");
        codegen
            .generate_code(&ast, &symbols)
            .expect("IR should generate");
        codegen.verify().expect("IR should verify");
        codegen.to_string()
    }

    #[test]
    fn generates_variables_and_arithmetic() {
        let ir = generate("fn main() { var x: int = 10; x = x + 5; log x; }");
        assert!(ir.contains("define void @main"));
        assert!(ir.contains("add"));
        assert!(ir.contains("@printf"));
    }

    #[test]
    fn generates_control_flow_and_functions() {
        let ir = generate(
            "fn add(a: int, b: int) -> int { return a + b; } fn main() { var x: bool = true; if x { log add(1, 2); } while false { log 0; } }",
        );
        assert!(ir.contains("define i32 @\"add$\""));
        assert!(ir.contains("br i1"));
    }

    #[test]
    fn generates_nested_conditionals_in_loops() {
        let ir = generate(
            "fn collatz(n: int) -> int { var x = n; while x != 1 { if x / 2 * 2 == x { x = x / 2; } else { x = (3 * x) + 1; } } return x; }",
        );
        assert!(ir.contains("while_cond"));
        assert!(ir.contains("if_merge"));
        assert!(ir.contains("ret i32"));
    }

    #[test]
    fn generates_strings_and_floats() {
        let ir =
            generate("fn main() { var s: string = \"hello\"; var f: float = 1.25; log s; log f; }");
        assert!(ir.contains("@printf"));
        assert!(ir.contains(".septstr"));
    }

    #[test]
    fn generates_real_string_newlines() {
        let ir = generate(r#"fn main() { log "hello\nworld"; }"#);

        assert!(ir.contains(r#"c"hello\0Aworld\00""#));
        assert!(ir.contains(r#"c"%s\0A\00""#));
    }

    #[test]
    fn generates_fixed_array_literal_and_subscript_load() {
        let ir = generate("fn main() { var values = [10, 20, 30]; log values[1]; }");

        assert!(ir.contains("[3 x i32]"));
        assert!(ir.contains("getelementptr [3 x i32]"));
        assert!(ir.contains("load i32"));
    }

    #[test]
    fn generates_nested_array_literals_and_chained_subscripts() {
        let ir = generate("fn main() { var values = [[1, 2], [3, 4]]; log values[1][0]; }");

        assert!(ir.contains("[2 x [2 x i32]]"));
        assert!(ir.contains("getelementptr [2 x [2 x i32]]"));
        assert!(ir.contains("getelementptr [2 x i32]"));
    }

    #[test]
    fn generates_panic_checks_for_division_and_array_bounds() {
        let ir = generate(
            "fn divide(value: int) -> int { return 10 / value; } fn divide_float(value: float) -> float { return 10.0 / value; } fn lookup(index: int) -> int { var values = [1, 2]; return values[index]; }",
        );

        assert!(ir.contains("sept.panic_div_by_zero"));
        assert!(ir.contains("sept.panic_out_of_bounds"));
        assert!(ir.contains("call void @sept.panic_div_by_zero()"));
        assert!(ir.contains("call void @sept.panic_out_of_bounds()"));
        assert!(ir.contains("icmp eq i32"));
        assert!(ir.contains("icmp ult i32"));
        assert!(ir.contains("fcmp oeq double"));
        assert!(ir.contains("@abort"));
    }
}
