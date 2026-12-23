use crate::{parse::token::TokenKind, sema::sema_type::Type};

/// tagged enum containing the kind of an AST node and its data.
#[derive(Debug, Clone)]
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
    FunctionCall {
        expr: Box<ASTNode>,
        params: Vec<Box<ASTNode>>,
    },
    FunctionDefinition {
        expr: Box<ASTNode>,
        params: Vec<ASTNode>,
        ret_type: Box<ASTNode>,
        body: Box<ASTNode>,
    },
    FunctionDefinitionParam {
        expr: Box<ASTNode>,
        type_: Box<ASTNode>,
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
#[derive(Debug, Clone)]
pub struct ASTNode {
    pub kind: ASTKind,
    pub start: usize,
    pub end: usize,
    pub node_id: usize,
    pub resolved_type: Type,
}

// each constructor is meant for one ASTKind

impl ASTNode {
    pub fn int(value: i32, start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::Integer { value },
            start,
            end,
            node_id,
            resolved_type: Type::Nope,
        }
    }

    pub fn float(value: f64, start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::Float { value },
            start,
            end,
            node_id,
            resolved_type: Type::Nope,
        }
    }

    pub fn string(value: &str, start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::String {
                value: value.to_string(),
            },
            start,
            end,
            node_id,
            resolved_type: Type::Nope,
        }
    }

    pub fn boolean(value: bool, start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::Boolean { value },
            start,
            end,
            node_id,
            resolved_type: Type::Nope,
        }
    }

    pub fn log(expr: ASTNode, start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::LogStatement {
                expr: Box::new(expr),
            },
            start,
            end,
            node_id,
            resolved_type: Type::Nope,
        }
    }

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
            resolved_type: Type::Nope,
        }
    }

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
            resolved_type: Type::Nope,
        }
    }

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
            resolved_type: Type::Nope,
        }
    }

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
            resolved_type: Type::Nope,
        }
    }

    pub fn unary(expr: ASTNode, op: TokenKind, start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::UnaryExpression {
                expr: Box::new(expr),
                op,
            },
            start,
            end,
            node_id,
            resolved_type: Type::Nope,
        }
    }

    pub fn identifier(name: &str, start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::Identifier {
                name: name.to_string(),
                symbol_idx: None,
            },
            start,
            end,
            node_id,
            resolved_type: Type::Nope,
        }
    }

    pub fn block(start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::Block { nodes: Vec::new() },
            start,
            end,
            node_id,
            resolved_type: Type::Nope,
        }
    }

    pub fn var_declaration(
        var: ASTNode,
        type_: Option<ASTNode>,
        expr: ASTNode,
        constant: bool,
        start: usize,
        end: usize,
        node_id: usize,
    ) -> Self {
        Self {
            kind: ASTKind::VarDeclarationStatement {
                var: Box::new(var),
                annotated_type: type_.map(Box::new),
                expr: Box::new(expr),
                constant,
            },
            start,
            end,
            node_id,
            resolved_type: Type::Nope,
        }
    }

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
            resolved_type: Type::Nope,
        }
    }

    pub fn error(start: usize, end: usize, node_id: usize) -> Self {
        Self {
            kind: ASTKind::Error,
            start,
            end,
            node_id,
            resolved_type: Type::Nope,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ASTProgram {
    pub nodes: Vec<ASTNode>,
    pub filename: String,
    pub source: String,
}

impl ASTProgram {
    pub fn new(filename: &str, source: &str) -> Self {
        Self {
            nodes: Vec::new(),
            filename: filename.to_string(),
            source: source.to_string(),
        }
    }
}
