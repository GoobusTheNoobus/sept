//! semantic analysis helpers for expressions.

use crate::{
    ast::{
        ASTKind::{self, Identifier, SubscriptExpression},
        ASTNode,
    },
    diagnostic::Diagnostic,
    parse::token::TokenKind::{self, Integer},
    sema::{analysis::Sema, sema_type::Type},
};

impl Sema {
    /// annotates an integer literal.
    pub(super) fn annotate_integer(&mut self, node: &mut ASTNode) {
        node.resolved_ty = Type::Integer;
    }

    /// annotates a floating-point literal.
    pub(super) fn annotate_float(&mut self, node: &mut ASTNode) {
        node.resolved_ty = Type::Float;
    }

    /// annotates a boolean literal.
    pub(super) fn annotate_boolean(&mut self, node: &mut ASTNode) {
        node.resolved_ty = Type::Boolean;
    }

    /// annotates a string literal.
    pub(super) fn annotate_string(&mut self, node: &mut ASTNode) {
        node.resolved_ty = Type::String;
    }

    /// infers a fixed-size array type from a non-empty array literal.
    pub(super) fn annotate_array_literal(
        &mut self,
        node: &mut ASTNode,
        elements: &mut [ASTNode],
        filename: &str,
    ) {
        if elements.is_empty() {
            self.report_error(
                "array literals must contain at least one element",
                filename,
                node.start,
                node.end,
            );
            return;
        }

        for element in elements.iter_mut() {
            self.annotate_node(element, filename);
        }

        let element_type = elements[0].resolved_ty.clone();
        if element_type == Type::Nope {
            return;
        }
        if let Some(mismatched) = elements
            .iter()
            .find(|element| element.resolved_ty != element_type)
        {
            self.report_error(
                format!(
                    "array element type '{}' does not match '{}'",
                    mismatched.resolved_ty, element_type
                ),
                filename,
                mismatched.start,
                mismatched.end,
            );
            return;
        }

        let mut lens = vec![Some(elements.len())];
        let base_type = match element_type {
            Type::Array {
                ty,
                lens: element_lens,
            } => {
                lens.extend(element_lens);
                *ty
            }
            ty => ty,
        };
        node.resolved_ty = Type::Array {
            ty: Box::new(base_type),
            lens,
        };
    }

    /// validates and annotates an array lookup.
    pub(super) fn annotate_subscript(
        &mut self,
        node: &mut ASTNode,
        expr: &mut ASTNode,
        index: &mut ASTNode,
        filename: &str,
    ) {
        self.annotate_node(expr, filename);
        self.annotate_node(index, filename);
        if expr.resolved_ty == Type::Nope || index.resolved_ty == Type::Nope {
            return;
        }
        if index.resolved_ty != Type::Integer {
            self.report_error(
                format!("array index must be 'int', found '{}'", index.resolved_ty),
                filename,
                index.start,
                index.end,
            );
            return;
        }

        let Type::Array { ty, lens } = &expr.resolved_ty else {
            self.report_error(
                format!("cannot subscript value of type '{}'", expr.resolved_ty),
                filename,
                expr.start,
                expr.end,
            );
            return;
        };
        if let (Some(Some(length)), ASTKind::Integer { value }) = (lens.first(), &index.kind)
            && (*value < 0 || *value as usize >= *length)
        {
            self.report_error(
                format!("array index {value} is outside the array length {length}"),
                filename,
                index.start,
                index.end,
            );
            return;
        }

        node.resolved_ty = if lens.len() > 1 {
            Type::Array {
                ty: ty.clone(),
                lens: lens[1..].to_vec(),
            }
        } else {
            (**ty).clone()
        };
    }

    /// resolves an identifier to a symbol or reports an error.
    pub(super) fn annotate_identifier(
        &mut self,
        node: &mut ASTNode,
        name: &str,
        symbol_idx: &mut Option<usize>,
        filename: &str,
    ) {
        if let Some(ty) = self.lookup_ty(name) {
            self.report_error(
                format!("expected value, found type '{}'", ty),
                filename,
                node.start,
                node.end,
            );
        } else if let Some(lookup_idx) = self.scopes.lookup_all_scopes(name) {
            node.resolved_ty = self.symbols[lookup_idx].ty.clone();
            *symbol_idx = Some(lookup_idx);
        } else {
            self.report_error(
                format!("unknown symbol '{}'", name),
                filename,
                node.start,
                node.end,
            );
        }
    }

    /// annotates a binary expression and validates its operands.
    pub(super) fn annotate_binary_expression(
        &mut self,
        node: &mut ASTNode,
        lhs: &mut ASTNode,
        rhs: &mut ASTNode,
        op: &TokenKind,
        filename: &str,
    ) {
        self.annotate_node(lhs, filename);
        self.annotate_node(rhs, filename);

        if lhs.resolved_ty == Type::Nope || rhs.resolved_ty == Type::Nope {
            return;
        }

        let is_arith_op = *op == TokenKind::Plus
            || *op == TokenKind::Minus
            || *op == TokenKind::Star
            || *op == TokenKind::Slash;

        let is_int = lhs.resolved_ty == Type::Integer && rhs.resolved_ty == Type::Integer;

        if is_int && *op == TokenKind::Percent {
            node.resolved_ty = Type::Integer;
            return;
        }

        let is_numeric = (lhs.resolved_ty == Type::Integer || lhs.resolved_ty == Type::Float)
            && (rhs.resolved_ty == Type::Integer || rhs.resolved_ty == Type::Float);

        if is_numeric && is_arith_op {
            node.resolved_ty = if lhs.resolved_ty == Type::Float && rhs.resolved_ty == Type::Float {
                Type::Float
            } else {
                Type::Integer
            };

            if matches!(op, TokenKind::Slash)
                && match rhs.kind {
                    ASTKind::Integer { value } => value == 0,
                    _ => false,
                }
            {
                self.report_error("cannot divide by 0", filename, node.start, node.end);
            }
            return;
        }

        let is_logical_op = *op == TokenKind::AndAnd || *op == TokenKind::OrOr;
        let is_boolean = lhs.resolved_ty == Type::Boolean && rhs.resolved_ty == Type::Boolean;

        if is_logical_op && is_boolean {
            node.resolved_ty = Type::Boolean;
            return;
        }

        let is_comparison_equality = *op == TokenKind::EqualEqual || *op == TokenKind::BangEqual;
        if is_comparison_equality {
            node.resolved_ty = Type::Boolean;
            return;
        }

        let is_comparison_relation = *op == TokenKind::LessEqual
            || *op == TokenKind::LessThan
            || *op == TokenKind::MoreEqual
            || *op == TokenKind::MoreThan;
        if is_comparison_relation && is_numeric {
            node.resolved_ty = Type::Boolean;
            return;
        }

        let is_string_concat = (lhs.resolved_ty == Type::String || rhs.resolved_ty == Type::String)
            && *op == TokenKind::Plus;
        if is_string_concat {
            node.resolved_ty = Type::String;
            return;
        }

        self.report_error(
            format!(
                "unsupported binary expression '{}' for operands '{}' and '{}'",
                op.as_operator_string(),
                lhs.resolved_ty,
                rhs.resolved_ty
            ),
            filename,
            node.start,
            node.end,
        );
    }

    /// annotates a unary expression and validates its operand.
    pub(super) fn annotate_unary_expression(
        &mut self,
        node: &mut ASTNode,
        expr: &mut ASTNode,
        op: &TokenKind,
        filename: &str,
    ) {
        self.annotate_node(expr, filename);
        if expr.resolved_ty == Type::Nope {
            return;
        }

        let is_numeric = expr.resolved_ty == Type::Integer || expr.resolved_ty == Type::Float;
        let is_sign_op = *op == TokenKind::Plus || *op == TokenKind::Minus;
        let is_boolean = expr.resolved_ty == Type::Boolean;

        if is_numeric && is_sign_op || is_boolean && *op == TokenKind::Bang {
            node.resolved_ty = expr.resolved_ty.clone();
            return;
        }

        self.report_error(
            format!(
                "unsupported unary expression '{}', of operand '{}'",
                op.as_operator_string(),
                expr.resolved_ty,
            ),
            filename,
            node.start,
            node.end,
        );
    }

    /// validates and annotates a function call.
    pub(super) fn annotate_function_call(
        &mut self,
        node: &mut ASTNode,
        expr: &mut ASTNode,
        params: &mut [Box<ASTNode>],
        filename: &str,
    ) {
        self.annotate_node(expr, filename);

        if expr.resolved_ty == Type::Nope {
            return;
        }

        let (function_return_ty, function_param_tys) = match &expr.resolved_ty {
            Type::Function {
                return_ty: ret_type,
                param_types: param_type,
            } => (ret_type, param_type),
            _ => {
                self.report_error(
                    format!("value of type '{}' cannot be called", expr.resolved_ty),
                    filename,
                    expr.start,
                    expr.end,
                );
                return;
            }
        };

        node.resolved_ty = (**function_return_ty).clone();

        if params.len() != function_param_tys.len() {
            self.report_error(
                format!(
                    "expected {} parameters, found {}",
                    function_param_tys.len(),
                    params.len()
                ),
                filename,
                expr.start,
                expr.end,
            );
            return;
        }

        for (index, param) in params.iter_mut().enumerate() {
            self.annotate_node(param, filename);
            let param_type = param.resolved_ty.clone();

            if param_type == Type::Nope {
                continue;
            }

            if param_type != function_param_tys[index] {
                self.report_error(
                    format!(
                        "cannot assign '{}' to parameter of type '{}'",
                        param_type, function_param_tys[index]
                    ),
                    filename,
                    param.start,
                    param.end,
                );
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
        self.annotate_node(var, filename);

        if let Identifier { name, symbol_idx } = &mut var.kind {
            if let Some(ty) = self.lookup_ty(name) {
                self.report_error(
                    format!("expected symbol, found type '{}'", ty),
                    filename,
                    var.start,
                    var.end,
                );
            } else if let Some(lookup) = self.scopes.lookup_all_scopes(name) {
                *symbol_idx = Some(lookup);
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

        if let SubscriptExpression {
            expr: subscript_expr,
            ..
        } = &mut var.kind
            && let Identifier { name, symbol_idx } = &mut subscript_expr.kind
        {
            if let Some(ty) = self.lookup_ty(name) {
                self.report_error(
                    format!("expected symbol, found type '{}'", ty),
                    filename,
                    var.start,
                    var.end,
                );
            } else if let Some(lookup) = self.scopes.lookup_all_scopes(name) {
                *symbol_idx = Some(lookup);
                self.annotate_node(expr, filename);
                if expr.resolved_ty == Type::Nope {
                    return;
                }

                if !matches!(&self.symbols[lookup].ty, Type::Array { .. }) {
                    self.diagnostics.push(Diagnostic::new(
                        format!(
                            "cannot perform subscript on symbol of type '{}'",
                            expr.resolved_ty
                        ),
                        filename,
                        expr.start,
                        expr.end,
                    ));
                }

                if self.symbols[lookup].constant {
                    self.report_error(
                        format!("cannot mutate immutable array '{}'", name),
                        filename,
                        node.start,
                        node.end,
                    );
                }

                let var_type = self.symbols[lookup].ty.clone();
                let slot_type = match &var_type {
                    Type::Array { ty, lens } => {
                        if lens.len() == 1 {
                            (**ty).clone()
                        } else {
                            Type::Array {
                                ty: ty.clone(),
                                lens: Vec::from(&lens[1..]),
                            }
                        }
                    }
                    _ => unreachable!(),
                };

                if expr.resolved_ty != slot_type {
                    self.report_error(
                        format!(
                            "cannot assign '{}' to slot of type '{}'",
                            expr.resolved_ty, var_type
                        ),
                        filename,
                        node.start,
                        node.end,
                    );
                }

                node.resolved_ty = slot_type;
            } else {
                self.report_error(
                    format!("symbol '{}' is undefined", name),
                    filename,
                    var.start,
                    var.end,
                );

                self.annotate_node(expr, filename);
            }
        }
    }
}
