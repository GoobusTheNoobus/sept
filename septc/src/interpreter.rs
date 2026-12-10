use std::collections::HashMap;

use crate::{
    ast::{ASTExpression, ASTKind, ASTProgram},
    diagnostic,
    parse::TokenKind,
};

pub enum RuntimeErrorKind {
    DivisionByZero,
    UnknownName { name: String },
}

pub struct RuntimeError {
    pub kind: RuntimeErrorKind,
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq)]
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

pub struct Symbol {
    name: String,
    value: Value,
}

pub struct Scope {
    map: HashMap<String, Symbol>,
}

impl Scope {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    pub fn lookup(&self, name: &str) -> Option<&Symbol> {
        if let Some(symbol) = self.map.get(name) {
            Some(symbol)
        } else {
            None
        }
    }

    pub fn define(&mut self, name: &str, value: &Value) {
        self.map.entry(name.to_string()).or_insert(Symbol {
            name: name.to_string(),
            value: value.clone(),
        });
    }
}

pub struct ScopeStack {
    stack: Vec<Scope>,
}

impl ScopeStack {
    pub fn new() -> Self {
        let mut stack: Vec<Scope> = Vec::new();
        stack.push(Scope::new());

        Self { stack }
    }

    pub fn push(&mut self) {
        self.stack.push(Scope::new());
    }

    pub fn pop(&mut self) {
        self.stack.pop();
    }

    pub fn define(&mut self, name: &str, value: &Value) {
        self.stack.last_mut().unwrap().define(name, value);
    }

    pub fn lookup_top_scope(&mut self, name: &str) -> Option<&Symbol> {
        self.stack.last().unwrap().lookup(name)
    }

    pub fn lookup_all_scopes(&mut self, name: &str) -> Option<&Symbol> {
        for scope in self.stack.iter().rev() {
            match scope.lookup(&name) {
                Some(s) => {
                    return Some(s);
                }
                None => {
                    continue;
                }
            }
        }

        None
    }
}

pub struct Interpreter {
    symbols: ScopeStack,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            symbols: ScopeStack::new(),
        }
    }
    pub fn run(&mut self, program: &ASTProgram) -> Result<Value, RuntimeError> {
        self.symbols.define("__COOL_NUMBER", &Value::Integer(67));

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

    fn run_node(
        &mut self,
        node: &ASTExpression,
        program: &ASTProgram,
    ) -> Result<Value, RuntimeError> {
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
                    Err(_) => Err(RuntimeError {
                        kind: RuntimeErrorKind::DivisionByZero,
                        start: node.start,
                        end: node.end,
                    }),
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

            ASTKind::Identifier { name } => {
                if let Some(symbol) = self.symbols.lookup_all_scopes(name) {
                    Ok(symbol.value.to_owned())
                } else {
                    Err(RuntimeError {
                        kind: RuntimeErrorKind::UnknownName {
                            name: name.to_string(),
                        },
                        start: node.start,
                        end: node.end,
                    })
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

    fn calculate_math_int(lhs: i32, rhs: i32, op: TokenKind) -> Result<i32, ()> {
        match op {
            TokenKind::Plus => Ok(lhs + rhs),
            TokenKind::Minus => Ok(lhs - rhs),
            TokenKind::Star => Ok(lhs * rhs),
            TokenKind::Slash => {
                if rhs == 0 {
                    Err(())
                } else {
                    Ok(lhs / rhs)
                }
            }
            _ => unreachable!(),
        }
    }
}
