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
    Identifier {
        name: String,
    },
    BinaryExpression {
        lhs: Box<ASTExpression>,
        rhs: Box<ASTExpression>,
        op: TokenKind,
    },
    UnaryExpression {
        expr: Box<ASTExpression>,
        op: TokenKind,
    },
    Error,
}

/// contains the tagged enum of ASTKind and location & shared info
#[derive(Debug)]
pub struct ASTExpression {
    pub kind: ASTKind,
    pub start: usize,
    pub end: usize,
}

// each constructor is meant for one ASTKind

impl ASTExpression {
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

    pub fn binary(
        lhs: ASTExpression,
        rhs: ASTExpression,
        op: TokenKind,
        start: usize,
        end: usize,
    ) -> Self {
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

    pub fn unary(expr: ASTExpression, op: TokenKind, start: usize, end: usize) -> Self {
        Self {
            kind: ASTKind::UnaryExpression {
                expr: Box::new(expr),
                op,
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

    pub fn identifier(name: &str, start: usize, end: usize) -> Self {
        Self {
            kind: ASTKind::Identifier {
                name: name.to_string(),
            },
            start,
            end,
        }
    }
}

#[derive(Debug)]
pub struct ASTProgram {
    pub nodes: Vec<ASTExpression>,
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
