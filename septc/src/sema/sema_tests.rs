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
        Sema::new().annotate(&mut ast)
    }

    /// tests valid declarations and identifiers.
    #[test]
    fn annotates_valid_declaration_and_identifier() {
        let symbols = analyze("var x: int = 10; log x;").unwrap();

        assert_eq!(symbols.len(), 2);
        assert_eq!(symbols[1].ty, Type::Integer);
        assert!(!symbols[1].constant);
    }

    /// analyzes source and returns diagnostics.
    fn analyze_error(source: &str) -> Vec<Diagnostic> {
        analyze(source).unwrap_err()
    }

    /// tests unknown-symbol diagnostics.
    #[test]
    fn reports_unknown_symbol() {
        let diagnostics = analyze_error("log missing;");
        assert_eq!(diagnostics.len(), 1);
    }

    /// tests type annotation mismatch diagnostics.
    #[test]
    fn reports_type_annotation_mismatch() {
        let diagnostics = analyze_error("var x: int = true;");
        assert_eq!(diagnostics.len(), 1);
    }

    /// tests immutable mutation diagnostics.
    #[test]
    fn reports_mutating_immutable_symbol() {
        let diagnostics = analyze_error("con x: int = 1; x = 2;");
        assert_eq!(diagnostics.len(), 1);
    }

    /// tests constant division by zero diagnostics.
    #[test]
    fn reports_constant_division_by_zero() {
        let diagnostics = analyze_error("log 10 / 0;");
        assert_eq!(diagnostics.len(), 1);
    }

    /// tests non-boolean condition diagnostics.
    #[test]
    fn reports_non_boolean_condition() {
        let diagnostics = analyze_error("if 1 { log 2; }");
        assert_eq!(diagnostics.len(), 1);
    }

    /// tests boolean logic and comparison expressions.
    #[test]
    fn accepts_boolean_logic_and_comparison() {
        let symbols = analyze("var x: bool = true && false; var y: bool = 3 < 4;").unwrap();
        assert_eq!(symbols.len(), 3);
        assert_eq!(symbols[1].ty, Type::Boolean);
        assert_eq!(symbols[2].ty, Type::Boolean);
    }

    #[test]
    fn infers_fixed_array_and_subscript_types() {
        let symbols = analyze("var values: int[1 + 2] = [10, 20, 30]; var value = values[1];")
            .unwrap();

        assert_eq!(
            symbols[1].ty,
            Type::Array {
                ty: Box::new(Type::Integer),
                lens: vec![Some(3)],
            }
        );
        assert_eq!(symbols[2].ty, Type::Integer);
    }

    #[test]
    fn rejects_array_length_mismatch_and_non_integer_index() {
        assert_eq!(analyze_error("var values: int[2] = [1, 2, 3];").len(), 1);
        assert_eq!(
            analyze_error("var values = [1, 2]; log values[true];").len(),
            1
        );
    }
}
