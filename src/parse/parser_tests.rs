//! tests for parsing sept source into ast programs.

#[cfg(test)]
mod tests {
    use crate::Diagnostic;
    use crate::ast::program::ASTProgram;
    use crate::ast::{ASTKind, TypeNameKind};
    use crate::parse::parser::Parser;
    use crate::parse::token::TokenKind;

    /// parses source text into an ast program.
    fn parse(source: &str) -> Result<ASTProgram, Vec<Diagnostic>> {
        Parser::new(source, "test.sept").parse()
    }

    /// tests annotated variable declarations.
    #[test]
    fn parses_variable_declaration_with_type_annotation() {
        let ast = parse("fn main() { con answer: int = 42; }").unwrap();

        assert_eq!(ast.nodes.len(), 1);
        let ASTKind::FunctionDefinition {
            body: Some(body), ..
        } = &ast.nodes[0].kind
        else {
            panic!("expected function definition");
        };
        let ASTKind::Block { nodes } = &body.kind else {
            panic!("expected function block");
        };
        match &nodes[0].kind {
            ASTKind::VarDeclarationStatement {
                var,
                annotated_type,
                expr,
                constant,
            } => {
                assert!(*constant);
                match &var.kind {
                    ASTKind::Identifier { name, .. } => assert_eq!(name, "answer"),
                    kind => panic!("expected identifier, found {kind:?}"),
                }
                match &annotated_type.as_ref().unwrap().kind {
                    ASTKind::TypeName { kind } => {
                        assert!(*kind == TypeNameKind::Normal("int".to_string()))
                    }
                    kind => panic!("expected type name, found {kind:?}"),
                }
                match &expr.kind {
                    ASTKind::Integer { value } => assert_eq!(*value, 42),
                    kind => panic!("expected integer, found {kind:?}"),
                }
            }
            kind => panic!("expected variable declaration, found {kind:?}"),
        }
    }

    /// tests assignment expressions.
    #[test]
    fn parses_assignment_expression() {
        let ast = parse("fn foo() { x = y + 2; }").unwrap();

        assert_eq!(ast.nodes.len(), 1);
        let ASTKind::FunctionDefinition {
            body: Some(body), ..
        } = &ast.nodes[0].kind
        else {
            panic!("expected function definition");
        };
        let ASTKind::Block { nodes } = &body.kind else {
            panic!("expected function block");
        };
        match &nodes[0].kind {
            ASTKind::VarAssignmentExpression { var, expr } => {
                match &var.kind {
                    ASTKind::Identifier { name, .. } => assert_eq!(name, "x"),
                    kind => panic!("expected identifier, found {kind:?}"),
                }
                assert!(matches!(expr.kind, ASTKind::BinaryExpression { .. }));
            }
            kind => panic!("expected assignment, found {kind:?}"),
        }
    }

    /// tests expression precedence.
    #[test]
    fn parses_expression_precedence() {
        let ast = parse("fn main() { 1 + 2 * 3; }").unwrap();

        let ASTKind::FunctionDefinition {
            body: Some(body), ..
        } = &ast.nodes[0].kind
        else {
            panic!("expected function definition");
        };
        let ASTKind::Block { nodes } = &body.kind else {
            panic!("expected function block");
        };
        match &nodes[0].kind {
            ASTKind::BinaryExpression { lhs, rhs, op } => {
                assert_eq!(*op, TokenKind::Plus);
                assert!(matches!(lhs.kind, ASTKind::Integer { value: 1 }));
                assert!(matches!(
                    rhs.kind,
                    ASTKind::BinaryExpression {
                        op: TokenKind::Star,
                        ..
                    }
                ));
            }
            kind => panic!("expected binary expression, found {kind:?}"),
        }
    }

    /// top-level expressions are not statements and are rejected.
    #[test]
    fn reports_expression_at_top_level() {
        let diagnostics = parse("1 + 2 * 3;").unwrap_err();
        assert_eq!(diagnostics.len(), 1);
    }

    /// tests conditional statements and blocks.
    #[test]
    fn parses_if_else_and_block() {
        let ast = parse("fn foo() { if true { log 1; } else { log 2; } }").unwrap();

        let ASTKind::FunctionDefinition {
            body: Some(body), ..
        } = &ast.nodes[0].kind
        else {
            panic!("expected function definition");
        };
        let ASTKind::Block { nodes } = &body.kind else {
            panic!("expected function block");
        };
        match &nodes[0].kind {
            ASTKind::Conditional {
                condition,
                if_block,
                else_block,
            } => {
                assert!(matches!(condition.kind, ASTKind::Boolean { value: true }));
                assert!(matches!(if_block.kind, ASTKind::Block { .. }));
                assert!(matches!(
                    else_block.as_deref().unwrap().kind,
                    ASTKind::Block { .. }
                ));
            }
            kind => panic!("expected conditional, found {kind:?}"),
        }
    }

    /// tests function-call parameter parsing.
    #[test]
    fn parses_function_call_parameters() {
        let ast = parse("fn main() { println(\"hello\", 3); }").unwrap();

        let ASTKind::FunctionDefinition {
            body: Some(body), ..
        } = &ast.nodes[0].kind
        else {
            panic!("expected function definition");
        };
        let ASTKind::Block { nodes } = &body.kind else {
            panic!("expected function block");
        };
        match &nodes[0].kind {
            ASTKind::FunctionCall { expr, params } => {
                assert!(matches!(expr.kind, ASTKind::Identifier { .. }));
                assert_eq!(params.len(), 2);
                assert!(matches!(params[0].kind, ASTKind::String { .. }));
                assert!(matches!(params[1].kind, ASTKind::Integer { .. }));
            }
            kind => panic!("expected function call, found {kind:?}"),
        }
    }

    /// tests missing-semicolon diagnostics.
    #[test]
    fn reports_missing_semicolon() {
        let diagnostics = parse("fn main() { var x = 1 }").unwrap_err();
        assert!(!diagnostics.is_empty());
    }
}
