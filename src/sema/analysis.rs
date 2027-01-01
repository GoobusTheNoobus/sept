//! core semantic analysis state and ast dispatch.

use crate::sema::sema_type::Type;
use crate::sema::symbol::{ScopeStack, Symbol};
use std::collections::HashMap;

use crate::{
    ast::{ASTKind, ASTNode, program::ASTProgram},
    diagnostic::Diagnostic,
};

#[derive(Default)]
pub struct Sema {
    pub(super) diagnostics: Vec<Diagnostic>,
    pub(super) scopes: ScopeStack,
    pub(super) symbols: Vec<Symbol>,
    types: HashMap<String, Type>,
}

impl Sema {
    /// creates a semantic analyzer with built-in types and scopes.
    pub fn new() -> Self {
        let scopes = ScopeStack::new();
        let symbols: Vec<Symbol> = vec![];

        Self {
            diagnostics: Vec::new(),
            scopes,
            symbols,
            types: HashMap::from([
                ("int".to_string(), Type::Integer),
                ("float".to_string(), Type::Float),
                ("bool".to_string(), Type::Boolean),
                ("string".to_string(), Type::String),
                ("void".to_string(), Type::VoidType),
            ]),
        }
    }

    /// reports a semantic error at a source range.
    pub(super) fn report_error(
        &mut self,
        message: impl Into<String>,
        filename: &str,
        start: usize,
        end: usize,
    ) {
        self.diagnostics
            .push(Diagnostic::new(message.into(), filename, start, end));
    }

    /// resolves a built-in type name.
    pub(super) fn lookup_ty(&self, name: &str) -> Option<Type> {
        self.types.get(name).cloned()
    }

    /// annotates the ast with resolved types and reports semantic errors.
    pub fn annotate(&mut self, program: &mut ASTProgram) -> Result<Vec<Symbol>, Vec<Diagnostic>> {
        for node in &mut program.nodes {
            self.annotate_node(node, &program.filename);
        }

        if self
            .symbols
            .iter()
            .find(|x| {
                x.name == "main"
                    && x.global
                    && x.ty
                        == Type::Function {
                            return_ty: Box::new(Type::Integer),
                            param_types: vec![],
                        }
            })
            .is_none()
        {
            self.diagnostics.push(Diagnostic::new(
                "missing entry point function `main` which must be of type 'int' and take no parameters".to_string(),
                &program.filename,
                program.nodes.last().unwrap().end,
                program.nodes.last().unwrap().end,
            ));
        }

        if self.diagnostics.is_empty() {
            Ok(self.symbols.clone())
        } else {
            Err(std::mem::take(&mut self.diagnostics))
        }
    }

    /// dispatches semantic annotation for one ast node.
    pub(super) fn annotate_node(&mut self, node: &mut ASTNode, filename: &str) {
        let mut kind = std::mem::replace(&mut node.kind, ASTKind::Error);

        match &mut kind {
            ASTKind::Integer { .. } => self.annotate_integer(node),
            ASTKind::Float { .. } => self.annotate_float(node),
            ASTKind::Boolean { .. } => self.annotate_boolean(node),
            ASTKind::String { .. } => self.annotate_string(node),
            ASTKind::ArrayLiteral { elements } => {
                self.annotate_array_literal(node, elements, filename)
            }
            ASTKind::SubscriptExpression { expr, index } => {
                self.annotate_subscript(node, expr, index, filename)
            }
            ASTKind::TypeName { .. } => {}
            ASTKind::Identifier { name, symbol_idx } => {
                self.annotate_identifier(node, name, symbol_idx, filename)
            }
            ASTKind::BinaryExpression { lhs, rhs, op } => {
                self.annotate_binary_expression(node, lhs, rhs, op, filename)
            }
            ASTKind::Block { nodes } => self.annotate_block(nodes, filename),
            ASTKind::LogStatement { expr } => self.annotate_log_statement(expr, filename),
            ASTKind::Conditional {
                condition,
                if_block,
                else_block,
            } => self.annotate_conditional(condition, if_block, else_block, filename),
            ASTKind::WhileLoop { condition, block } => {
                self.annotate_while_loop(condition, block, filename)
            }
            ASTKind::UnaryExpression { expr, op } => {
                self.annotate_unary_expression(node, expr, op, filename)
            }
            ASTKind::VarDeclarationStatement {
                var,
                annotated_type,
                expr,
                constant,
            } => self.annotate_variable_declaration(
                node,
                var,
                annotated_type,
                expr,
                *constant,
                filename,
            ),
            ASTKind::VarAssignmentExpression { var, expr } => {
                self.annotate_variable_assignment(node, var, expr, filename)
            }
            ASTKind::FunctionCall { expr, params } => {
                self.annotate_function_call(node, expr, params, filename)
            }
            ASTKind::FunctionDefinition {
                expr,
                params,
                annotated_type,
                body,
            } => self.annotate_function_definition(
                node,
                expr,
                params,
                annotated_type,
                body,
                filename,
            ),
            ASTKind::ReturnStatement { expr } => {
                self.annotate_return_statement(node, expr, filename)
            }
            unsupported => panic!("unsupported ast kind: {:?}", unsupported),
        }

        node.kind = kind;
    }
}
