//! constructors for creating typed AST nodes.

use super::{ASTKind, ASTNode};
use crate::ast::TypeNameKind;
use crate::parse::token::TokenKind;
use crate::sema::sema_type::Type;

impl ASTNode {
    /// creates an ASTNode
    pub fn new(kind: ASTKind, start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind,
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }
}

// instead of using one constructor or regular brace initialization, we instead have a different
// constructor depending on ASTKind
impl ASTKind {
    /// creates an integer AST node kind.
    pub fn int(value: i32) -> Self {
        Self::Integer { value }
    }

    /// creates a floating-point AST node kind.
    pub fn float(value: f64) -> Self {
        Self::Float { value }
    }

    /// creates a string AST node kind.
    pub fn string(value: &str) -> Self {
        Self::String {
            value: value.to_string(),
        }
    }

    /// creates a boolean AST node kind.
    pub fn boolean(value: bool) -> Self {
        Self::Boolean { value }
    }

    /// creates a function call AST node kind.
    pub fn func_call(expr: ASTNode, params: Vec<ASTNode>) -> Self {
        Self::FunctionCall {
            expr: Box::new(expr),
            params,
        }
    }

    /// creates a conditional AST node kind.
    pub fn conditional(condition: ASTNode, if_block: ASTNode, else_block: Option<ASTNode>) -> Self {
        Self::Conditional {
            condition: Box::new(condition),
            if_block: Box::new(if_block),
            else_block: else_block.map(Box::new),
        }
    }

    /// creates a while-loop AST node kind.
    pub fn while_loop(condition: ASTNode, block: ASTNode) -> Self {
        Self::WhileLoop {
            condition: Box::new(condition),
            block: Box::new(block),
        }
    }

    /// creates a binary expression AST node kind.
    pub fn binary(lhs: ASTNode, rhs: ASTNode, op: TokenKind) -> Self {
        Self::BinaryExpression {
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
            op,
        }
    }

    /// creates a unary expression AST node kind.
    pub fn unary(expr: ASTNode, op: TokenKind) -> Self {
        ASTKind::UnaryExpression {
            expr: Box::new(expr),
            op,
        }
    }

    /// creates an identifier AST node kind.
    pub fn identifier(name: &str) -> Self {
        ASTKind::Identifier {
            name: name.to_string(),
            symbol_idx: None,
        }
    }

    /// creates a type-name AST node kind.
    pub fn type_name(kind: TypeNameKind) -> Self {
        Self::TypeName { kind }
    }

    /// creates an array literal AST node kind.
    pub fn array_literal(elements: Vec<ASTNode>) -> Self {
        Self::ArrayLiteral { elements }
    }

    /// creates an array subscript AST node kind.
    pub fn subscript(expr: ASTNode, index: ASTNode) -> Self {
        Self::SubscriptExpression {
            expr: Box::new(expr),
            index: Box::new(index),
        }
    }

    /// creates an empty block AST node kind.
    pub fn block() -> Self {
        Self::Block { nodes: Vec::new() }
    }

    /// creates a variable declaration AST node kind.
    pub fn var_declaration(
        var: ASTNode,
        ty: Option<ASTNode>,
        expr: ASTNode,
        constant: bool,
    ) -> Self {
        Self::VarDeclarationStatement {
            var: Box::new(var),
            annotated_type: ty.map(Box::new),
            expr: Box::new(expr),
            constant,
        }
    }

    /// creates a return statement AST node kind.
    pub fn return_stm(expr: Option<ASTNode>) -> Self {
        Self::ReturnStatement {
            expr: expr.map(Box::new),
        }
    }

    /// creates a variable assignment AST node kind.
    pub fn var_assignment(var: ASTNode, expr: ASTNode) -> Self {
        Self::VarAssignmentExpression {
            var: Box::new(var),
            expr: Box::new(expr),
        }
    }

    /// creates a function definition AST node kind.
    pub fn func_def(
        expr: ASTNode,
        params: Vec<ASTNode>,
        return_ty: Option<ASTNode>,
        body: Option<ASTNode>,
    ) -> Self {
        Self::FunctionDefinition {
            expr: Box::new(expr),
            params,
            annotated_type: return_ty.map(Box::new),
            body: body.map(Box::new),
        }
    }

    /// creates a function parameter AST node kind.
    pub fn func_param(expr: ASTNode, ty: ASTNode) -> Self {
        Self::FunctionDefinitionParam {
            expr: Box::new(expr),
            ty: Box::new(ty),
        }
    }
}
