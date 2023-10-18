use std::fmt::{Display, write};

#[derive(Debug)]
pub enum BsEnumBuilderError {
    MissingField(Vec<String>)
}

impl Display for BsEnumBuilderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BsEnumBuilderError::MissingField(fields) => {
                write!(f, "Struct is missing required field(s) {}", fields.join(", "))
            },
        }
    }
}