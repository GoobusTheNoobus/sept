//! semantic analysis helpers for statements and declarations.

use crate::{
    ast::{ASTKind, ASTNode, TypeNameKind},
    diagnostic::Diagnostic,
    parse::token::TokenKind,
    sema::{
        analysis::Sema,
        sema_type::Type,
        symbol::{ScopeKind, Symbol},
    },
};

fn constant_integer(node: &ASTNode) -> Option<i64> {
    match &node.kind {
        ASTKind::Integer { value } => Some(i64::from(*value)),
        ASTKind::UnaryExpression { expr, op } => match op {
            TokenKind::Plus => constant_integer(expr),
            TokenKind::Minus => constant_integer(expr)?.checked_neg(),
            _ => None,
        },
        ASTKind::BinaryExpression { lhs, rhs, op } => {
            let lhs = constant_integer(lhs)?;
            let rhs = constant_integer(rhs)?;
            match op {
                TokenKind::Plus => lhs.checked_add(rhs),
                TokenKind::Minus => lhs.checked_sub(rhs),
                TokenKind::Star => lhs.checked_mul(rhs),
                TokenKind::Slash if rhs != 0 => lhs.checked_div(rhs),
                _ => None,
            }
        }
        _ => None,
    }
}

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

        if expr.resolved_ty == Type::Nope {
            return;
        }

        // check for unloggable types
        match &expr.resolved_ty {
            Type::Function {
                return_ty: _,
                param_types: _,
            }
            | Type::Array { ty: _, lens: _ } => {
                self.diagnostics.push(Diagnostic::new(
                    format!("cannot log expression of type '{}'", expr.resolved_ty),
                    filename,
                    expr.start,
                    expr.end,
                ));
            }
            _ => {}
        }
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
        if condition.resolved_ty == Type::Nope {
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
        if condition.resolved_ty == Type::Nope {
            return;
        }

        self.annotate_node(block, filename);
    }

    /// validates that a condition has boolean type.
    fn annotate_condition(&mut self, condition: &mut ASTNode, filename: &str) {
        self.annotate_node(condition, filename);
        if condition.resolved_ty != Type::Nope && condition.resolved_ty != Type::Boolean {
            self.report_error(
                format!(
                    "expression must be 'bool', found '{}'",
                    condition.resolved_ty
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

        if let Some(ty) = self.lookup_ty(&name) {
            self.report_error(
                format!("expected identifier, found type '{}'", ty),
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
            if expr.resolved_ty == Type::Nope {
                return;
            }

            if let Some(ty_node) = annotated_type {
                let typename = match &ty_node.kind {
                    ASTKind::TypeName { kind } => kind,
                    _ => unreachable!(),
                };

                if let Some(var_type) = self.resolve_type_name(typename, filename) {
                    if var_type != expr.resolved_ty {
                        self.report_error(
                            format!(
                                "cannot assign '{}' to symbol of type '{}'",
                                expr.resolved_ty, var_type
                            ),
                            filename,
                            expr.start,
                            expr.end,
                        );
                    }

                    node.resolved_ty = var_type;
                } else {
                    self.report_error(
                        "invalid or unknown type name",
                        filename,
                        ty_node.start,
                        ty_node.end,
                    );
                    return;
                }
            } else {
                node.resolved_ty = expr.resolved_ty.clone();
            }

            let symbol_idx = self.symbols.len();
            self.symbols
                .push(Symbol::new(node.resolved_ty.clone(), constant));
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

        if let Some(ty) = self.lookup_ty(&name) {
            self.report_error(
                format!("expected symbol, found type '{}'", ty),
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
            if expr.resolved_ty == Type::Nope {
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

            let var_type = self.symbols[lookup].ty.clone();
            if expr.resolved_ty != var_type {
                self.report_error(
                    format!(
                        "cannot assign '{}' to symbol of type '{}'",
                        expr.resolved_ty, var_type
                    ),
                    filename,
                    node.start,
                    node.end,
                );
            }

            node.resolved_ty = var_type;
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

        if let Some(typename) = self.lookup_ty(name) {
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

        let mut param_tys: Vec<Type> = vec![];
        for param in params.iter_mut() {
            let ty = match &param.kind {
                ASTKind::FunctionDefinitionParam { ty: ty_node, .. } => ty_node,
                _ => unreachable!(),
            };

            let typename = match &ty.kind {
                ASTKind::TypeName { kind } => kind,
                _ => unreachable!(),
            };

            if let Some(resolved_ty) = self.resolve_type_name(typename, filename) {
                param.resolved_ty = resolved_ty;
            } else {
                self.report_error("invalid or unknown type name", filename, ty.start, ty.end);
            }

            param_tys.push(param.resolved_ty.clone());
        }

        let return_ty = match annotated_type {
            Some(type_node) => match &type_node.kind {
                ASTKind::TypeName { kind } => match self.resolve_type_name(kind, filename) {
                    Some(resolved_ty) => resolved_ty,
                    None => {
                        self.report_error(
                            "invalid or unknown type name",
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

        expr.resolved_ty = return_ty.clone();

        // we store before analyzing the block to allow recursion
        if name_is_valid {
            let symbol_idx = self.symbols.len();

            self.symbols.push(Symbol {
                ty: Type::Function {
                    return_ty: Box::new(return_ty),
                    param_types: param_tys,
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
            &node.resolved_ty,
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
        let return_ty = match self.scopes.find_function_return_ty() {
            None => {
                self.report_error(
                    "return statement outside of function",
                    filename,
                    node.start,
                    node.end,
                );
                Type::Nope
            }
            Some(return_ty) => return_ty,
        };

        match expr {
            Some(expr) => {
                self.annotate_node(expr, filename);
                if expr.resolved_ty == Type::Nope {
                    return;
                }

                if return_ty != Type::Nope && expr.resolved_ty != return_ty {
                    self.report_error(
                        format!(
                            "cannot return '{}' from function of type '{}'",
                            expr.resolved_ty, return_ty
                        ),
                        filename,
                        expr.start,
                        expr.end,
                    );
                }
            }
            None => {
                if return_ty != Type::Nope && return_ty != Type::VoidType {
                    self.report_error(
                        format!(
                            "cannot return nothing from function of type '{}'",
                            return_ty
                        ),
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
        return_ty: &Type,
        nodes: &mut [ASTNode],
        params: &mut [ASTNode],
        filename: &str,
    ) {
        self.scopes.push(ScopeKind::Function {
            return_ty: return_ty.clone(),
        });
        for node in params {
            let (ty, (name, symbol_idx)) = match &mut node.kind {
                ASTKind::FunctionDefinitionParam { expr, ty: _ } => (
                    node.resolved_ty.clone(),
                    match &mut expr.kind {
                        ASTKind::Identifier { name, symbol_idx } => (name, symbol_idx),
                        _ => unreachable!(),
                    },
                ),
                _ => unreachable!(),
            };

            self.symbols.push(Symbol {
                ty,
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

    fn resolve_type_name(&mut self, kind: &TypeNameKind, filename: &str) -> Option<Type> {
        match kind {
            TypeNameKind::Normal(name) => self.lookup_ty(name),
            TypeNameKind::Array { ty, lens } => {
                let mut element_type = self.resolve_type_name(ty, filename)?;
                if matches!(element_type, Type::VoidType | Type::Function { .. }) {
                    self.report_error("array elements must have a value type", filename, 0, 0);
                    return None;
                }
                let mut dimensions = Vec::with_capacity(lens.len());
                for length_node in lens {
                    let Some(length) = constant_integer(length_node) else {
                        self.report_error(
                            "array length must be a compile-time integer",
                            filename,
                            length_node.start,
                            length_node.end,
                        );
                        return None;
                    };
                    if length <= 0 {
                        self.report_error(
                            "array length must be greater than zero",
                            filename,
                            length_node.start,
                            length_node.end,
                        );
                        return None;
                    }
                    if length > i64::from(u32::MAX) {
                        self.report_error(
                            "array length is too large",
                            filename,
                            length_node.start,
                            length_node.end,
                        );
                        return None;
                    }
                    let Ok(length) = usize::try_from(length) else {
                        self.report_error(
                            "array length is too large",
                            filename,
                            length_node.start,
                            length_node.end,
                        );
                        return None;
                    };
                    dimensions.push(Some(length));
                }
                if let Type::Array { ty, lens } = element_type {
                    dimensions.extend(lens);
                    element_type = *ty;
                }
                Some(Type::Array {
                    ty: Box::new(element_type),
                    lens: dimensions,
                })
            }
        }
    }
}
