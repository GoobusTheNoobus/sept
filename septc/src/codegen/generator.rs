//! provides low level machine code generation through LLVM

use std::collections::HashMap;

use inkwell::{
    AddressSpace,
    basic_block::BasicBlock,
    builder::Builder,
    context::Context,
    module::Module,
    types::{BasicType, BasicTypeEnum},
    values::{FunctionValue, PointerValue},
};

use crate::{
    ast::{ASTKind, program::ASTProgram},
    sema::{sema_type::Type, symbol::Symbol},
};

/// errors are not handled through a list of diagnostics, since code generation is meant to process error-free code
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeGenError {
    message: String,
}

impl CodeGenError {
    pub(super) fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl std::fmt::Display for CodeGenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CodeGenError {}

pub struct CodeGenerator<'ctx> {
    pub(super) context: &'ctx Context,
    pub(super) builder: Builder<'ctx>,
    pub(super) module: Module<'ctx>,

    pub(super) variables: HashMap<usize, PointerValue<'ctx>>,
    pub(super) functions: HashMap<usize, FunctionValue<'ctx>>,
    pub(super) function_names: HashMap<usize, String>,
    pub(super) current_function: Option<FunctionValue<'ctx>>,
    pub(super) string_counter: usize,
}

impl<'ctx> CodeGenerator<'ctx> {
    /// creates a code generator from LLVM context
    pub fn new(context: &'ctx Context, filename: &str) -> Self {
        Self {
            context,
            builder: context.create_builder(),
            module: context.create_module(filename),
            variables: HashMap::new(),
            functions: HashMap::new(),
            function_names: HashMap::new(),
            current_function: None,
            string_counter: 0,
        }
    }

    /// generates machine code. This compatibility entry point creates no input;
    /// use `generate_code_for` for an AST program.
    pub fn generate_code(&mut self) {}

    /// generates LLVM IR for a semantically analyzed AST program.
    pub fn generate_code_for(
        &mut self,
        program: &ASTProgram,
        symbols: &[Symbol],
    ) -> Result<(), CodeGenError> {
        self.generate_ir(program, symbols)
    }

    /// generates LLVM IR for a semantically analyzed AST program.
    pub fn generate_ir(
        &mut self,
        program: &ASTProgram,
        symbols: &[Symbol],
    ) -> Result<(), CodeGenError> {
        self.declare_functions(program, symbols)?;

        let main_type = self.context.i32_type().fn_type(&[], false);
        let main = self.module.add_function("main", main_type, None);
        let entry = self.context.append_basic_block(main, "entry");
        self.builder.position_at_end(entry);
        self.current_function = Some(main);

        for node in &program.nodes {
            if !matches!(node.kind, ASTKind::FunctionDefinition { .. }) {
                self.generate_stm_ir(node, symbols)?;
            }
        }

        if self
            .current_block()
            .is_some_and(|block| !self.basic_block_is_terminated(block))
        {
            self.builder
                .build_return(Some(&self.context.i32_type().const_int(0, false)))
                .map_err(|err| CodeGenError::new(err.to_string()))?;
        }

        self.current_function = None;
        self.generate_function_bodies(program, symbols)
    }

    /// returns the LLVM module containing the generated IR.
    pub fn module(&self) -> &Module<'ctx> {
        &self.module
    }

    /// verifies the generated LLVM module.
    pub fn verify(&self) -> Result<(), CodeGenError> {
        self.module
            .verify()
            .map_err(|err| CodeGenError::new(err.to_string()))
    }

    /// formats the generated LLVM module as text.
    pub fn to_string(&self) -> String {
        self.module.print_to_string().to_string()
    }

    pub(super) fn get_or_declare_function(
        &mut self,
        name: &str,
        function_type: inkwell::types::FunctionType<'ctx>,
    ) -> FunctionValue<'ctx> {
        if let Some(function) = self.module.get_function(name) {
            function
        } else {
            self.module.add_function(name, function_type, None)
        }
    }

    pub(super) fn get_llvm_type(&self, ty: &Type) -> Result<BasicTypeEnum<'ctx>, CodeGenError> {
        match ty {
            Type::Integer => Ok(self.context.i32_type().into()),
            Type::Float => Ok(self.context.f64_type().into()),
            Type::Boolean => Ok(self.context.bool_type().into()),
            Type::String => Ok(self.context.ptr_type(AddressSpace::default()).into()),
            Type::Array { ty, lens } => {
                let mut array_type = self.get_llvm_type(ty)?;
                for length in lens.iter().rev() {
                    let Some(length) = length else {
                        return Err(CodeGenError::new(
                            "array length is not known at compile time",
                        ));
                    };
                    let length = u32::try_from(*length)
                        .map_err(|_| CodeGenError::new("array length is too large"))?;
                    array_type = array_type.array_type(length).into();
                }
                Ok(array_type)
            }
            Type::VoidType | Type::Nope => Err(CodeGenError::new(format!(
                "unsupported LLVM storage type '{ty}'"
            ))),
            Type::Function { .. } => Err(CodeGenError::new(
                "function values are not supported as variables",
            )),
        }
    }

    pub(super) fn current_block(&self) -> Option<BasicBlock<'ctx>> {
        self.builder.get_insert_block()
    }

    pub(super) fn basic_block_is_terminated(&self, block: BasicBlock<'ctx>) -> bool {
        block.get_terminator().is_some()
    }
}
