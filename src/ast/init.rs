//! constructors for creating typed AST nodes.

use super::{ASTKind, ASTNode};
use crate::ast::TypeNameKind;
use crate::parse::token::TokenKind;
use crate::sema::sema_type::Type;

// instead of using one constructor or regular brace initialization, we instead have a different
// constructor depending on ASTKind

impl ASTNode {
    /// creates an integer AST node.
    pub fn int(value: i32, start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::Integer { value },
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates a floating-point AST node.
    pub fn float(value: f64, start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::Float { value },
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates a string AST node.
    pub fn string(value: &str, start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::String {
                value: value.to_string(),
            },
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates a boolean AST node.
    pub fn boolean(value: bool, start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::Boolean { value },
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates a log statement AST node.
    pub fn log(expr: ASTNode, start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::LogStatement {
                expr: Box::new(expr),
            },
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates a function call AST node.
    pub fn func_call(
        expr: ASTNode,
        params: Vec<ASTNode>,
        start: usize,
        end: usize,
        node_id: usize,
    ) -> Self {
        Self {
            kind: ASTKind::FunctionCall {
                expr: Box::new(expr),
                params: params.into_iter().map(Box::new).collect(),
            },
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates a conditional AST node.
    pub fn conditional(
        condition: ASTNode,
        if_block: ASTNode,
        else_block: Option<ASTNode>,
        start: usize,
        end: usize,
        node_id: usize,
    ) -> Self {
        Self {
            kind: ASTKind::Conditional {
                condition: Box::new(condition),
                if_block: Box::new(if_block),
                else_block: else_block.map(Box::new),
            },
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates a while-loop AST node.
    pub fn while_loop(
        condition: ASTNode,
        block: ASTNode,
        start: usize,
        end: usize,
        node_id: usize,
    ) -> Self {
        Self {
            kind: ASTKind::WhileLoop {
                condition: Box::new(condition),
                block: Box::new(block),
            },
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates a binary expression AST node.
    pub fn binary(
        lhs: ASTNode,
        rhs: ASTNode,
        op: TokenKind,
        start: usize,
        end: usize,
        node_id: usize,
    ) -> Self {
        Self {
            kind: ASTKind::BinaryExpression {
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                op,
            },
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates a unary expression AST node.
    pub fn unary(expr: ASTNode, op: TokenKind, start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::UnaryExpression {
                expr: Box::new(expr),
                op,
            },
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates an identifier AST node.
    pub fn identifier(name: &str, start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::Identifier {
                name: name.to_string(),
                symbol_idx: None,
            },
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates a type-name AST node.
    pub fn type_name(kind: TypeNameKind, start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::TypeName { kind },
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates an array literal AST node.
    pub fn array_literal(elements: Vec<ASTNode>, start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::ArrayLiteral { elements },
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates an array subscript AST node.
    pub fn subscript(
        expr: ASTNode,
        index: ASTNode,
        start: usize,
        end: usize,
        node_id: usize,
    ) -> Self {
        Self {
            kind: ASTKind::SubscriptExpression {
                expr: Box::new(expr),
                index: Box::new(index),
            },
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates an empty block AST node.
    pub fn block(start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::Block { nodes: Vec::new() },
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates a variable declaration AST node.
    pub fn var_declaration(
        var: ASTNode,
        ty: Option<ASTNode>,
        expr: ASTNode,
        constant: bool,
        start: usize,
        end: usize,
        node_id: usize,
    ) -> Self {
        Self {
            kind: ASTKind::VarDeclarationStatement {
                var: Box::new(var),
                annotated_type: ty.map(Box::new),
                expr: Box::new(expr),
                constant,
            },
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates a return statement AST node.
    pub fn return_stm(expr: Option<ASTNode>, start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::ReturnStatement {
                expr: expr.map(Box::new),
            },
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates a variable assignment AST node.
    pub fn var_assignment(
        var: ASTNode,
        expr: ASTNode,
        start: usize,
        end: usize,
        node_id: usize,
    ) -> Self {
        Self {
            kind: ASTKind::VarAssignmentExpression {
                var: Box::new(var),
                expr: Box::new(expr),
            },
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates a function definition AST node.
    pub fn func_def(
        expr: ASTNode,
        params: Vec<ASTNode>,
        return_ty: Option<ASTNode>,
        body: Option<ASTNode>,
        start: usize,
        end: usize,
        node_id: usize,
    ) -> Self {
        Self {
            kind: ASTKind::FunctionDefinition {
                expr: Box::new(expr),
                params,
                annotated_type: return_ty.map(Box::new),
                body: body.map(Box::new),
            },

            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates a function parameter AST node.
    pub fn func_param(
        expr: ASTNode,
        ty: ASTNode,
        start: usize,
        end: usize,
        node_id: usize,
    ) -> Self {
        Self {
            kind: ASTKind::FunctionDefinitionParam {
                expr: Box::new(expr),
                ty: Box::new(ty),
            },
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }

    /// creates an error AST node.
    pub fn error(start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::Error,
            start,
            end,
            node_id,
            resolved_ty: Type::Nope,
        }
    }
}
