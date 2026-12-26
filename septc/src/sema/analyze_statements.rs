//! semantic analysis helpers for statements and declarations.

use crate::{
    ast::{ASTKind, ASTNode},
    sema::{
        analysis::Sema,
        sema_type::Type,
        symbol::{ScopeKind, Symbol},
    },
};

impl Sema {
    /// annotates a block in a new scope.
    pub(super) fn annotate_block(&mut self, nodes: &mut [ASTNode], filename: &str) {
        self.scopes.push(ScopeKind::Normal);
        for node in nodes {
            self.annotate_node(node, filename);
        }
        self.scopes.pop();
    }

    /// annotates a log statement expression.
    pub(super) fn annotate_log_statement(&mut self, expr: &mut ASTNode, filename: &str) {
        self.annotate_node(expr, filename);
    }

    /// annotates a conditional statement.
    pub(super) fn annotate_conditional(
        &mut self,
        condition: &mut ASTNode,
        if_block: &mut ASTNode,
        else_block: &mut Option<Box<ASTNode>>,
        filename: &str,
    ) {
        self.annotate_condition(condition, filename);
        if condition.resolved_type == Type::Nope {
            return;
        }

        self.annotate_node(if_block, filename);
        if let Some(block) = else_block {
            self.annotate_node(block, filename);
        }
    }

    /// annotates a while-loop statement.
    pub(super) fn annotate_while_loop(
        &mut self,
        condition: &mut ASTNode,
        block: &mut ASTNode,
        filename: &str,
    ) {
        self.annotate_condition(condition, filename);
        if condition.resolved_type == Type::Nope {
            return;
        }

        self.annotate_node(block, filename);
    }

    /// validates that a condition has boolean type.
    fn annotate_condition(&mut self, condition: &mut ASTNode, filename: &str) {
        self.annotate_node(condition, filename);
        if condition.resolved_type != Type::Nope && condition.resolved_type != Type::Boolean {
            self.report_error(
                format!(
                    "expression must be 'bool', found '{}'",
                    condition.resolved_type
                ),
                filename,
                condition.start,
                condition.end,
            );
        }
    }

    /// annotates a variable declaration and defines its symbol.
    pub(super) fn annotate_variable_declaration(
        &mut self,
        node: &mut ASTNode,
        var: &mut ASTNode,
        annotated_type: &mut Option<Box<ASTNode>>,
        expr: &mut ASTNode,
        constant: bool,
        filename: &str,
    ) {
        let name = match &var.kind {
            ASTKind::Identifier { name, .. } => name.clone(),
            _ => unreachable!(),
        };

        if let Some(type_) = self.lookup_type(&name) {
            self.report_error(
                format!("expected identifier, found type '{}'", type_),
                filename,
                var.start,
                var.end,
            );
        } else if self.scopes.lookup_top_scope(&name).is_some() {
            self.report_error(
                format!(
                    "symbol '{}' has already been declared in the current scope",
                    name
                ),
                filename,
                var.start,
                var.end,
            );

            self.annotate_node(expr, filename);
        } else {
            self.annotate_node(expr, filename);
            if expr.resolved_type == Type::Nope {
                return;
            }

            if let Some(type_) = annotated_type {
                let typename = match &type_.kind {
                    ASTKind::Identifier { name, .. } => name,
                    _ => unreachable!(),
                };

                if let Some(var_type) = self.lookup_type(typename) {
                    if var_type != expr.resolved_type {
                        self.report_error(
                            format!(
                                "cannot assign '{}' to symbol of type '{}'",
                                expr.resolved_type, var_type
                            ),
                            filename,
                            expr.start,
                            expr.end,
                        );
                    }

                    node.resolved_type = var_type;
                } else {
                    self.report_error(
                        format!("unknown type '{}'", typename),
                        filename,
                        type_.start,
                        type_.end,
                    );
                    return;
                }
            } else {
                node.resolved_type = expr.resolved_type.clone();
            }

            let symbol_idx = self.symbols.len();
            self.symbols
                .push(Symbol::new(node.resolved_type.clone(), constant));
            self.scopes.define(&name, symbol_idx);

            if let ASTKind::Identifier {
                symbol_idx: idx, ..
            } = &mut var.kind
            {
                *idx = Some(symbol_idx);
            } else {
                panic!("{:#?}", expr.kind);
            }
        }
    }

    /// annotates a variable assignment.
    pub(super) fn annotate_variable_assignment(
        &mut self,
        node: &mut ASTNode,
        var: &mut ASTNode,
        expr: &mut ASTNode,
        filename: &str,
    ) {
        let name = match &var.kind {
            ASTKind::Identifier { name, .. } => name.clone(),
            _ => unreachable!(),
        };

        if let Some(type_) = self.lookup_type(&name) {
            self.report_error(
                format!("expected symbol, found type '{}'", type_),
                filename,
                var.start,
                var.end,
            );
        } else if let Some(lookup) = self.scopes.lookup_all_scopes(&name) {
            if let ASTKind::Identifier {
                symbol_idx: idx, ..
            } = &mut var.kind
            {
                *idx = Some(lookup);
            }
            self.annotate_node(expr, filename);
            if expr.resolved_type == Type::Nope {
                return;
            }

            if self.symbols[lookup].constant {
                self.report_error(
                    format!("cannot mutate immutable symbol '{}'", name),
                    filename,
                    node.start,
                    node.end,
                );
            }

            let var_type = self.symbols[lookup].type_.clone();
            if expr.resolved_type != var_type {
                self.report_error(
                    format!(
                        "cannot assign '{}' to symbol of type '{}'",
                        expr.resolved_type, var_type
                    ),
                    filename,
                    node.start,
                    node.end,
                );
            }

            node.resolved_type = var_type;
        } else {
            self.report_error(
                format!("symnbol '{}' is undefined", name),
                filename,
                var.start,
                var.end,
            );

            self.annotate_node(expr, filename);
        }
    }

    /// annotates a function definition and stores it in the symbol table.
    pub(super) fn annotate_function_definition(
        &mut self,
        node: &mut ASTNode,
        expr: &mut ASTNode,
        params: &mut [ASTNode],
        annotated_type: &mut Option<Box<ASTNode>>,
        body: &mut Option<Box<ASTNode>>,
        filename: &str,
    ) {
        let name = match &expr.kind {
            ASTKind::Identifier { name, .. } => name,
            _ => unreachable!(),
        };

        let mut name_is_valid = true;

        if let Some(typename) = self.lookup_type(name) {
            self.report_error(
                format!("expected identifier, found type '{}'", typename),
                filename,
                expr.start,
                expr.end,
            );
            name_is_valid = false;
        } else if self.scopes.lookup_top_scope(name).is_some() {
            self.report_error(
                format!(
                    "symbol '{}' has already been declared in the current scope (overloading isn't allowed)",
                    name,
                ),
                filename,
                expr.start,
                expr.end,
            );
            name_is_valid = false;
        }

        let mut param_type: Vec<Type> = vec![];
        for param in params.iter_mut() {
            let type_ = match &param.kind {
                ASTKind::FunctionDefinitionParam { type_, .. } => type_,
                _ => unreachable!(),
            };

            let typename = match &type_.kind {
                ASTKind::Identifier { name, .. } => name,
                _ => unreachable!(),
            };

            if let Some(resolved_type) = self.lookup_type(typename) {
                param.resolved_type = resolved_type;
            } else {
                self.report_error(
                    format!("unknown type '{}'", typename),
                    filename,
                    type_.start,
                    type_.end,
                );
            }

            param_type.push(param.resolved_type.clone());
        }

        let ret_type = match annotated_type {
            Some(type_node) => match &type_node.kind {
                ASTKind::Identifier { name, .. } => match self.lookup_type(name) {
                    Some(resolved_type) => resolved_type,
                    None => {
                        self.report_error(
                            format!("unknown type '{}'", name),
                            filename,
                            type_node.start,
                            type_node.end,
                        );
                        Type::Nope
                    }
                },
                _ => unreachable!(),
            },
            None => Type::VoidType,
        };

        expr.resolved_type = ret_type.clone();

        // we store before analyzing the block to allow recursion
        if name_is_valid {
            let symbol_idx = self.symbols.len();

            self.symbols.push(Symbol {
                type_: Type::Function {
                    ret_type: Box::new(ret_type),
                    param_type,
                },
                constant: true,
            });

            self.scopes.define(name, symbol_idx);

            if let ASTKind::Identifier {
                symbol_idx: idx, ..
            } = &mut expr.kind
            {
                *idx = Some(symbol_idx);
            }
        }

        self.annotate_function_block(
            &node.resolved_type,
            match body {
                Some(node) => match &mut node.kind {
                    ASTKind::Block { nodes } => nodes,
                    _ => unreachable!(),
                },
                None => unreachable!(),
            },
            params,
            filename,
        );
    }

    /// annotates a return statement and validates its return type.
    pub(super) fn annotate_return_statement(
        &mut self,
        node: &mut ASTNode,
        expr: &mut Option<Box<ASTNode>>,
        filename: &str,
    ) {
        let ret_type = match self.scopes.find_func_scope_ret_type() {
            None => {
                self.report_error(
                    "return statement outside of function",
                    filename,
                    node.start,
                    node.end,
                );
                Type::Nope
            }
            Some(ret_type) => ret_type,
        };

        match expr {
            Some(expr) => {
                self.annotate_node(expr, filename);
                if expr.resolved_type == Type::Nope {
                    return;
                }

                if ret_type != Type::Nope && expr.resolved_type != ret_type {
                    self.report_error(
                        format!(
                            "cannot return '{}' from function of type '{}'",
                            expr.resolved_type, ret_type
                        ),
                        filename,
                        expr.start,
                        expr.end,
                    );
                }
            }
            None => {
                if ret_type != Type::Nope && ret_type != Type::VoidType {
                    self.report_error(
                        format!("cannot return nothing from function of type '{}'", ret_type),
                        filename,
                        node.start,
                        node.end,
                    );
                }
            }
        }
    }

    /// annotates a function body with parameter and return scopes.
    fn annotate_function_block(
        &mut self,
        ret_type: &Type,
        nodes: &mut [ASTNode],
        params: &mut [ASTNode],
        filename: &str,
    ) {
        self.scopes.push(ScopeKind::Function {
            ret_type: ret_type.clone(),
        });
        for node in params {
            let (type_, (name, symbol_idx)) = match &mut node.kind {
                ASTKind::FunctionDefinitionParam { expr, type_: _ } => (
                    node.resolved_type.clone(),
                    match &mut expr.kind {
                        ASTKind::Identifier { name, symbol_idx } => (name, symbol_idx),
                        _ => unreachable!(),
                    },
                ),
                _ => unreachable!(),
            };

            self.symbols.push(Symbol {
                type_,
                constant: false,
            });
            self.scopes.define(name, self.symbols.len() - 1);
            *symbol_idx = Some(self.symbols.len() - 1);
        }
        for node in nodes {
            self.annotate_node(node, filename);
        }
        self.scopes.pop();
    }
}
