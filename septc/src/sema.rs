use std::collections::HashMap;

use crate::{
    ast::{ASTKind, ASTNode, ASTProgram},
    diagnostic::Diagnostic,
    parse::TokenKind,
};

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Nope,
    Integer,
    Float,
    Boolean,
    String,
    VoidType,
}

impl std::fmt::Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Nope => {
                write!(f, "$nopetype")
            }
            Self::Integer => {
                write!(f, "int")
            }
            Self::Float => {
                write!(f, "float")
            }
            Self::Boolean => {
                write!(f, "bool")
            }
            Self::String => {
                write!(f, "string")
            }
            Self::VoidType => {
                write!(f, "void")
            }
        }
    }
}

/// represents a variable or function or any value attatched to an identifier name
pub struct Symbol {
    type_: Type,
    constant: bool,
}

impl Symbol {
    fn new(type_: Type, constant: bool) -> Self {
        Self { type_, constant }
    }
}

/// represents one "block" of variables.
#[derive(Default)]
pub struct Scope {
    /// doesn't own the symbol, uses a "pointer" to the symbol on the symbol table, which
    /// in reality is an index
    map: HashMap<String, usize>,
}

impl Scope {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    /// lookups a variable/symbol, returns the index on the symbol table
    pub fn lookup(&self, name: &str) -> Option<usize> {
        match self.map.get(name) {
            Some(s) => Some(*s),
            None => None,
        }
    }

    /// defines a variable/symbol
    pub fn define(&mut self, name: &str, symbol_idx: usize) {
        self.map.entry(name.to_string()).or_insert(symbol_idx);
    }

    /// defines a constant
    pub fn define_constant(&mut self, name: &str, symbol_idx: usize) {
        self.map.entry(name.to_string()).or_insert(symbol_idx);
    }
}

/// represents the stack of the runtime, of all the variables defined
#[derive(Default)]
pub struct ScopeStack {
    // bottom Scope is the global scope. must contain at least 1 value.
    stack: Vec<Scope>,
}

impl ScopeStack {
    pub fn new() -> Self {
        let stack: Vec<Scope> = vec![Scope::new()];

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
    pub fn define(&mut self, name: &str, symbol_idx: usize) {
        self.stack.last_mut().unwrap().define(name, symbol_idx);
    }

    /// defines a symbol in the current (top-most) scope that is immutable
    pub fn define_constant(&mut self, name: &str, symbol_idx: usize) {
        self.stack
            .last_mut()
            .unwrap()
            .define_constant(name, symbol_idx);
    }

    /// looks up a variable in the top-most (current) scope
    pub fn lookup_top_scope(&self, name: &str) -> Option<usize> {
        self.stack.last().unwrap().lookup(name)
    }

    /// looks up a variable in the entire scope stack, starting from the current to the outer-most,
    /// since local variables shadow more global ones. returns the index on the symbol table.
    pub fn lookup_all_scopes(&self, name: &str) -> Option<usize> {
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
}

pub struct Sema {
    diagnostics: Vec<Diagnostic>,
    scopes: ScopeStack,

    filename: String,
}

impl Sema {
    pub fn new(filename: &str) -> Self {
        Self {
            diagnostics: Vec::new(),
            scopes: ScopeStack::new(),
            filename: filename.to_string(),
        }
    }

    /// annotates the ast with stuff like resolved types and finding name errors before
    /// runtime
    pub fn annotate(&mut self, program: &mut ASTProgram) -> Result<Vec<Symbol>, Vec<Diagnostic>> {
        let mut symbols: Vec<Symbol> = Vec::new();

        for node in &mut program.nodes {
            self.annotate_node(node, &mut symbols);
        }

        if self.diagnostics.is_empty() {
            Ok(symbols)
        } else {
            Err(std::mem::take(&mut self.diagnostics))
        }
    }

    fn annotate_node(&mut self, node: &mut ASTNode, symbols: &mut Vec<Symbol>) {
        match &mut node.kind {
            ASTKind::Integer { value: _ } => {
                node.resolved_type = Type::Integer;
            }
            ASTKind::Float { value: _ } => {
                node.resolved_type = Type::Float;
            }
            ASTKind::Boolean { value: _ } => {
                node.resolved_type = Type::Boolean;
            }
            ASTKind::String { value: _ } => {
                node.resolved_type = Type::String;
            }
            ASTKind::Identifier { name, symbol_idx } => {
                if let Some(lookup_idx) = self.scopes.lookup_all_scopes(name) {
                    node.resolved_type = symbols[lookup_idx].type_.clone();
                    *symbol_idx = Some(lookup_idx);
                } else {
                    self.diagnostics.push(Diagnostic::new(
                        format!("unknown symbol '{}'", name),
                        &self.filename,
                        node.start,
                        node.end,
                    ));
                }
            }
            ASTKind::BinaryExpression { lhs, rhs, op } => {
                self.annotate_node(&mut *lhs, symbols);
                self.annotate_node(&mut *rhs, symbols);

                if lhs.resolved_type == Type::Nope || rhs.resolved_type == Type::Nope {
                    return;
                }

                let is_arith_op = *op == TokenKind::Plus
                    || *op == TokenKind::Minus
                    || *op == TokenKind::Star
                    || *op == TokenKind::Slash;

                let is_numeric = (lhs.resolved_type == Type::Integer
                    || lhs.resolved_type == Type::Float)
                    && (rhs.resolved_type == Type::Integer || rhs.resolved_type == Type::Float);

                if is_numeric && is_arith_op {
                    node.resolved_type =
                        if lhs.resolved_type == Type::Float && rhs.resolved_type == Type::Float {
                            Type::Float
                        } else {
                            Type::Integer
                        };
                    return;
                }

                let is_logical_op = *op == TokenKind::AndAnd || *op == TokenKind::OrOr;
                let is_boolean =
                    lhs.resolved_type == Type::Boolean && rhs.resolved_type == Type::Boolean;

                if is_logical_op && is_boolean {
                    node.resolved_type = Type::Boolean;
                    return;
                }

                let is_string_concat = (lhs.resolved_type == Type::String
                    || rhs.resolved_type == Type::String)
                    && *op == TokenKind::Plus;
                if is_string_concat {
                    node.resolved_type = Type::String;
                    return;
                }

                self.diagnostics.push(Diagnostic::new(
                    format!(
                        "unsupported binary expression '{}' for operands '{}' and '{}'",
                        op.as_operator_string(),
                        lhs.resolved_type,
                        rhs.resolved_type
                    ),
                    &self.filename,
                    node.start,
                    node.end,
                ));
            }

            ASTKind::Block { nodes } => {
                for node in nodes {
                    self.annotate_node(node, symbols);
                }
            }

            ASTKind::LogStatement { expr } => {
                self.annotate_node(expr, symbols);
            }

            ASTKind::Conditional {
                condition,
                if_block,
                else_block,
            } => {
                self.annotate_node(condition, symbols);
                if condition.resolved_type == Type::Nope {
                    return;
                }

                if condition.resolved_type != Type::Boolean {
                    self.diagnostics.push(Diagnostic::new(
                        format!(
                            "expression must be 'bool', found '{}'",
                            condition.resolved_type
                        ),
                        &self.filename,
                        condition.start,
                        condition.end,
                    ));
                }

                self.annotate_node(if_block, symbols);
                if let Some(block) = else_block {
                    self.annotate_node(block, symbols);
                }
            }

            ASTKind::WhileLoop { condition, block } => {
                self.annotate_node(condition, symbols);
                if condition.resolved_type == Type::Nope {
                    return;
                }

                if condition.resolved_type != Type::Boolean {
                    self.diagnostics.push(Diagnostic::new(
                        format!(
                            "expression must be 'bool', found '{}'",
                            condition.resolved_type
                        ),
                        &self.filename,
                        condition.start,
                        condition.end,
                    ));
                }

                self.annotate_node(block, symbols);
            }

            ASTKind::UnaryExpression { expr, op } => {
                self.annotate_node(expr, symbols);
                if expr.resolved_type == Type::Nope {
                    return;
                }

                let is_numeric =
                    expr.resolved_type == Type::Integer || expr.resolved_type == Type::Float;
                let is_sign_op = *op == TokenKind::Plus || *op == TokenKind::Minus;

                let is_boolean = expr.resolved_type == Type::Boolean;

                if is_numeric && is_sign_op || is_boolean && *op == TokenKind::Bang {
                    node.resolved_type = expr.resolved_type.clone();

                    return;
                }

                self.diagnostics.push(Diagnostic::new(
                    format!(
                        "unsupported unary expression '{}', of operand '{}'",
                        op.as_operator_string(),
                        expr.resolved_type,
                    ),
                    &self.filename,
                    node.start,
                    node.end,
                ));
            }
            ASTKind::VarDeclarationStatement {
                var,
                expr,
                constant,
            } => {
                let name = match &var.kind {
                    ASTKind::Identifier {
                        name,
                        symbol_idx: _,
                    } => name,
                    _ => unreachable!(),
                };

                if self.scopes.lookup_top_scope(name).is_some() {
                    self.diagnostics.push(Diagnostic::new(
                        format!(
                            "symnbol '{}' has already been declared in the current scope",
                            name
                        ),
                        &self.filename,
                        var.start,
                        var.end,
                    ));

                    self.annotate_node(expr, symbols);
                } else {
                    // you may have noticed that this is done above, this is because I want the
                    // order to be consistent, of analyzing the name, then analzing the value.
                    self.annotate_node(expr, symbols);
                    if expr.resolved_type == Type::Nope {
                        return;
                    }

                    symbols.push(Symbol::new(expr.resolved_type.clone(), *constant));
                    self.scopes.define(
                        &name,
                        symbols.len() - 1, // the symbol we just defined
                    );
                }
            }

            ASTKind::VarAssignmentExpression { var, expr } => {
                let name = match &var.kind {
                    ASTKind::Identifier {
                        name,
                        symbol_idx: _,
                    } => name,
                    _ => unreachable!(),
                };

                if let Some(lookup) = self.scopes.lookup_all_scopes(name) {
                    self.annotate_node(expr, symbols);
                    if expr.resolved_type == Type::Nope {
                        return;
                    }

                    let var_type = symbols[lookup].type_.clone();
                    if expr.resolved_type != var_type {
                        self.diagnostics.push(Diagnostic::new(
                            format!(
                                "cannot assign '{}' to symbol of type '{}'",
                                expr.resolved_type, var_type
                            ),
                            &self.filename,
                            node.start,
                            node.end,
                        ));
                    }

                    node.resolved_type = var_type;
                } else {
                    self.diagnostics.push(Diagnostic::new(
                        format!("symnbol '{}' is undefined", name),
                        &self.filename,
                        var.start,
                        var.end,
                    ));

                    self.annotate_node(expr, symbols);
                }
            }
            _ => {
                panic!("unknown ast node {:?}", node)
            }
        }
    }
}
