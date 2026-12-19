// this module will be deprecated soon, due to this being a compiled language and not an interpreted one

use std::collections::HashMap;

use crate::{
    ast::{ASTKind, ASTNode, ASTProgram},
    interpreter::Value::Boolean,
    parse::TokenKind,
};

/// represents a runtime error enum, containing specific information
pub enum RuntimeErrorKind {
    DivisionByZero,
    UnknownName { name: String },
    AlreadyDefinedName { name: String },
    MutatingConstant { name: String },
    UnsupportedBinaryOperation { op: String },
    UnsupportedUnaryOperation { op: String },
    UnsupportedType { name: String },
}

/// contains the tagged enum alongside general info
pub struct RuntimeError {
    pub kind: RuntimeErrorKind,
    pub start: usize,
    pub end: usize,
}

/// a runtime value
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Integer(i32),
    Float(f64),
    Boolean(bool),
    String(String),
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
            Self::Boolean(boo) => {
                write!(f, "{}", boo) // BOO!!! :D
            }
            Self::String(s) => {
                write!(f, "{}", s)
            }
            Self::VoidType => {
                write!(f, "")
            }
        }
    }
}

impl Value {
    fn typename(&self) -> String {
        match self {
            Self::Integer(_) => "int".to_string(),
            Self::Float(_) => "float".to_string(),
            Self::Boolean(_) => "bool".to_string(),
            Self::String(_) => "string".to_string(),
            Self::VoidType => "void".to_string(),
        }
    }
}

/// represents a variable or function or any value attatched to an identifier name
pub struct Symbol {
    value: Value,
    constant: bool,
}

/// represents one "block" of variables.
pub struct Scope {
    map: HashMap<String, Symbol>,
}

impl Scope {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    /// lookups a variable/symbol
    pub fn lookup(&self, name: &str) -> Option<&Symbol> {
        self.map.get(name)
    }

    /// lookups but mutable
    pub fn lookup_mut(&mut self, name: &str) -> Option<&mut Symbol> {
        self.map.get_mut(name)
    }

    /// defines a variable/symbol
    pub fn define(&mut self, name: &str, value: &Value) {
        self.map.entry(name.to_string()).or_insert(Symbol {
            value: value.clone(),
            constant: false,
        });
    }

    /// defines a constant
    pub fn define_constant(&mut self, name: &str, value: &Value) {
        self.map.entry(name.to_string()).or_insert(Symbol {
            value: value.clone(),
            constant: true,
        });
    }
}

/// represents the stack of the runtime, of all the variables defined
pub struct ScopeStack {
    // bottom Scope is the global scope. must contain at least 1 value.
    stack: Vec<Scope>,
}

impl ScopeStack {
    pub fn new() -> Self {
        let mut stack: Vec<Scope> = Vec::new();
        stack.push(Scope::new());

        Self { stack }
    }

    /// create a new scope when entering a new block
    pub fn push(&mut self) {
        self.stack.push(Scope::new());
    }

    /// deletes the top-most scope when exiting a block
    pub fn pop(&mut self) {
        self.stack.pop();
    }

    /// defines a symbol in the current (top-most) scope.
    pub fn define(&mut self, name: &str, value: &Value) {
        self.stack.last_mut().unwrap().define(name, value);
    }

    /// defines a symbol in the current (top-most) scope that is immutable
    pub fn define_constant(&mut self, name: &str, value: &Value) {
        self.stack.last_mut().unwrap().define_constant(name, value);
    }

    /// looks up a variable in the top-most (current) scope
    pub fn lookup_top_scope(&self, name: &str) -> Option<&Symbol> {
        self.stack.last().unwrap().lookup(name)
    }

    /// looks up a variable in the entire scope stack, starting from the current to the outer-most,
    /// since local variables shadow more global ones
    pub fn lookup_all_scopes(&self, name: &str) -> Option<&Symbol> {
        for scope in self.stack.iter().rev() {
            match scope.lookup(name) {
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

    // same as the last function except returns a mutable reference
    pub fn lookup_all_scopes_mut(&mut self, name: &str) -> Option<&mut Symbol> {
        for scope in self.stack.iter_mut().rev() {
            match scope.lookup_mut(&name) {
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

/// runtime
pub struct Interpreter {
    symbols: ScopeStack,
}

impl Interpreter {
    pub fn new() -> Self {
        let mut symbols = ScopeStack::new();
        symbols.define_constant("__COOL_NUMBER", &Value::Integer(67));
        Self { symbols }
    }

    /// execute one ASTProgram
    pub fn run(&mut self, program: &ASTProgram) -> Result<Value, RuntimeError> {
        // stores the last value just in case the caller needs it, like repl
        let mut last_value: Value = Value::VoidType;

        for node in program.nodes.iter() {
            let value = self.run_node(node)?;

            last_value = value;
        }

        Ok(last_value)
    }

    /// executes a particular node of the AST
    fn run_node(&mut self, node: &ASTNode) -> Result<Value, RuntimeError> {
        match &node.kind {
            ASTKind::Integer { value } => Ok(Value::Integer(*value)),
            ASTKind::Float { value } => Ok(Value::Float(*value)),
            ASTKind::String { value } => Ok(Value::String(value.clone())),
            ASTKind::Boolean { value } => Ok(Value::Boolean(*value)),
            ASTKind::BinaryExpression { lhs, rhs, op } => self.run_binary(node, lhs, rhs, *op),

            ASTKind::Conditional {
                condition,
                if_block,
                else_block,
            } => {
                let value = self.run_node(condition)?;

                if !matches!(value, Value::Boolean(_)) {
                    Err(RuntimeError {
                        kind: RuntimeErrorKind::UnsupportedType {
                            name: value.typename(),
                        },
                        start: condition.start,
                        end: condition.end,
                    })
                } else {
                    let execute = match value {
                        Value::Boolean(b) => b,
                        _ => unreachable!(),
                    };

                    if execute {
                        self.run_node(if_block)?;
                    } else if let Some(block) = else_block {
                        self.run_node(block)?;
                    }

                    Ok(Value::VoidType)
                }
            }

            ASTKind::WhileLoop { condition, block } => {
                let mut value = self.run_node(condition)?;

                if !matches!(value, Value::Boolean(_)) {
                    Err(RuntimeError {
                        kind: RuntimeErrorKind::UnsupportedType {
                            name: value.typename(),
                        },
                        start: condition.start,
                        end: condition.end,
                    })
                } else {
                    while match value {
                        Value::Boolean(b) => b,
                        _ => unreachable!(),
                    } {
                        let execute = match value {
                            Value::Boolean(b) => b,
                            _ => unreachable!(),
                        };

                        if !execute {
                            break;
                        }

                        self.run_node(block)?;

                        value = self.run_node(condition)?;
                    }

                    return Ok(Value::VoidType);
                }
            }

            ASTKind::LogStatement { expr } => {
                let value = self.run_node(expr)?;
                if matches!(value, Value::VoidType) {
                    Err(RuntimeError {
                        kind: RuntimeErrorKind::UnsupportedType {
                            name: value.typename(),
                        },
                        start: expr.start,
                        end: expr.end,
                    })
                } else {
                    println!("{value}");
                    Ok(Value::VoidType)
                }
            }

            ASTKind::UnaryExpression { expr, op } => self.run_unary(node, expr, *op),

            ASTKind::Identifier {
                name,
                symbol_idx: _,
            } => self.run_identifier(node, name),

            ASTKind::VarDeclarationStatement {
                var,
                expr,
                constant,
            } => self.run_var_declaration(var, expr, *constant),

            ASTKind::VarAssignmentExpression { var, expr } => {
                self.run_var_assignment(node, var, expr)
            }

            ASTKind::Block { nodes } => self.run_block(nodes),

            _ => {
                unreachable!()
            }
        }
    }

    fn run_block(&mut self, nodes: &[ASTNode]) -> Result<Value, RuntimeError> {
        self.symbols.push();

        let result = (|| {
            for node in nodes {
                self.run_node(node)?;
            }

            Ok(Value::VoidType)
        })();

        self.symbols.pop();

        result
    }

    fn run_binary(
        &mut self,
        node: &ASTNode,
        lhs: &ASTNode,
        rhs: &ASTNode,
        op: TokenKind,
    ) -> Result<Value, RuntimeError> {
        let lhs_value = self.run_node(&lhs)?;

        let is_logical = op == TokenKind::AndAnd || op == TokenKind::OrOr;

        if is_logical {
            match op {
                TokenKind::OrOr => {
                    let lhs_bool = match lhs_value {
                        Boolean(b) => b,
                        _ => {
                            return Err(RuntimeError {
                                kind: RuntimeErrorKind::UnsupportedBinaryOperation {
                                    op: op.as_operator_string(),
                                },
                                start: node.start,
                                end: node.end,
                            });
                        }
                    };

                    if lhs_bool {
                        return Ok(Value::Boolean(true));
                    }

                    let rhs_value = self.run_node(&rhs)?;

                    let rhs_bool = match rhs_value {
                        Boolean(b) => b,
                        _ => {
                            return Err(RuntimeError {
                                kind: RuntimeErrorKind::UnsupportedBinaryOperation {
                                    op: op.as_operator_string(),
                                },
                                start: node.start,
                                end: node.end,
                            });
                        }
                    };

                    return Ok(Value::Boolean(rhs_bool));
                }
                TokenKind::AndAnd => {
                    let lhs_bool = match lhs_value {
                        Boolean(b) => b,
                        _ => {
                            return Err(RuntimeError {
                                kind: RuntimeErrorKind::UnsupportedBinaryOperation {
                                    op: op.as_operator_string(),
                                },
                                start: node.start,
                                end: node.end,
                            });
                        }
                    };

                    if !lhs_bool {
                        return Ok(Value::Boolean(false));
                    }

                    let rhs_value = self.run_node(&rhs)?;

                    let rhs_bool = match rhs_value {
                        Boolean(b) => b,
                        _ => {
                            return Err(RuntimeError {
                                kind: RuntimeErrorKind::UnsupportedBinaryOperation {
                                    op: op.as_operator_string(),
                                },
                                start: node.start,
                                end: node.end,
                            });
                        }
                    };

                    return Ok(Value::Boolean(rhs_bool));
                }
                _ => {}
            }
        }

        let rhs_value = self.run_node(&rhs)?;

        let is_string_concat = op == TokenKind::Plus
            && (matches!(lhs_value, Value::String(_)) || matches!(rhs_value, Value::String(_)));
        if is_string_concat {
            let lhs_string = format!("{lhs_value}");
            let rhs_string = format!("{rhs_value}");

            return Ok(Value::String(lhs_string + &rhs_string));
        }

        let is_equality = op == TokenKind::EqualEqual || op == TokenKind::BangEqual;
        let is_relational = op == TokenKind::MoreEqual
            || op == TokenKind::MoreThan
            || op == TokenKind::LessEqual
            || op == TokenKind::LessThan;
        let is_numeric = (matches!(lhs_value, Value::Float(_))
            || matches!(lhs_value, Value::Integer(_)))
            && (matches!(rhs_value, Value::Float(_)) || matches!(rhs_value, Value::Integer(_)));

        if is_equality {
            let is_equal: bool = match lhs_value {
                Value::Integer(int_lhs) => match rhs_value {
                    Value::Integer(int_rhs) => int_lhs == int_rhs,
                    Value::Float(float_rhs) => float_rhs == int_lhs as f64,
                    _ => false,
                },
                Value::Float(float_lhs) => match rhs_value {
                    Value::Integer(int_rhs) => float_lhs == int_rhs as f64,
                    Value::Float(float_rhs) => float_lhs == float_rhs,
                    _ => false,
                },
                Value::Boolean(bool_lhs) => match rhs_value {
                    Value::Boolean(bool_rhs) => bool_lhs == bool_rhs,
                    _ => false,
                },
                Value::String(str_lhs) => match rhs_value {
                    Value::String(str_rhs) => str_rhs == str_lhs,
                    _ => false,
                },
                Value::VoidType => matches!(rhs_value, Value::VoidType),
            };

            return if op == TokenKind::EqualEqual {
                Ok(Value::Boolean(is_equal))
            } else {
                Ok(Value::Boolean(!is_equal))
            };
        } else if is_relational {
            // only numerical values are supported
            if !is_numeric {
                return Err(RuntimeError {
                    kind: RuntimeErrorKind::UnsupportedBinaryOperation {
                        op: op.as_operator_string(),
                    },
                    start: node.start,
                    end: node.end,
                });
            }

            let is_float =
                matches!(lhs_value, Value::Float(_)) || matches!(rhs_value, Value::Float(_));
            if is_float {
                // convert both operands to float
                let float_lhs = match lhs_value {
                    Value::Integer(int) => int as f64,
                    Value::Float(float) => float,
                    _ => unreachable!(),
                };

                let float_rhs = match rhs_value {
                    Value::Integer(int) => int as f64,
                    Value::Float(float) => float,
                    _ => unreachable!(),
                };

                return Ok(Value::Boolean(Self::compare_math_floats(
                    float_lhs, float_rhs, op,
                )));
            }

            let int_lhs = match lhs_value {
                Value::Integer(int) => int,
                _ => unreachable!(),
            };

            let int_rhs = match rhs_value {
                Value::Integer(int) => int,
                _ => unreachable!(),
            };

            return Ok(Value::Boolean(Self::compare_math_ints(
                int_lhs, int_rhs, op,
            )));
        }

        if is_numeric {
            let is_float =
                matches!(lhs_value, Value::Float(_)) || matches!(rhs_value, Value::Float(_));
            if is_float {
                // convert both operands to float
                let float_lhs = match lhs_value {
                    Value::Integer(int) => int as f64,
                    Value::Float(float) => float,
                    _ => unreachable!(),
                };

                let float_rhs = match rhs_value {
                    Value::Integer(int) => int as f64,
                    Value::Float(float) => float,
                    _ => unreachable!(),
                };

                return Ok(Value::Float(Self::calculate_math_floats(
                    float_lhs, float_rhs, op,
                )));
            }

            let int_lhs = match lhs_value {
                Value::Integer(int) => int,
                _ => unreachable!(),
            };

            let int_rhs = match rhs_value {
                Value::Integer(int) => int,
                _ => unreachable!(),
            };

            match Self::calculate_math_int(int_lhs, int_rhs, op) {
                Ok(res) => Ok(Value::Integer(res)),
                Err(_) => Err(RuntimeError {
                    kind: RuntimeErrorKind::DivisionByZero,
                    start: node.start,
                    end: node.end,
                }),
            }
        } else {
            Err(RuntimeError {
                kind: RuntimeErrorKind::UnsupportedBinaryOperation {
                    op: op.as_operator_string(),
                },
                start: node.start,
                end: node.end,
            })
        }
    }

    fn run_unary(
        &mut self,
        node: &ASTNode,
        expr: &ASTNode,
        op: TokenKind,
    ) -> Result<Value, RuntimeError> {
        let value = self.run_node(&expr)?;

        if op == TokenKind::Bang {
            match value {
                Value::Boolean(b) => {
                    return Ok(Value::Boolean(!b));
                }
                _ => {
                    return Err(RuntimeError {
                        kind: RuntimeErrorKind::UnsupportedUnaryOperation {
                            op: op.as_operator_string(),
                        },
                        start: node.start,
                        end: node.end,
                    });
                }
            };
        }

        let is_numeric = (matches!(value, Value::Float(_)) || matches!(value, Value::Integer(_)));

        if !is_numeric {
            return Err(RuntimeError {
                kind: RuntimeErrorKind::UnsupportedUnaryOperation {
                    op: op.as_operator_string(),
                },
                start: node.start,
                end: node.end,
            });
        }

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

    fn run_identifier(&mut self, node: &ASTNode, name: &str) -> Result<Value, RuntimeError> {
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

    fn run_var_declaration(
        &mut self,
        var: &ASTNode,
        expr: &ASTNode,
        constant: bool,
    ) -> Result<Value, RuntimeError> {
        let name = match &var.kind {
            ASTKind::Identifier {
                name,
                symbol_idx: _,
            } => name,
            _ => unreachable!(),
        };

        if self.symbols.lookup_top_scope(name).is_some() {
            Err(RuntimeError {
                kind: RuntimeErrorKind::AlreadyDefinedName {
                    name: name.to_string(),
                },
                start: var.start,
                end: var.end,
            })
        } else {
            let value = self.run_node(&expr)?;

            if constant {
                self.symbols.define_constant(name, &value);
            } else {
                self.symbols.define(name, &value);
            }

            Ok(Value::VoidType)
        }
    }

    fn run_var_assignment(
        &mut self,
        node: &ASTNode,
        var: &ASTNode,
        expr: &ASTNode,
    ) -> Result<Value, RuntimeError> {
        let name = match &var.kind {
            ASTKind::Identifier {
                name,
                symbol_idx: _,
            } => name,
            _ => unreachable!(),
        };

        let rhs = self.run_node(expr)?;

        if let Some(symbol) = self.symbols.lookup_all_scopes_mut(name) {
            if symbol.constant {
                return Err(RuntimeError {
                    kind: RuntimeErrorKind::MutatingConstant {
                        name: name.to_string(),
                    },
                    start: node.start,
                    end: node.end,
                });
            }

            symbol.value = rhs.clone();
            Ok(rhs)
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

    fn calculate_math_floats(lhs: f64, rhs: f64, op: TokenKind) -> f64 {
        match op {
            TokenKind::Plus => lhs + rhs,
            TokenKind::Minus => lhs - rhs,
            TokenKind::Star => lhs * rhs,
            TokenKind::Slash => lhs / rhs,
            _ => unreachable!(),
        }
    }

    fn compare_math_floats(lhs: f64, rhs: f64, op: TokenKind) -> bool {
        match op {
            TokenKind::LessThan => lhs < rhs,
            TokenKind::LessEqual => lhs <= rhs,
            TokenKind::MoreThan => lhs > rhs,
            TokenKind::MoreEqual => lhs >= rhs,
            _ => unreachable!(),
        }
    }

    fn compare_math_ints(lhs: i32, rhs: i32, op: TokenKind) -> bool {
        match op {
            TokenKind::LessThan => lhs < rhs,
            TokenKind::LessEqual => lhs <= rhs,
            TokenKind::MoreThan => lhs > rhs,
            TokenKind::MoreEqual => lhs >= rhs,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::Parser;

    fn run_ok(src: &str) -> Value {
        let mut parser = Parser::new(src, "test.lang");
        let program = parser.parse().unwrap_or_else(|_| panic!());
        let mut interp = Interpreter::new();
        interp.run(&program).unwrap_or_else(|_| {
            panic!("expected runtime success, got error");
        })
    }

    fn run_err(src: &str) -> RuntimeErrorKind {
        let mut parser = Parser::new(src, "test.lang");
        let program = parser.parse().unwrap_or_else(|_| panic!());
        let mut interp = Interpreter::new();
        interp.run(&program).unwrap_err().kind
    }

    #[test]
    fn builtin_constant_and_arithmetic() {
        assert_eq!(run_ok("__COOL_NUMBER;"), Value::Integer(67));
        assert_eq!(run_ok("2 + 3 * 4;"), Value::Integer(14));
        assert_eq!(run_ok("5 / 2.0;"), Value::Float(2.5));
        assert_eq!(run_ok("-10;"), Value::Integer(-10));
        assert_eq!(run_ok("!false;"), Value::Boolean(true));
    }

    #[test]
    fn string_concat_and_mixed_equality() {
        assert_eq!(
            run_ok(r#""count: " + 5;"#),
            Value::String("count: 5".to_string())
        );
        assert_eq!(run_ok("1 == 1.0;"), Value::Boolean(true));
        assert_eq!(run_ok("1 != 2;"), Value::Boolean(true));
        assert_eq!(run_ok(r#""a" == "a";"#), Value::Boolean(true));
    }

    #[test]
    fn short_circuit_logical_operators() {
        // right side references an undefined variable, so short-circuiting must skip evaluating it
        assert_eq!(run_ok("false && nonexistent;"), Value::Boolean(false));
        assert_eq!(run_ok("true || nonexistent;"), Value::Boolean(true));
    }

    #[test]
    fn variables_constants_and_block_scoping() {
        let src = r#"
            var x = 10;
            con y = 20;
            {
                var x = 99;
                x = 100;
            }
            x = x + y;
            x;
        "#;
        assert_eq!(run_ok(src), Value::Integer(30));
    }

    #[test]
    fn conditionals_and_log_statement() {
        let src = r#"
            var result = 0;
            if 10 > 5 {
                log "greater";
                result = 1;
            } else {
                result = 2;
            }
            result;
        "#;
        assert_eq!(run_ok(src), Value::Integer(1));
    }

    #[test]
    fn runtime_errors_are_reported() {
        assert!(matches!(
            run_err("1 / 0;"),
            RuntimeErrorKind::DivisionByZero
        ));

        assert!(matches!(
            run_err("missing_var;"),
            RuntimeErrorKind::UnknownName { ref name } if name == "missing_var"
        ));

        assert!(matches!(
            run_err("var a = 1; var a = 2;"),
            RuntimeErrorKind::AlreadyDefinedName { ref name } if name == "a"
        ));

        assert!(matches!(
            run_err("con c = 1; c = 2;"),
            RuntimeErrorKind::MutatingConstant { ref name } if name == "c"
        ));

        assert!(matches!(
            run_err(r#"if 123 { log "bad"; }"#),
            RuntimeErrorKind::UnsupportedType { ref name } if name == "int"
        ));

        assert!(matches!(
            run_err(r#""hi" - "there";"#),
            RuntimeErrorKind::UnsupportedBinaryOperation { ref op } if op == "-"
        ));

        assert!(matches!(
            run_err(r#"!"not_bool";"#),
            RuntimeErrorKind::UnsupportedUnaryOperation { ref op } if op == "!"
        ));
    }
}
