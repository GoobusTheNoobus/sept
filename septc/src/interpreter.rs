use std::collections::HashMap;

use crate::{
    ast::{ASTExpression, ASTKind, ASTProgram},
    diagnostic,
    parse::TokenKind,
};

pub enum RuntimeError {
    DivisionByZero,
}

#[derive(Debug, PartialEq)]
pub enum Value {
    Integer(i32),
    Float(f64),
    VoidType,
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Integer(int) => {
                write!(f, "{}", int)
            }
            Self::Float(float) => {
                write!(f, "{}", float)
            }
            Self::VoidType => {
                panic!("Value::VoidType isn't printable.");
            }
        }
    }
}

pub struct Interpreter {
    silence_errors: bool,
}

impl Interpreter {
    pub fn new(silence_errors: bool) -> Self {
        Self { silence_errors }
    }
    pub fn run(&mut self, program: &ASTProgram) -> Result<Value, RuntimeError> {
        let mut last_value: Value = Value::VoidType;

        for node in program.nodes.iter() {
            let value = match self.run_node(node, program) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };

            last_value = value;
        }

        Ok(last_value)
    }

    fn run_node(&self, node: &ASTExpression, program: &ASTProgram) -> Result<Value, RuntimeError> {
        match &node.kind {
            ASTKind::Integer { value } => Ok(Value::Integer(*value)),
            ASTKind::Float { value } => Ok(Value::Float(*value)),
            ASTKind::BinaryExpression { lhs, rhs, op } => {
                let value_lhs = match self.run_node(&lhs, program) {
                    Ok(lhs) => lhs,
                    Err(err) => return Err(err),
                };

                let value_rhs = match self.run_node(&rhs, program) {
                    Ok(rhs) => rhs,
                    Err(err) => return Err(err),
                };

                let is_float =
                    matches!(value_lhs, Value::Float(_)) || matches!(value_rhs, Value::Float(_));

                if is_float {
                    // convert both operands to float
                    let float_lhs = match value_lhs {
                        Value::Integer(int) => int as f64,
                        Value::Float(float) => float,
                        _ => unreachable!(),
                    };

                    let float_rhs = match value_rhs {
                        Value::Integer(int) => int as f64,
                        Value::Float(float) => float,
                        _ => unreachable!(),
                    };

                    return Ok(Value::Float(Self::calculate_math_floats(
                        float_lhs, float_rhs, *op,
                    )));
                }

                let int_lhs = match value_lhs {
                    Value::Integer(int) => int,
                    _ => unreachable!(),
                };

                let int_rhs = match value_rhs {
                    Value::Integer(int) => int,
                    _ => unreachable!(),
                };

                match Self::calculate_math_int(int_lhs, int_rhs, *op) {
                    Ok(res) => Ok(Value::Integer(res)),
                    Err(err) => {
                        if !self.silence_errors {
                            diagnostic::report_runtime_error(
                                &err,
                                node.start,
                                node.end,
                                &program.filename,
                                &program.source,
                            );
                        }

                        Err(err)
                    }
                }
            }

            ASTKind::UnaryExpression { expr, op } => {
                let value = match self.run_node(&expr, program) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                };

                match op {
                    TokenKind::Plus => Ok(value),
                    TokenKind::Minus => match value {
                        Value::Integer(int) => Ok(Value::Integer(-int)),
                        Value::Float(float) => Ok(Value::Float(-float)),
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            _ => {
                unreachable!()
            }
        }
    }

    fn calculate_math_floats(lhs: f64, rhs: f64, op: TokenKind) -> f64 {
        match op {
            TokenKind::Plus => lhs + rhs,
            TokenKind::Minus => lhs - rhs,
            TokenKind::Star => lhs * rhs,
            TokenKind::Slash => lhs / rhs,
            _ => unreachable!(),
        }
    }

    fn calculate_math_int(lhs: i32, rhs: i32, op: TokenKind) -> Result<i32, RuntimeError> {
        match op {
            TokenKind::Plus => Ok(lhs + rhs),
            TokenKind::Minus => Ok(lhs - rhs),
            TokenKind::Star => Ok(lhs * rhs),
            TokenKind::Slash => {
                if rhs == 0 {
                    Err(RuntimeError::DivisionByZero)
                } else {
                    Ok(lhs / rhs)
                }
            }
            _ => unreachable!(),
        }
    }
}
