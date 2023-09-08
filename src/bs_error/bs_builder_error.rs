use std::fmt::{Display, write};

pub enum BsBuilderError {
    MissingField(Vec<String>)
}

impl Display for BsBuilderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BsBuilderError::MissingField(fields) => {
                // ToDo: Is this the Rusty way of doing this? I want the index so I can
                // determine whether or not to add a comma.
                // Also, how costly is .cloned()? Probably not very, but it's worth
                // thinking about.
                let field_list_folded =
                    fields.iter().enumerate().fold(
                        "".to_string(),
                        |mut carry, (index, field)|{
                            if index > 0 {
                                carry.push_str(", ");
                            }

                            carry.push_str(field);

                            carry
                        }
                    );

                write!(f, "Struct is missing required field(s) {}", field_list_folded)
            },
        }
    }
}