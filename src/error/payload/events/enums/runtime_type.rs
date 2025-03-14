use std::fmt::{Display, Formatter, Result};

use serde::Serialize;

enum Lorem {
    Ipsum,
    Dolor(bool),
    Sit {
        amet: String,
        adipiscing: String,
    },
    Amet {
        a: String,
        b: String,
        c: String,
        d: String,
        z: bool,
        y: bool,
    },
}
struct L {
    ipsum: String,
    sit: String,
}

impl L {
    pub fn n(&self) -> &Self {
        self
    }
}

fn main() {
    fn lorem(a: &str, b: &str, c: &str, d: &str, e: &str, f: &str, g: &str) {}
    fn loremb(
        z: &str,
        y: &str,
        a: &str,
        b: &str,
        c: &str,
        d: &str,
        e: &str,
        f: &str,
        g: &str,
    ) {
    }

    let blah = ["field", "value", "another field value another field value another field value another field value another field value another field value", "one more for the road"];
    lorem(
        "lorem", "ipsum", "dolor", "sit", "amet", "consectetur", "adipiscing",
    );

    let lorem = L {
        ipsum: "dolor".to_string(),
        sit: "amet".to_string(),
    };
    lorem
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n()
        .n();

    let lorem = L {
        ipsum: "dolor".to_string(),
        sit: "amet".to_string(),
    };

    let lorem = if true { true } else { false };

    let some_very_very_very_very_long_name = Some(32);
    let Some(z) = some_very_very_very_very_long_name else {
        return;
    };
}

fn single_line() -> usize {
    42
}

fn blah() {
    let blah = [
        "field",
        "value",
        "another field value another field value another field",
        "one more for the road",
    ];
    let bleh = vec![
        "asdf",
        "asdf",
        "asdf",
        "asdf",
        "asdf",
        "asdf",
        "asdf",
        "asdf",
        "asdf",
        "asdf",
        "asdf",
        "asdf asdf asdf asdf asdf asdf asdf asdf",
    ];
}

struct Foo {
    x: u32,
    yy: u32,
    zzz: u32,
}

/// Struct corresponding to the `events -> exception -> runtime_type` key
/// in the BugSnag error-reporting API payload. Represents the runtime where
/// the error originates from
///
///
/// ```
/// use lemon_bugsnag_rs::error::payload::events::enums::RuntimeType;
///
/// let runtime_type_variant = RuntimeType::NodeJs;
///
/// match runtime_type_variant {
///     RuntimeType::Android => () /* Not this one */,
///     RuntimeType::Cocoa => () /* Not this one */,
///     RuntimeType::Go => () /* Not this one */,
///     RuntimeType::NodeJs => {
///         // Ah, here we go
///         // Do stuff...
///     },
///     _ => () // Catch-all for remaining variants
/// }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuntimeType {
    /// Represents the Android Runtime Type
    Android,
    /// Represents the BrowserJs Runtime Type
    BrowserJs,
    /// Represents the Cocoa Runtime Type
    Cocoa,
    /// Represents the CSharp Runtime Type
    CSharp,
    /// Represents the ElectronNodeJs Runtime Type
    ElectronNodeJs,
    /// Represents the ExpoJs Runtime Type
    ExpoJs,
    /// Represents the Go Runtime Type
    Go,
    /// Represents the Java Runtime Type
    Java,
    /// Represents the NodeJs Runtime Type
    NodeJs,
    /// Represents the Php Runtime Type
    Php,
    /// Represents the Python Runtime Type
    Python,
    /// Represents the ReactNativeJs Runtime Type
    ReactNativeJs,
    /// Represents the Ruby Runtime Type
    Ruby,
}

impl Display for RuntimeType {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let output = format!("{:?}", self).to_lowercase();

        write!(f, "{}", output)
    }
}

impl Serialize for RuntimeType {
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> std::prelude::v1::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let output = format!("{:?}", self).to_lowercase();
        serializer.serialize_str(&output)
    }
}
