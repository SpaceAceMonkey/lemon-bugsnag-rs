use std::fmt::{Display, Formatter, Result};

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub enum BsEnumEventErrorBinaryArch {
    X86,
    X86_64,
    Arm32,
    Arm64,
    Arm64e,
    Armv6,
    Armv7,
    Armv7f,
    Armv7k,
    Armv7s,
    Armv8,
    Amd64
}

impl Display for BsEnumEventErrorBinaryArch {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let output = format!("{:?}", self).to_lowercase();

        write!(f, "{}", output)
    }
}