use std::{collections::HashMap, fmt::format};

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

    Function {
        ret_type: Box<Type>,
        param_type: Vec<Type>,
    },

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
            Self::Function {
                ret_type,
                param_type,
            } => {
                let mut operand_name = String::new();
                for i in 0..param_type.len() {
                    operand_name += &param_type[i].to_string();
                    if i != param_type.len() - 1 {
                        operand_name += ", ";
                    }
                }

                write!(f, "({}) -> {}", operand_name, ret_type)
            }
        }
    }
}

/// represents a variable or function or any value attatched to an identifier name
#[derive(Clone)]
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
        self.map.get(name).copied()
    }

    /// defines a variable/symbol
    pub fn define(&mut self, name: &str, symbol_idx: usize) {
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

#[derive(Default)]
pub struct Sema {
    diagnostics: Vec<Diagnostic>,
    scopes: ScopeStack,
    symbols: Vec<Symbol>,
    types: HashMap<String, Type>,
}

impl Sema {
    pub fn new() -> Self {
        let mut scopes = ScopeStack::new();
        let symbols: Vec<Symbol> = vec![Symbol {
            type_: Type::Function {
                ret_type: Box::new(Type::VoidType),
                param_type: vec![Type::String],
            },
            constant: true,
        }];
        scopes.define("println", 0);

        Self {
            diagnostics: Vec::new(),
            scopes,
            symbols,
            types: HashMap::from([
                ("int".to_string(), Type::Integer),
                ("float".to_string(), Type::Float),
                ("bool".to_string(), Type::Boolean),
                ("string".to_string(), Type::String),
                ("void".to_string(), Type::VoidType),
            ]),
        }
    }

    fn lookup_type(&self, name: &str) -> Option<Type> {
        self.types.get(name).map(|x| x.clone())
    }

    /// annotates the ast with stuff like resolved types and finding name errors before
    /// runtime
    pub fn annotate(&mut self, program: &mut ASTProgram) -> Result<Vec<Symbol>, Vec<Diagnostic>> {
        for node in &mut program.nodes {
            self.annotate_node(node, &program.filename);
        }

        if self.diagnostics.is_empty() {
            Ok(self.symbols.clone())
        } else {
            Err(std::mem::take(&mut self.diagnostics))
        }
    }

    fn annotate_node(&mut self, node: &mut ASTNode, filename: &str) {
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
                if let Some(type_) = self.lookup_type(name) {
                    self.diagnostics.push(Diagnostic::new(
                        format!("expected value, found type '{}'", type_),
                        filename,
                        node.start,
                        node.end,
                    ));
                } else if let Some(lookup_idx) = self.scopes.lookup_all_scopes(name) {
                    node.resolved_type = self.symbols[lookup_idx].type_.clone();
                    *symbol_idx = Some(lookup_idx);
                } else {
                    self.diagnostics.push(Diagnostic::new(
                        format!("unknown symbol '{}'", name),
                        filename,
                        node.start,
                        node.end,
                    ));
                }
            }
            ASTKind::BinaryExpression { lhs, rhs, op } => {
                self.annotate_node(&mut *lhs, filename);
                self.annotate_node(&mut *rhs, filename);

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

                    // catch constant division by 0 at compile time
                    if matches!(op, TokenKind::Slash)
                        && match rhs.kind {
                            ASTKind::Integer { value } => value == 0,
                            _ => false,
                        }
                    {
                        self.diagnostics.push(Diagnostic::new(
                            "cannot divide by 0".to_string(),
                            filename,
                            node.start,
                            node.end,
                        ));
                    }
                    return;
                }

                let is_logical_op = *op == TokenKind::AndAnd || *op == TokenKind::OrOr;
                let is_boolean =
                    lhs.resolved_type == Type::Boolean && rhs.resolved_type == Type::Boolean;

                if is_logical_op && is_boolean {
                    node.resolved_type = Type::Boolean;
                    return;
                }

                let is_comparison_equality =
                    *op == TokenKind::EqualEqual || *op == TokenKind::BangEqual;
                if is_comparison_equality {
                    // technically any type could be part of this operation
                    node.resolved_type = Type::Boolean;
                    return;
                }

                let is_comparison_relation = *op == TokenKind::LessEqual
                    || *op == TokenKind::LessThan
                    || *op == TokenKind::MoreEqual
                    || *op == TokenKind::MoreThan;
                if is_comparison_relation && is_numeric {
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
                    filename,
                    node.start,
                    node.end,
                ));
            }

            ASTKind::Block { nodes } => {
                for node in nodes {
                    self.annotate_node(node, filename);
                }
            }

            ASTKind::LogStatement { expr } => {
                self.annotate_node(expr, filename);
            }

            ASTKind::Conditional {
                condition,
                if_block,
                else_block,
            } => {
                self.annotate_node(condition, filename);
                if condition.resolved_type == Type::Nope {
                    return;
                }

                if condition.resolved_type != Type::Boolean {
                    self.diagnostics.push(Diagnostic::new(
                        format!(
                            "expression must be 'bool', found '{}'",
                            condition.resolved_type
                        ),
                        filename,
                        condition.start,
                        condition.end,
                    ));
                }

                self.annotate_node(if_block, filename);
                if let Some(block) = else_block {
                    self.annotate_node(block, filename);
                }
            }

            ASTKind::WhileLoop { condition, block } => {
                self.annotate_node(condition, filename);
                if condition.resolved_type == Type::Nope {
                    return;
                }

                if condition.resolved_type != Type::Boolean {
                    self.diagnostics.push(Diagnostic::new(
                        format!(
                            "expression must be 'bool', found '{}'",
                            condition.resolved_type
                        ),
                        filename,
                        condition.start,
                        condition.end,
                    ));
                }

                self.annotate_node(block, filename);
            }

            ASTKind::UnaryExpression { expr, op } => {
                self.annotate_node(expr, filename);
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
                    filename,
                    node.start,
                    node.end,
                ));
            }
            ASTKind::VarDeclarationStatement {
                var,
                annotated_type,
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

                if let Some(typename) = self.lookup_type(name) {
                    self.diagnostics.push(Diagnostic::new(
                        format!("expected identifier, found type '{}'", typename),
                        filename,
                        var.start,
                        var.end,
                    ));
                } else if self.scopes.lookup_top_scope(name).is_some() {
                    self.diagnostics.push(Diagnostic::new(
                        format!(
                            "symbol '{}' has already been declared in the current scope",
                            name
                        ),
                        filename,
                        var.start,
                        var.end,
                    ));

                    self.annotate_node(expr, filename);
                } else {
                    // you may have noticed that this is done above, this is because I want the
                    // order to be consistent, of analyzing the name, then analzing the value.
                    self.annotate_node(expr, filename);
                    if expr.resolved_type == Type::Nope {
                        return;
                    }

                    if let Some(type_) = annotated_type {
                        let typename = match &type_.kind {
                            ASTKind::Identifier {
                                name,
                                symbol_idx: _,
                            } => name,
                            _ => unreachable!(),
                        };

                        if let Some(var_type) = self.lookup_type(&typename) {
                            if var_type.clone() != expr.resolved_type {
                                self.diagnostics.push(Diagnostic::new(
                                    format!(
                                        "cannot assign '{}' to symbol of type '{}'",
                                        expr.resolved_type, var_type
                                    ),
                                    filename,
                                    expr.start,
                                    expr.end,
                                ));
                            }

                            node.resolved_type = var_type.clone();
                        } else {
                            self.diagnostics.push(Diagnostic::new(
                                format!("unknown type '{}'", typename),
                                filename,
                                type_.start,
                                type_.end,
                            ));
                            return;
                        }
                    } else {
                        // no type annotation
                        node.resolved_type = expr.resolved_type.clone();
                    }

                    self.symbols
                        .push(Symbol::new(node.resolved_type.clone(), *constant));

                    self.scopes.define(
                        name,
                        self.symbols.len() - 1, // the symbol we just defined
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

                if let Some(type_) = self.lookup_type(name) {
                    self.diagnostics.push(Diagnostic::new(
                        format!("expected symbol, found type '{}'", type_),
                        filename,
                        var.start,
                        var.end,
                    ));
                } else if let Some(lookup) = self.scopes.lookup_all_scopes(name) {
                    self.annotate_node(expr, filename);
                    if expr.resolved_type == Type::Nope {
                        return;
                    }

                    if self.symbols[lookup].constant {
                        self.diagnostics.push(Diagnostic::new(
                            format!("cannot mutate immutable symbol '{}'", name),
                            filename,
                            node.start,
                            node.end,
                        ));
                    }

                    let var_type = self.symbols[lookup].type_.clone();
                    if expr.resolved_type != var_type {
                        self.diagnostics.push(Diagnostic::new(
                            format!(
                                "cannot assign '{}' to symbol of type '{}'",
                                expr.resolved_type, var_type
                            ),
                            filename,
                            node.start,
                            node.end,
                        ));
                    }

                    node.resolved_type = var_type;
                } else {
                    self.diagnostics.push(Diagnostic::new(
                        format!("symnbol '{}' is undefined", name),
                        filename,
                        var.start,
                        var.end,
                    ));

                    self.annotate_node(expr, filename);
                }
            }

            ASTKind::FunctionCall { expr, params } => {
                self.annotate_node(expr, filename);

                if expr.resolved_type == Type::Nope {
                    return;
                }

                if !matches!(
                    &expr.resolved_type,
                    Type::Function {
                        ret_type: _,
                        param_type: _
                    }
                ) {
                    self.diagnostics.push(Diagnostic::new(
                        format!("value of type '{}' cannot be called", expr.resolved_type),
                        filename,
                        expr.start,
                        expr.end,
                    ));
                    return;
                }

                let (function_ret, function_param) = match &expr.resolved_type {
                    Type::Function {
                        ret_type,
                        param_type,
                    } => (ret_type, param_type),
                    _ => unreachable!(),
                };

                node.resolved_type = (**function_ret).clone();

                // analyze parameters one by one. overloading is not allowed

                if params.len() != function_param.len() {
                    self.diagnostics.push(Diagnostic::new(
                        format!(
                            "expected {} parameters, found {}",
                            function_param.len(),
                            params.len()
                        ),
                        filename,
                        expr.start,
                        expr.end,
                    ));
                    return;
                }

                for i in 0..params.len() {
                    self.annotate_node(&mut params[i], filename);
                    let param_type = params[i].resolved_type.clone();

                    if param_type == Type::Nope {
                        continue;
                    }

                    if param_type != function_param[i] {
                        self.diagnostics.push(Diagnostic::new(
                            format!(
                                "cannot assign '{}' to parameter of type '{}'",
                                param_type, function_param[i]
                            ),
                            filename,
                            params[i].start,
                            params[i].end,
                        ));
                        continue;
                    }
                }
            }

            _ => {
                panic!("unknown ast node {:?}", node)
            }
        }
    }
}
