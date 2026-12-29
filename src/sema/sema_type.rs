//! representation and formatting of sept types.

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Nope,
    Integer,
    Float,
    Boolean,
    String,

    Function {
        return_ty: Box<Type>,
        param_types: Vec<Type>,
    },

    Array {
        ty: Box<Type>,
        lens: Vec<Option<usize>>,
    },

    VoidType,
}

impl std::fmt::Display for Type {
    /// formats a Sept type for source diagnostics.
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
            Self::Array { ty, lens } => {
                let mut lens_str = String::new();
                for len in lens {
                    match len {
                        None => lens_str += "[$nope]",
                        Some(len) => lens_str += &format!("[{}]", len),
                    };
                }
                write!(f, "{ty}{lens_str}")
            }
            Self::Function {
                return_ty,
                param_types: param_ty,
            } => {
                let mut operand_name = String::new();
                for i in 0..param_ty.len() {
                    operand_name += &param_ty[i].to_string();
                    if i != param_ty.len() - 1 {
                        operand_name += ", ";
                    }
                }

                write!(f, "({}) -> {}", operand_name, return_ty)
            }
        }
    }
}
