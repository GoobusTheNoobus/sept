//! codegen submodule - provides helper functions for generating IR for statements

use inkwell::{
    AddressSpace,
    types::{BasicMetadataTypeEnum, BasicTypeEnum},
    values::BasicValueEnum,
};

use crate::{
    ast::{ASTKind, ASTNode, program::ASTProgram},
    codegen::generator::{CodeGenError, CodeGenerator},
    sema::{sema_type::Type, symbol::Symbol},
};

impl<'ctx> CodeGenerator<'ctx> {
    fn generate_log(&mut self, expr: &ASTNode, symbols: &[Symbol]) -> Result<(), CodeGenError> {
        let value = self.generate_expr_ir(expr, symbols)?;
        let format = match expr.resolved_ty {
            Type::Integer => "%d\n",
            Type::Float => "%f\n",
            Type::Boolean => "%d\n",
            Type::String => "%s\n",
            _ => return Err(CodeGenError::new("cannot log this type")),
        };

        let format_ptr = self.generate_string(format)?;
        let printf_type = self.context.i32_type().fn_type(
            &[self.context.ptr_type(AddressSpace::default()).into()],
            true,
        );
        let printf = self.get_or_declare_function("printf", printf_type);

        let argument: BasicValueEnum = match value {
            BasicValueEnum::IntValue(value) if expr.resolved_ty == Type::Boolean => {
                let widened = self
                    .builder
                    .build_int_z_extend(value, self.context.i32_type(), "boolint")
                    .map_err(|err| CodeGenError::new(err.to_string()))?;
                widened.into()
            }
            value => value,
        };

        self.builder
            .build_call(printf, &[format_ptr.into(), argument.into()], "printf_call")
            .map_err(|err| CodeGenError::new(err.to_string()))?;
        Ok(())
    }

    pub(super) fn declare_functions(
        &mut self,
        program: &ASTProgram,
        symbols: &[Symbol],
    ) -> Result<(), CodeGenError> {
        for node in &program.nodes {
            if let ASTKind::FunctionDefinition {
                expr,
                params: _,
                annotated_type: _,
                body: _,
            } = &node.kind
            {
                let name = match &expr.kind {
                    ASTKind::Identifier { name, symbol_idx } => {
                        if let Some(idx) = symbol_idx {
                            self.function_names.insert(*idx, name.clone());
                        }
                        name.clone()
                    }
                    _ => continue,
                };

                let symbol_idx = match &expr.kind {
                    ASTKind::Identifier {
                        symbol_idx: Some(idx),
                        ..
                    } => *idx,
                    _ => continue,
                };

                let (return_ty, param_types) = match &symbols[symbol_idx].ty {
                    Type::Function {
                        return_ty: ret_type,
                        param_types: param_type,
                    } => (ret_type.as_ref(), param_type.as_slice()),
                    _ => continue,
                };

                let mut llvm_params = Vec::new();
                for param in param_types {
                    llvm_params.push(BasicMetadataTypeEnum::from(self.get_llvm_type(param)?));
                }

                let llvm_ret = match return_ty {
                    Type::VoidType | Type::Nope => None,
                    ty => Some(self.get_llvm_type(ty)?),
                };

                let function_type = if let Some(ret) = llvm_ret {
                    match ret {
                        BasicTypeEnum::IntType(int_type) => int_type.fn_type(&llvm_params, false),
                        BasicTypeEnum::FloatType(float_type) => {
                            float_type.fn_type(&llvm_params, false)
                        }
                        BasicTypeEnum::PointerType(pointer_type) => {
                            pointer_type.fn_type(&llvm_params, false)
                        }
                        _ => {
                            return Err(CodeGenError::new(format!(
                                "unsupported return type '{return_ty}'"
                            )));
                        }
                    }
                } else {
                    self.context.void_type().fn_type(&llvm_params, false)
                };

                let function = self.module.add_function(&(name + "$"), function_type, None);
                self.functions.insert(symbol_idx, function);
            }
        }
        Ok(())
    }

    pub(super) fn generate_function_bodies(
        &mut self,
        program: &ASTProgram,
        symbols: &[Symbol],
    ) -> Result<(), CodeGenError> {
        for node in &program.nodes {
            if let ASTKind::FunctionDefinition {
                expr, params, body, ..
            } = &node.kind
            {
                let symbol_idx = match &expr.kind {
                    ASTKind::Identifier {
                        symbol_idx: Some(idx),
                        ..
                    } => *idx,
                    _ => continue,
                };
                let function = match self.functions.get(&symbol_idx) {
                    Some(function) => *function,
                    None => continue,
                };

                let entry = self.context.append_basic_block(function, "entry");
                self.builder.position_at_end(entry);
                self.current_function = Some(function);

                for (index, param) in params.iter().enumerate() {
                    let param_symbol_idx = match &param.kind {
                        ASTKind::FunctionDefinitionParam { expr, .. } => match &expr.kind {
                            ASTKind::Identifier {
                                symbol_idx: Some(idx),
                                ..
                            } => *idx,
                            _ => continue,
                        },
                        _ => continue,
                    };
                    let param_type = self.get_llvm_type(&param.resolved_ty)?;
                    let allocation = self
                        .builder
                        .build_alloca(param_type, "param")
                        .map_err(|err| CodeGenError::new(err.to_string()))?;
                    let argument = function
                        .get_nth_param(index as u32)
                        .ok_or_else(|| CodeGenError::new("missing function argument"))?;
                    self.builder
                        .build_store(allocation, argument)
                        .map_err(|err| CodeGenError::new(err.to_string()))?;
                    self.variables.insert(param_symbol_idx, allocation);
                }

                if let Some(body) = body {
                    self.generate_stm_ir(body, symbols)?;
                }

                if self
                    .current_block()
                    .is_some_and(|block| !self.basic_block_is_terminated(block))
                {
                    let return_ty = match &symbols[symbol_idx].ty {
                        Type::Function {
                            return_ty: ret_type,
                            ..
                        } => ret_type.as_ref(),
                        _ => &Type::VoidType,
                    };
                    if *return_ty == Type::VoidType || *return_ty == Type::Nope {
                        self.builder
                            .build_return(None)
                            .map_err(|err| CodeGenError::new(err.to_string()))?;
                    }
                }
            }
        }

        self.current_function = None;
        Ok(())
    }

    /// generates LLVM IR from a node on the AST.
    pub(super) fn generate_stm_ir(
        &mut self,
        node: &ASTNode,
        symbols: &[Symbol],
    ) -> Result<(), CodeGenError> {
        match &node.kind {
            ASTKind::Block { nodes } => {
                for child in nodes {
                    if self
                        .current_block()
                        .is_some_and(|block| self.basic_block_is_terminated(block))
                    {
                        break;
                    }
                    self.generate_stm_ir(child, symbols)?;
                }
            }
            ASTKind::LogStatement { expr } => {
                self.generate_log(expr, symbols)?;
            }
            ASTKind::VarDeclarationStatement { var, expr, .. } => {
                let symbol_idx = match &var.kind {
                    ASTKind::Identifier {
                        symbol_idx: Some(idx),
                        ..
                    } => *idx,
                    n => {
                        return Err(CodeGenError::new(&format!(
                            "invalid variable declaration: {:#?}",
                            n
                        )));
                    }
                };
                let value = self.generate_expr_ir(expr, symbols)?;
                let value_type = self.get_llvm_type(&expr.resolved_ty)?;
                let allocation = self
                    .builder
                    .build_alloca(value_type, "var")
                    .map_err(|err| CodeGenError::new(err.to_string()))?;
                self.builder
                    .build_store(allocation, value)
                    .map_err(|err| CodeGenError::new(err.to_string()))?;
                self.variables.insert(symbol_idx, allocation);
            }
            ASTKind::VarAssignmentExpression { var, expr } => {
                let symbol_idx = match &var.kind {
                    ASTKind::Identifier {
                        symbol_idx: Some(idx),
                        ..
                    } => *idx,
                    _ => return Err(CodeGenError::new("invalid variable assignment")),
                };
                let pointer = *self
                    .variables
                    .get(&symbol_idx)
                    .ok_or_else(|| CodeGenError::new("unknown variable storage"))?;
                let value = self.generate_expr_ir(expr, symbols)?;
                self.builder
                    .build_store(pointer, value)
                    .map_err(|err| CodeGenError::new(err.to_string()))?;
            }
            ASTKind::Conditional {
                condition,
                if_block,
                else_block,
            } => {
                self.generate_conditional(condition, if_block, else_block.as_deref(), symbols)?;
            }
            ASTKind::WhileLoop { condition, block } => {
                self.generate_while(condition, block, symbols)?;
            }
            ASTKind::ReturnStatement { expr } => {
                if let Some(expr) = expr {
                    let value = self.generate_expr_ir(expr, symbols)?;
                    self.builder
                        .build_return(Some(&value))
                        .map_err(|err| CodeGenError::new(err.to_string()))?;
                } else {
                    self.builder
                        .build_return(None)
                        .map_err(|err| CodeGenError::new(err.to_string()))?;
                }
            }
            ASTKind::FunctionDefinition { .. } => {}
            ASTKind::Integer { .. }
            | ASTKind::Float { .. }
            | ASTKind::Boolean { .. }
            | ASTKind::String { .. }
            | ASTKind::Identifier { .. }
            | ASTKind::BinaryExpression { .. }
            | ASTKind::UnaryExpression { .. }
            | ASTKind::FunctionCall { .. } => {
                self.generate_expr_ir(node, symbols)?;
            }
            ASTKind::Error => return Err(CodeGenError::new("cannot generate code for error node")),
            kind => {
                return Err(CodeGenError::new(format!(
                    "unsupported statement kind: {kind:?}"
                )));
            }
        }
        Ok(())
    }

    pub(super) fn generate_conditional(
        &mut self,
        condition: &ASTNode,
        if_block: &ASTNode,
        else_block: Option<&ASTNode>,
        symbols: &[Symbol],
    ) -> Result<(), CodeGenError> {
        let function = self
            .current_function
            .ok_or_else(|| CodeGenError::new("conditional outside function"))?;
        let cond = self.generate_expr_ir(condition, symbols)?;
        let cond = match cond {
            BasicValueEnum::IntValue(value) => value,
            _ => return Err(CodeGenError::new("condition is not boolean")),
        };

        let then_block = self.context.append_basic_block(function, "if_then");
        let merge_block = self.context.append_basic_block(function, "if_merge");
        let else_block_ref =
            else_block.map(|_| self.context.append_basic_block(function, "if_else"));

        if let Some(else_entry) = else_block_ref {
            self.builder
                .build_conditional_branch(cond, then_block, else_entry)
                .map_err(|err| CodeGenError::new(err.to_string()))?;

            self.builder.position_at_end(then_block);
            self.generate_stm_ir(if_block, symbols)?;
            if let Some(current_block) = self.current_block()
                && !self.basic_block_is_terminated(current_block)
            {
                self.builder
                    .build_unconditional_branch(merge_block)
                    .map_err(|err| CodeGenError::new(err.to_string()))?;
            }

            self.builder.position_at_end(else_entry);
            self.generate_stm_ir(else_block.unwrap(), symbols)?;
            if let Some(current_block) = self.current_block()
                && !self.basic_block_is_terminated(current_block)
            {
                self.builder
                    .build_unconditional_branch(merge_block)
                    .map_err(|err| CodeGenError::new(err.to_string()))?;
            }
        } else {
            self.builder
                .build_conditional_branch(cond, then_block, merge_block)
                .map_err(|err| CodeGenError::new(err.to_string()))?;

            self.builder.position_at_end(then_block);
            self.generate_stm_ir(if_block, symbols)?;
            if let Some(current_block) = self.current_block()
                && !self.basic_block_is_terminated(current_block)
            {
                self.builder
                    .build_unconditional_branch(merge_block)
                    .map_err(|err| CodeGenError::new(err.to_string()))?;
            }
        }

        self.builder.position_at_end(merge_block);
        Ok(())
    }

    pub(super) fn generate_while(
        &mut self,
        condition: &ASTNode,
        block: &ASTNode,
        symbols: &[Symbol],
    ) -> Result<(), CodeGenError> {
        let function = self
            .current_function
            .ok_or_else(|| CodeGenError::new("loop outside function"))?;
        let cond_block = self.context.append_basic_block(function, "while_cond");
        let body_block = self.context.append_basic_block(function, "while_body");
        let after_block = self.context.append_basic_block(function, "while_after");

        self.builder
            .build_unconditional_branch(cond_block)
            .map_err(|err| CodeGenError::new(err.to_string()))?;
        self.builder.position_at_end(cond_block);
        let cond = match self.generate_expr_ir(condition, symbols)? {
            BasicValueEnum::IntValue(value) => value,
            _ => return Err(CodeGenError::new("loop condition is not boolean")),
        };
        self.builder
            .build_conditional_branch(cond, body_block, after_block)
            .map_err(|err| CodeGenError::new(err.to_string()))?;

        self.builder.position_at_end(body_block);
        self.generate_stm_ir(block, symbols)?;
        if let Some(current_block) = self.current_block()
            && !self.basic_block_is_terminated(current_block)
        {
            self.builder
                .build_unconditional_branch(cond_block)
                .map_err(|err| CodeGenError::new(err.to_string()))?;
        }

        self.builder.position_at_end(after_block);
        Ok(())
    }
}
