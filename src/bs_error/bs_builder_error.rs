use std::fmt::{Display, write};

pub enum BsBuilderError {
    MissingField(Vec<String>)
}

impl Display for BsBuilderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BsBuilderError::MissingField(fields) => {
                write!(f, "Struct is missing required field(s) {}", fields.join(", "))
            },
        }
    }
}