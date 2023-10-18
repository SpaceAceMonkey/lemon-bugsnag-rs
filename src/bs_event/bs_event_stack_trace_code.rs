use std::collections::HashMap;

use serde::{Serialize, Deserialize};

#[derive(Clone, Default, Debug, Deserialize, Serialize)]
pub struct BsEventStackTraceCode {
    pub lines_after: [Option<(usize, String)>; 3],
    pub lines_before: [Option<(usize, String)>; 3]
}


impl From<&[Option<(usize, String)>]> for BsEventStackTraceCode {
    fn from(value: &[Option<(usize, String)>]) -> Self {
        let mut code = BsEventStackTraceCode::default();

        for (index, line) in value.into_iter().enumerate() {
            if index < 3 {
                code.lines_before[index] = line.to_owned();
            } else {
                code.lines_after[index - 3] = line.to_owned();
            }
        }

        code
    }
}

impl<T, J> From<HashMap<T, J>> for BsEventStackTraceCode
where
  T: Into<usize>,
  J: Into<String>
{
    fn from(value: HashMap<T, J>) -> Self {
        value.into_iter().map(
                |(index, value)| Some((index.into(), value.into())))
                .collect::<Vec<Option<(usize, String)>>>()[..].into()
    }
}

// ToDo: Possibly implement From<> for HashMaps with
// usize keys, u32 keys, etc.

