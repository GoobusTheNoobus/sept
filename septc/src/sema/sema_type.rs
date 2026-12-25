//! representation and formatting of sept types.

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
