//! codegen submodule - provides helper functions for generating IR for expressions

use inkwell::{
    AddressSpace,
    values::{BasicValueEnum, PointerValue},
};

use crate::{
    ast::{ASTKind, ASTNode},
    codegen::generator::{CodeGenError, CodeGenerator, PanicKind},
    parse::token::TokenKind,
    sema::{sema_type::Type, symbol::Symbol},
};

impl<'ctx> CodeGenerator<'ctx> {
    /// generates LLVM IR object from an expression node on the AST.
    pub(super) fn generate_expr_ir(
        &mut self,
        node: &ASTNode,
        symbols: &[Symbol],
    ) -> Result<BasicValueEnum<'ctx>, CodeGenError> {
        match &node.kind {
            ASTKind::Integer { value } => Ok(self
                .context
                .i32_type()
                .const_int(*value as u64, true)
                .into()),
            ASTKind::Float { value } => Ok(self.context.f64_type().const_float(*value).into()),
            ASTKind::Boolean { value } => Ok(self
                .context
                .bool_type()
                .const_int(if *value { 1 } else { 0 }, false)
                .into()),
            ASTKind::String { value } => Ok(self.generate_string(value)?.into()),

            ASTKind::ArrayLiteral { elements } => {
                self.generate_array_literal(node, elements, symbols)
            }
            ASTKind::SubscriptExpression { expr, index } => {
                let pointer = self.generate_subscript_pointer(expr, index, symbols)?;
                let llvm_type = self.get_llvm_type(&node.resolved_ty)?;
                Ok(self
                    .builder
                    .build_load(llvm_type, pointer, "array_element")
                    .map_err(|err| CodeGenError::new(err.to_string()))?)
            }

            ASTKind::Identifier {
                symbol_idx: Some(idx),
                ..
            } => {
                let pointer = *self
                    .variables
                    .get(idx)
                    .ok_or_else(|| CodeGenError::new("unknown variable storage"))?;
                let llvm_type = self.get_llvm_type(&node.resolved_ty)?;
                let value = self
                    .builder
                    .build_load(llvm_type, pointer, "load")
                    .map_err(|err| CodeGenError::new(err.to_string()))?;
                Ok(value)
            }
            ASTKind::Identifier { .. } => {
                Err(CodeGenError::new("identifier has no resolved symbol"))
            }

            ASTKind::UnaryExpression { expr, op } => self.generate_unary(expr, *op, symbols),
            ASTKind::BinaryExpression { lhs, rhs, op } => {
                self.generate_binary(lhs, rhs, *op, &node.resolved_ty, symbols)
            }
            ASTKind::VarAssignmentExpression { var, expr } => {
                if let ASTKind::Identifier { symbol_idx, .. } = &var.kind {
                    let pointer = *self
                        .variables
                        .get(&symbol_idx.unwrap())
                        .ok_or_else(|| CodeGenError::new("unknown variable storage"))?;
                    let value = self.generate_expr_ir(expr, symbols)?;
                    self.builder
                        .build_store(pointer, value)
                        .map_err(|err| CodeGenError::new(err.to_string()))?;

                    Ok(value)
                } else if let ASTKind::SubscriptExpression { expr: array, index } = &var.kind {
                    let pointer = self.generate_subscript_pointer(array, index, symbols)?;
                    let value = self.generate_expr_ir(expr, symbols)?;

                    self.builder
                        .build_store(pointer, value)
                        .map_err(|err| CodeGenError::new(err.to_string()))?;

                    Ok(value)
                } else {
                    unreachable!()
                }
            }
            ASTKind::FunctionCall { expr, params } => {
                self.generate_function_call(expr, params.as_slice(), &node.resolved_ty, symbols)
            }
            _ => Err(CodeGenError::new(format!(
                "unsupported expression kind: {:?}",
                node.kind
            ))),
        }
    }

    fn generate_unary(
        &mut self,
        expr: &ASTNode,
        op: TokenKind,
        symbols: &[Symbol],
    ) -> Result<BasicValueEnum<'ctx>, CodeGenError> {
        let value = self.generate_expr_ir(expr, symbols)?;
        match op {
            TokenKind::Plus => Ok(value),
            TokenKind::Minus => match value {
                BasicValueEnum::IntValue(value) => Ok(self
                    .builder
                    .build_int_neg(value, "neg")
                    .map_err(|err| CodeGenError::new(err.to_string()))?
                    .into()),
                BasicValueEnum::FloatValue(value) => Ok(self
                    .builder
                    .build_float_neg(value, "neg")
                    .map_err(|err| CodeGenError::new(err.to_string()))?
                    .into()),
                _ => Err(CodeGenError::new("cannot negate this value")),
            },
            TokenKind::Bang => match value {
                BasicValueEnum::IntValue(value) => Ok(self
                    .builder
                    .build_not(value, "not")
                    .map_err(|err| CodeGenError::new(err.to_string()))?
                    .into()),
                _ => Err(CodeGenError::new("cannot negate this value")),
            },
            _ => Err(CodeGenError::new("unsupported unary operator")),
        }
    }

    fn generate_binary(
        &mut self,
        lhs: &ASTNode,
        rhs: &ASTNode,
        op: TokenKind,
        result_type: &Type,
        symbols: &[Symbol],
    ) -> Result<BasicValueEnum<'ctx>, CodeGenError> {
        let lhs_value = self.generate_expr_ir(lhs, symbols)?;
        let rhs_value = self.generate_expr_ir(rhs, symbols)?;

        if op == TokenKind::Percent
            && (lhs.resolved_ty == Type::Integer && rhs.resolved_ty == Type::Integer)
        {
            let value = self
                .builder
                .build_int_signed_rem(
                    lhs_value.into_int_value(),
                    rhs_value.into_int_value(),
                    "rem",
                )
                .map_err(|err| CodeGenError::new(err.to_string()))?;
            return Ok(value.into());
        }

        if op == TokenKind::Plus
            && (lhs.resolved_ty == Type::String || rhs.resolved_ty == Type::String)
        {
            let lhs_ptr = match lhs_value {
                BasicValueEnum::PointerValue(value) => value,
                _ => return Err(CodeGenError::new("string operand is not a pointer")),
            };
            let rhs_ptr = match rhs_value {
                BasicValueEnum::PointerValue(value) => value,
                _ => return Err(CodeGenError::new("string operand is not a pointer")),
            };
            return Ok(self.generate_string_concat(lhs_ptr, rhs_ptr)?.into());
        }

        match (lhs_value, rhs_value) {
            (BasicValueEnum::IntValue(lhs), BasicValueEnum::IntValue(rhs)) => {
                let value = match op {
                    TokenKind::Plus => self.builder.build_int_add(lhs, rhs, "add"),
                    TokenKind::Minus => self.builder.build_int_sub(lhs, rhs, "sub"),
                    TokenKind::Star => self.builder.build_int_mul(lhs, rhs, "mul"),
                    TokenKind::Slash => {
                        let is_zero = self
                            .builder
                            .build_int_compare(
                                inkwell::IntPredicate::EQ,
                                rhs,
                                rhs.get_type().const_zero(),
                                "division_by_zero",
                            )
                            .map_err(|err| CodeGenError::new(err.to_string()))?;
                        self.panic_if(is_zero, "division_by_zero", PanicKind::DivisionByZero)?;
                        self.builder.build_int_signed_div(lhs, rhs, "div")
                    }
                    TokenKind::AndAnd => self.builder.build_and(lhs, rhs, "and"),
                    TokenKind::OrOr => self.builder.build_or(lhs, rhs, "or"),
                    TokenKind::EqualEqual => {
                        self.builder
                            .build_int_compare(inkwell::IntPredicate::EQ, lhs, rhs, "eq")
                    }
                    TokenKind::BangEqual => {
                        self.builder
                            .build_int_compare(inkwell::IntPredicate::NE, lhs, rhs, "ne")
                    }
                    TokenKind::LessThan => {
                        self.builder
                            .build_int_compare(inkwell::IntPredicate::SLT, lhs, rhs, "lt")
                    }
                    TokenKind::LessEqual => {
                        self.builder
                            .build_int_compare(inkwell::IntPredicate::SLE, lhs, rhs, "le")
                    }
                    TokenKind::MoreThan => {
                        self.builder
                            .build_int_compare(inkwell::IntPredicate::SGT, lhs, rhs, "gt")
                    }
                    TokenKind::MoreEqual => {
                        self.builder
                            .build_int_compare(inkwell::IntPredicate::SGE, lhs, rhs, "ge")
                    }
                    _ => return Err(CodeGenError::new("unsupported integer binary operator")),
                }
                .map_err(|err| CodeGenError::new(err.to_string()))?;
                let _ = result_type;
                Ok(value.into())
            }
            (BasicValueEnum::FloatValue(lhs), BasicValueEnum::FloatValue(rhs)) => match op {
                TokenKind::Plus => Ok(self
                    .builder
                    .build_float_add(lhs, rhs, "fadd")
                    .map_err(|err| CodeGenError::new(err.to_string()))?
                    .into()),
                TokenKind::Minus => Ok(self
                    .builder
                    .build_float_sub(lhs, rhs, "fsub")
                    .map_err(|err| CodeGenError::new(err.to_string()))?
                    .into()),
                TokenKind::Star => Ok(self
                    .builder
                    .build_float_mul(lhs, rhs, "fmul")
                    .map_err(|err| CodeGenError::new(err.to_string()))?
                    .into()),
                TokenKind::Slash => {
                    let is_zero = self
                        .builder
                        .build_float_compare(
                            inkwell::FloatPredicate::OEQ,
                            rhs,
                            rhs.get_type().const_zero(),
                            "division_by_zero",
                        )
                        .map_err(|err| CodeGenError::new(err.to_string()))?;
                    self.panic_if(is_zero, "division_by_zero", PanicKind::DivisionByZero)?;
                    Ok(self
                        .builder
                        .build_float_div(lhs, rhs, "fdiv")
                        .map_err(|err| CodeGenError::new(err.to_string()))?
                        .into())
                }
                TokenKind::EqualEqual => Ok(self
                    .builder
                    .build_float_compare(inkwell::FloatPredicate::OEQ, lhs, rhs, "feq")
                    .map_err(|err| CodeGenError::new(err.to_string()))?
                    .into()),
                TokenKind::BangEqual => Ok(self
                    .builder
                    .build_float_compare(inkwell::FloatPredicate::ONE, lhs, rhs, "fne")
                    .map_err(|err| CodeGenError::new(err.to_string()))?
                    .into()),
                TokenKind::LessThan => Ok(self
                    .builder
                    .build_float_compare(inkwell::FloatPredicate::OLT, lhs, rhs, "flt")
                    .map_err(|err| CodeGenError::new(err.to_string()))?
                    .into()),
                TokenKind::LessEqual => Ok(self
                    .builder
                    .build_float_compare(inkwell::FloatPredicate::OLE, lhs, rhs, "fle")
                    .map_err(|err| CodeGenError::new(err.to_string()))?
                    .into()),
                TokenKind::MoreThan => Ok(self
                    .builder
                    .build_float_compare(inkwell::FloatPredicate::OGT, lhs, rhs, "fgt")
                    .map_err(|err| CodeGenError::new(err.to_string()))?
                    .into()),
                TokenKind::MoreEqual => Ok(self
                    .builder
                    .build_float_compare(inkwell::FloatPredicate::OGE, lhs, rhs, "fge")
                    .map_err(|err| CodeGenError::new(err.to_string()))?
                    .into()),
                _ => Err(CodeGenError::new("unsupported float binary operator")),
            },
            _ => Err(CodeGenError::new("unsupported binary operand types")),
        }
    }

    fn generate_function_call(
        &mut self,
        expr: &ASTNode,
        params: &[ASTNode],
        result_type: &Type,
        symbols: &[Symbol],
    ) -> Result<BasicValueEnum<'ctx>, CodeGenError> {
        let (name, symbol_idx) = match &expr.kind {
            ASTKind::Identifier { name, symbol_idx } => (name.as_str(), *symbol_idx),
            _ => return Err(CodeGenError::new("only named function calls are supported")),
        };

        let mut arguments = Vec::new();
        for param in params {
            arguments.push(self.generate_expr_ir(param, symbols)?.into());
        }

        if name == "puts" || name == "println" {
            let puts = self.get_or_declare_function(
                "puts",
                self.context.i32_type().fn_type(
                    &[self.context.ptr_type(AddressSpace::default()).into()],
                    false,
                ),
            );
            let call = self
                .builder
                .build_call(puts, &arguments, "puts_call")
                .map_err(|err| CodeGenError::new(err.to_string()))?;
            return Ok(call
                .try_as_basic_value()
                .basic()
                .unwrap_or_else(|| self.context.i32_type().const_int(0, false).into()));
        }

        let symbol_idx =
            symbol_idx.ok_or_else(|| CodeGenError::new("function call has no resolved symbol"))?;
        let function = *self
            .functions
            .get(&symbol_idx)
            .ok_or_else(|| CodeGenError::new(format!("unknown function '{name}'")))?;
        let call = self
            .builder
            .build_call(function, &arguments, "call")
            .map_err(|err| CodeGenError::new(err.to_string()))?;
        match call.try_as_basic_value().basic() {
            Some(value) => Ok(value),
            None => Ok(match result_type {
                Type::Integer => self.context.i32_type().const_int(0, false).into(),
                Type::Float => self.context.f64_type().const_float(0.0).into(),
                Type::Boolean => self.context.bool_type().const_int(0, false).into(),
                Type::String => self
                    .context
                    .ptr_type(AddressSpace::default())
                    .const_null()
                    .into(),
                _ => self.context.i32_type().const_int(0, false).into(),
            }),
        }
    }

    fn generate_array_literal(
        &mut self,
        node: &ASTNode,
        elements: &[ASTNode],
        symbols: &[Symbol],
    ) -> Result<BasicValueEnum<'ctx>, CodeGenError> {
        let array_type = self.get_llvm_type(&node.resolved_ty)?;
        let allocation = self
            .builder
            .build_alloca(array_type, "array_literal")
            .map_err(|err| CodeGenError::new(err.to_string()))?;
        let zero = self.context.i32_type().const_zero();

        for (index, element) in elements.iter().enumerate() {
            let index = self.context.i32_type().const_int(index as u64, false);
            let pointer = unsafe {
                self.builder
                    .build_gep(array_type, allocation, &[zero, index], "array_init_element")
            }
            .map_err(|err| CodeGenError::new(err.to_string()))?;
            let value = self.generate_expr_ir(element, symbols)?;
            self.builder
                .build_store(pointer, value)
                .map_err(|err| CodeGenError::new(err.to_string()))?;
        }

        self.builder
            .build_load(array_type, allocation, "array_literal_value")
            .map_err(|err| CodeGenError::new(err.to_string()))
    }

    fn generate_array_pointer(
        &mut self,
        expr: &ASTNode,
        symbols: &[Symbol],
    ) -> Result<PointerValue<'ctx>, CodeGenError> {
        match &expr.kind {
            ASTKind::Identifier {
                symbol_idx: Some(index),
                ..
            } => self
                .variables
                .get(index)
                .copied()
                .ok_or_else(|| CodeGenError::new("unknown variable storage")),
            ASTKind::SubscriptExpression { expr, index } => {
                self.generate_subscript_pointer(expr, index, symbols)
            }
            _ => {
                let value = self.generate_expr_ir(expr, symbols)?;
                let llvm_type = self.get_llvm_type(&expr.resolved_ty)?;
                let allocation = self
                    .builder
                    .build_alloca(llvm_type, "array_temporary")
                    .map_err(|err| CodeGenError::new(err.to_string()))?;
                self.builder
                    .build_store(allocation, value)
                    .map_err(|err| CodeGenError::new(err.to_string()))?;
                Ok(allocation)
            }
        }
    }

    pub(super) fn generate_subscript_pointer(
        &mut self,
        expr: &ASTNode,
        index: &ASTNode,
        symbols: &[Symbol],
    ) -> Result<PointerValue<'ctx>, CodeGenError> {
        let array_type = self.get_llvm_type(&expr.resolved_ty)?;
        let array_pointer = self.generate_array_pointer(expr, symbols)?;
        let index = self.generate_expr_ir(index, symbols)?;
        let index = match index {
            BasicValueEnum::IntValue(index) => index,
            _ => return Err(CodeGenError::new("array index is not an integer")),
        };
        let length = match &expr.resolved_ty {
            Type::Array { lens, .. } => lens
                .first()
                .and_then(|length| *length)
                .ok_or_else(|| CodeGenError::new("array length is not known at compile time"))?,
            _ => return Err(CodeGenError::new("subscripted expression is not an array")),
        };
        let in_bounds = self
            .builder
            .build_int_compare(
                inkwell::IntPredicate::ULT,
                index,
                index.get_type().const_int(length as u64, false),
                "array_index_in_bounds",
            )
            .map_err(|err| CodeGenError::new(err.to_string()))?;
        let out_of_bounds = self
            .builder
            .build_not(in_bounds, "array_index_out_of_bounds")
            .map_err(|err| CodeGenError::new(err.to_string()))?;
        self.panic_if(out_of_bounds, "array_bounds", PanicKind::ArrayBounds)?;
        let zero = self.context.i32_type().const_zero();
        unsafe {
            self.builder.build_gep(
                array_type,
                array_pointer,
                &[zero, index],
                "array_element_ptr",
            )
        }
        .map_err(|err| CodeGenError::new(err.to_string()))
    }

    pub(super) fn generate_string(
        &mut self,
        value: &str,
    ) -> Result<PointerValue<'ctx>, CodeGenError> {
        let name = format!(".septstr{}", self.string_counter);
        self.string_counter += 1;
        let bytes = value.as_bytes();
        let mut with_nul = bytes.to_vec();
        with_nul.push(0);
        let array = self.context.const_string(&with_nul, false);
        let global = self.module.add_global(array.get_type(), None, &name);
        global.set_initializer(&array);
        let zero = self.context.i32_type().const_int(0, false);
        let pointer = unsafe {
            self.builder.build_gep(
                array.get_type(),
                global.as_pointer_value(),
                &[zero, zero],
                "string_ptr",
            )
        }
        .map_err(|err| CodeGenError::new(err.to_string()))?;
        Ok(pointer)
    }

    fn generate_string_concat(
        &mut self,
        lhs: PointerValue<'ctx>,
        rhs: PointerValue<'ctx>,
    ) -> Result<PointerValue<'ctx>, CodeGenError> {
        let ptr_type = self.context.ptr_type(AddressSpace::default());
        let i64 = self.context.i64_type();
        let strlen = self.get_or_declare_function("strlen", i64.fn_type(&[ptr_type.into()], false));
        let malloc = self.get_or_declare_function("malloc", ptr_type.fn_type(&[i64.into()], false));
        let strcpy = self.get_or_declare_function(
            "strcpy",
            ptr_type.fn_type(&[ptr_type.into(), ptr_type.into()], false),
        );
        let strcat = self.get_or_declare_function(
            "strcat",
            ptr_type.fn_type(&[ptr_type.into(), ptr_type.into()], false),
        );

        let left_len = self
            .builder
            .build_call(strlen, &[lhs.into()], "left_len")
            .map_err(|err| CodeGenError::new(err.to_string()))?
            .try_as_basic_value()
            .basic()
            .ok_or_else(|| CodeGenError::new("strlen returned no value"))?
            .into_int_value();
        let right_len = self
            .builder
            .build_call(strlen, &[rhs.into()], "right_len")
            .map_err(|err| CodeGenError::new(err.to_string()))?
            .try_as_basic_value()
            .basic()
            .ok_or_else(|| CodeGenError::new("strlen returned no value"))?
            .into_int_value();
        let total = self
            .builder
            .build_int_add(left_len, right_len, "concat_len")
            .map_err(|err| CodeGenError::new(err.to_string()))?;
        let total = self
            .builder
            .build_int_add(total, i64.const_int(1, false), "concat_size")
            .map_err(|err| CodeGenError::new(err.to_string()))?;
        let allocation = self
            .builder
            .build_call(malloc, &[total.into()], "concat_alloc")
            .map_err(|err| CodeGenError::new(err.to_string()))?
            .try_as_basic_value()
            .basic()
            .ok_or_else(|| CodeGenError::new("malloc returned no value"))?
            .into_pointer_value();
        self.builder
            .build_call(strcpy, &[allocation.into(), lhs.into()], "concat_copy")
            .map_err(|err| CodeGenError::new(err.to_string()))?;
        self.builder
            .build_call(strcat, &[allocation.into(), rhs.into()], "concat_append")
            .map_err(|err| CodeGenError::new(err.to_string()))?;
        Ok(allocation)
    }
}
