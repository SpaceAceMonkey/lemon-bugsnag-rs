use std::fmt::{Display, Formatter, Result};

use serde::Serialize;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BinaryArch {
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

impl Display for BinaryArch {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let output = format!("{:?}", self).to_lowercase();

        write!(f, "{}", output)
    }
}

impl Serialize for BinaryArch {
    fn serialize<S>(&self, serializer: S) -> std::prelude::v1::Result<S::Ok, S::Error>
    where
        S: serde::Serializer
    {
        let output = format!("{:?}", self).to_lowercase();

        serializer.serialize_str(&output)
    }
}