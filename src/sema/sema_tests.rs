//! tests for semantic analysis and diagnostics.

#[cfg(test)]
mod tests {
    use crate::Diagnostic;
    use crate::parse::parser::Parser;
    use crate::sema::analysis::Sema;
    use crate::sema::sema_type::Type;
    use crate::sema::symbol::Symbol;

    /// analyzes source and returns symbols or diagnostics.
    fn analyze(source: &str) -> Result<Vec<Symbol>, Vec<Diagnostic>> {
        let mut parser = Parser::new(source, "test.sept");
        let mut ast = parser.parse().expect("source should parse");
        Sema::new().annotate(&mut ast).map(|symbols| {
            symbols
                .into_iter()
                .filter(|symbol| !matches!(&symbol.ty, Type::Function { .. }))
                .collect()
        })
    }

    /// analyzes source and expects errors
    fn analyze_error(source: &str) -> Vec<Diagnostic> {
        analyze(source).unwrap_err()
    }

    #[test]
    fn annotates_valid_declaration_and_identifier() {
        let symbols = analyze("fn main() { var x: int = 10; log x; }").unwrap();

        assert_eq!(symbols.len(), 1);
        assert_eq!(symbols[0].ty, Type::Integer);
        assert!(!symbols[0].constant);
    }

    #[test]
    fn reports_unknown_symbol() {
        let diagnostics = analyze_error("fn main() { log missing; }");
        assert_eq!(diagnostics.len(), 1);
    }

    #[test]
    fn reports_type_annotation_mismatch() {
        let diagnostics = analyze_error("fn main() { var x: int = true; }");
        assert_eq!(diagnostics.len(), 1);
    }

    #[test]
    fn reports_mutating_immutable_symbol() {
        let diagnostics = analyze_error("fn main() { con x: int = 1; x = 2; }");
        assert_eq!(diagnostics.len(), 1);
    }

    #[test]
    fn reports_constant_division_by_zero() {
        let diagnostics = analyze_error("fn main() { log 10 / 0; }");
        assert_eq!(diagnostics.len(), 1);
    }

    #[test]
    fn reports_non_boolean_condition() {
        let diagnostics = analyze_error("fn main() { if 1 { log 2;  } }");
        assert_eq!(diagnostics.len(), 1);
    }

    /// tests boolean logic and comparison expressions.
    #[test]
    fn accepts_boolean_logic_and_comparison() {
        let symbols =
            analyze("fn main() { var x: bool = true && false; var y: bool = 3 < 4; }").unwrap();
        assert_eq!(symbols.len(), 2);
        assert_eq!(symbols[0].ty, Type::Boolean);
        assert_eq!(symbols[1].ty, Type::Boolean);
    }

    #[test]
    fn infers_fixed_array_and_subscript_types() {
        let symbols =
            analyze("fn main() { var values: int[1 + 2] = [10, 20, 30]; var value = values[1]; }")
                .unwrap();

        assert_eq!(
            symbols[0].ty,
            Type::Array {
                ty: Box::new(Type::Integer),
                lens: vec![Some(3)],
            }
        );
        assert_eq!(symbols[1].ty, Type::Integer);
    }

    #[test]
    fn rejects_array_length_mismatch_and_non_integer_index() {
        assert_eq!(
            analyze_error("fn main() { var values: int[2] = [1, 2, 3]; }").len(),
            1
        );
        assert_eq!(
            analyze_error("fn main() { var values = [1, 2]; log values[true]; }").len(),
            1
        );
    }

    #[test]
    fn analyze_array_subscript_assignment() {
        let symbols =
            analyze("fn main() { var values = [1, 2, 3, 4]; log values[3] = 5; }").unwrap();
        assert_eq!(symbols.len(), 1);
    }

    #[test]
    fn rejects_array_subscript_assignment_type_mismatch() {
        assert_eq!(
            analyze_error("fn main() { var values = [1]; values[0] = 1.1; }").len(),
            1
        );
    }
}
