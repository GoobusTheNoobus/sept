//! abstract syntax tree types and node definitions.

pub mod init;
pub mod program;

use crate::{parse::token::TokenKind, sema::sema_type::Type};

#[derive(Debug, Clone, PartialEq)]
pub enum TypeNameKind {
    Normal(String),
    Array {
        ty: Box<TypeNameKind>,
        /// a list of expressions denoting lengths, each in square brackets
        ///
        /// for example, ty[1][2] would resemble vec![1, 2]
        lens: Vec<ASTNode>,
    },
}

/// tagged enum containing the kind of an AST node and its data.
#[derive(Debug, Clone, PartialEq)]
pub enum ASTKind {
    Integer {
        value: i32,
    },
    Float {
        value: f64,
    },
    String {
        value: String,
    },
    Boolean {
        value: bool,
    },
    Identifier {
        name: String,
        symbol_idx: Option<usize>,
    },
    TypeName {
        kind: TypeNameKind,
    },
    ArrayLiteral {
        elements: Vec<ASTNode>,
    },
    SubscriptExpression {
        expr: Box<ASTNode>,
        index: Box<ASTNode>,
    },
    LogStatement {
        expr: Box<ASTNode>,
    },
    Conditional {
        condition: Box<ASTNode>,
        if_block: Box<ASTNode>,
        else_block: Option<Box<ASTNode>>,
    },
    WhileLoop {
        condition: Box<ASTNode>,
        block: Box<ASTNode>,
    },
    BinaryExpression {
        lhs: Box<ASTNode>,
        rhs: Box<ASTNode>,
        op: TokenKind,
    },
    UnaryExpression {
        expr: Box<ASTNode>,
        op: TokenKind,
    },
    ReturnStatement {
        expr: Option<Box<ASTNode>>,
    },
    FunctionCall {
        expr: Box<ASTNode>,
        params: Vec<Box<ASTNode>>,
    },
    FunctionDefinition {
        expr: Box<ASTNode>,
        params: Vec<ASTNode>,
        annotated_type: Option<Box<ASTNode>>,
        body: Option<Box<ASTNode>>,
    },
    FunctionDefinitionParam {
        expr: Box<ASTNode>,
        ty: Box<ASTNode>,
    },
    VarDeclarationStatement {
        var: Box<ASTNode>,
        annotated_type: Option<Box<ASTNode>>,
        expr: Box<ASTNode>,
        constant: bool,
    },
    VarAssignmentExpression {
        var: Box<ASTNode>,
        expr: Box<ASTNode>,
    },
    Block {
        nodes: Vec<ASTNode>,
    },
    Error,
}

/// contains the tagged enum of ASTKind and location & shared info
#[derive(Debug, Clone, PartialEq)]
pub struct ASTNode {
    pub kind: ASTKind,
    pub start: usize,
    pub end: usize,
    pub node_id: usize,
    pub resolved_ty: Type,
}
