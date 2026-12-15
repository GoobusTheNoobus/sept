use crate::parse::TokenKind;

/// tagged enum containing the kind of an AST node and its data.
#[derive(Debug)]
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
    VarDeclarationStatement {
        var: Box<ASTNode>,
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
#[derive(Debug)]
pub struct ASTNode {
    pub kind: ASTKind,
    pub start: usize,
    pub end: usize,
}

// each constructor is meant for one ASTKind

impl ASTNode {
    pub fn int(value: i32, start: usize, end: usize) -> Self {
        Self {
            kind: ASTKind::Integer { value },
            start,
            end,
        }
    }

    pub fn float(value: f64, start: usize, end: usize) -> Self {
        Self {
            kind: ASTKind::Float { value },
            start,
            end,
        }
    }

    pub fn string(value: &str, start: usize, end: usize) -> Self {
        Self {
            kind: ASTKind::String {
                value: value.to_string(),
            },
            start,
            end,
        }
    }

    pub fn boolean(value: bool, start: usize, end: usize) -> Self {
        Self {
            kind: ASTKind::Boolean { value },
            start,
            end,
        }
    }

    pub fn log(expr: ASTNode, start: usize, end: usize) -> Self {
        Self {
            kind: ASTKind::LogStatement {
                expr: Box::new(expr),
            },
            start,
            end,
        }
    }

    pub fn conditional(
        condition: ASTNode,
        if_block: ASTNode,
        else_block: Option<ASTNode>,
        start: usize,
        end: usize,
    ) -> Self {
        Self {
            kind: ASTKind::Conditional {
                condition: Box::new(condition),
                if_block: Box::new(if_block),
                else_block: match else_block {
                    None => None,
                    Some(node) => Some(Box::new(node)),
                },
            },
            start,
            end,
        }
    }

    pub fn while_loop(condition: ASTNode, block: ASTNode, start: usize, end: usize) -> Self {
        Self {
            kind: ASTKind::WhileLoop {
                condition: Box::new(condition),
                block: Box::new(block),
            },
            start,
            end,
        }
    }

    pub fn binary(lhs: ASTNode, rhs: ASTNode, op: TokenKind, start: usize, end: usize) -> Self {
        Self {
            kind: ASTKind::BinaryExpression {
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                op,
            },
            start,
            end,
        }
    }

    pub fn unary(expr: ASTNode, op: TokenKind, start: usize, end: usize) -> Self {
        Self {
            kind: ASTKind::UnaryExpression {
                expr: Box::new(expr),
                op,
            },
            start,
            end,
        }
    }

    pub fn identifier(name: &str, start: usize, end: usize) -> Self {
        Self {
            kind: ASTKind::Identifier {
                name: name.to_string(),
            },
            start,
            end,
        }
    }

    pub fn block(start: usize, end: usize) -> Self {
        Self {
            kind: ASTKind::Block { nodes: Vec::new() },
            start,
            end,
        }
    }

    pub fn var_declaration(
        var: ASTNode,
        expr: ASTNode,
        constant: bool,
        start: usize,
        end: usize,
    ) -> Self {
        Self {
            kind: ASTKind::VarDeclarationStatement {
                var: Box::new(var),
                expr: Box::new(expr),
                constant,
            },
            start,
            end,
        }
    }

    pub fn var_assignment(var: ASTNode, expr: ASTNode, start: usize, end: usize) -> Self {
        Self {
            kind: ASTKind::VarAssignmentExpression {
                var: Box::new(var),
                expr: Box::new(expr),
            },
            start,
            end,
        }
    }

    pub fn error(start: usize, end: usize) -> Self {
        Self {
            kind: ASTKind::Error,
            start,
            end,
        }
    }
}

#[derive(Debug)]
pub struct ASTProgram {
    pub nodes: Vec<ASTNode>,
    pub filename: String,
    pub source: String,
}

impl ASTProgram {
    pub fn new(filename: &str, source: &str) -> Self {
        ASTProgram {
            nodes: Vec::new(),
            filename: filename.to_string(),
            source: source.to_string(),
        }
    }
}
