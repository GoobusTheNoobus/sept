//! semantic analysis helpers for expressions.

use crate::{
    ast::{ASTKind, ASTNode},
    parse::token::TokenKind,
    sema::{analysis::Sema, sema_type::Type},
};

impl Sema {
    /// annotates an integer literal.
    pub(super) fn annotate_integer(&mut self, node: &mut ASTNode) {
        node.resolved_type = Type::Integer;
    }

    /// annotates a floating-point literal.
    pub(super) fn annotate_float(&mut self, node: &mut ASTNode) {
        node.resolved_type = Type::Float;
    }

    /// annotates a boolean literal.
    pub(super) fn annotate_boolean(&mut self, node: &mut ASTNode) {
        node.resolved_type = Type::Boolean;
    }

    /// annotates a string literal.
    pub(super) fn annotate_string(&mut self, node: &mut ASTNode) {
        node.resolved_type = Type::String;
    }

    /// resolves an identifier to a symbol or reports an error.
    pub(super) fn annotate_identifier(
        &mut self,
        node: &mut ASTNode,
        name: &str,
        symbol_idx: &mut Option<usize>,
        filename: &str,
    ) {
        if let Some(type_) = self.lookup_type(name) {
            self.report_error(
                format!("expected value, found type '{}'", type_),
                filename,
                node.start,
                node.end,
            );
        } else if let Some(lookup_idx) = self.scopes.lookup_all_scopes(name) {
            node.resolved_type = self.symbols[lookup_idx].type_.clone();
            println!("{}: {}", name, node.resolved_type);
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

        if lhs.resolved_type == Type::Nope || rhs.resolved_type == Type::Nope {
            return;
        }

        let is_arith_op = *op == TokenKind::Plus
            || *op == TokenKind::Minus
            || *op == TokenKind::Star
            || *op == TokenKind::Slash;

        let is_numeric = (lhs.resolved_type == Type::Integer || lhs.resolved_type == Type::Float)
            && (rhs.resolved_type == Type::Integer || rhs.resolved_type == Type::Float);

        if is_numeric && is_arith_op {
            node.resolved_type =
                if lhs.resolved_type == Type::Float && rhs.resolved_type == Type::Float {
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
        let is_boolean = lhs.resolved_type == Type::Boolean && rhs.resolved_type == Type::Boolean;

        if is_logical_op && is_boolean {
            node.resolved_type = Type::Boolean;
            return;
        }

        let is_comparison_equality = *op == TokenKind::EqualEqual || *op == TokenKind::BangEqual;
        if is_comparison_equality {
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

        self.report_error(
            format!(
                "unsupported binary expression '{}' for operands '{}' and '{}'",
                op.as_operator_string(),
                lhs.resolved_type,
                rhs.resolved_type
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
        if expr.resolved_type == Type::Nope {
            return;
        }

        let is_numeric = expr.resolved_type == Type::Integer || expr.resolved_type == Type::Float;
        let is_sign_op = *op == TokenKind::Plus || *op == TokenKind::Minus;
        let is_boolean = expr.resolved_type == Type::Boolean;

        if is_numeric && is_sign_op || is_boolean && *op == TokenKind::Bang {
            node.resolved_type = expr.resolved_type.clone();
            return;
        }

        self.report_error(
            format!(
                "unsupported unary expression '{}', of operand '{}'",
                op.as_operator_string(),
                expr.resolved_type,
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

        if expr.resolved_type == Type::Nope {
            return;
        }

        let (function_ret, function_param) = match &expr.resolved_type {
            Type::Function {
                ret_type,
                param_type,
            } => (ret_type, param_type),
            _ => {
                self.report_error(
                    format!("value of type '{}' cannot be called", expr.resolved_type),
                    filename,
                    expr.start,
                    expr.end,
                );
                return;
            }
        };

        node.resolved_type = (**function_ret).clone();

        if params.len() != function_param.len() {
            self.report_error(
                format!(
                    "expected {} parameters, found {}",
                    function_param.len(),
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
            let param_type = param.resolved_type.clone();

            if param_type == Type::Nope {
                continue;
            }

            if param_type != function_param[index] {
                self.report_error(
                    format!(
                        "cannot assign '{}' to parameter of type '{}'",
                        param_type, function_param[index]
                    ),
                    filename,
                    param.start,
                    param.end,
                );
            }
        }
    }
}
