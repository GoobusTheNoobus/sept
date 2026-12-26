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
            .generate_code_for(&ast, &symbols)
            .expect("IR should generate");
        codegen.verify().expect("IR should verify");
        codegen.to_string()
    }

    #[test]
    fn generates_variables_and_arithmetic() {
        let ir = generate("var x: int = 10; x = x + 5; log x;");
        assert!(ir.contains("define i32 @main"));
        assert!(ir.contains("add"));
        assert!(ir.contains("@printf"));
    }

    #[test]
    fn generates_control_flow_and_functions() {
        let ir = generate(
            "func add(a: int, b: int) -> int { return a + b; } var x: bool = true; if x { log add(1, 2); } while false { log 0; }",
        );
        assert!(ir.contains("define i32 @\"add$\""));
        assert!(ir.contains("br i1"));
    }

    #[test]
    fn generates_nested_conditionals_in_loops() {
        let ir = generate(
            "func collatz(n: int) -> int { var x = n; while x != 1 { if x / 2 * 2 == x { x = x / 2; } else { x = (3 * x) + 1; } } return x; }",
        );
        assert!(ir.contains("while_cond"));
        assert!(ir.contains("if_merge"));
        assert!(ir.contains("ret i32"));
    }

    #[test]
    fn generates_strings_and_floats() {
        let ir = generate("var s: string = \"hello\"; var f: float = 1.25; log s; log f;");
        assert!(ir.contains("@printf"));
        assert!(ir.contains(".septstr"));
    }

    #[test]
    fn generates_real_string_newlines() {
        let ir = generate(r#"log "hello\nworld";"#);

        assert!(ir.contains(r#"c"hello\0Aworld\00""#));
        assert!(ir.contains(r#"c"%s\0A\00""#));
    }
}
