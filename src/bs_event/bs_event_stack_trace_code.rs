use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct BsEventStackTraceCode {
    lines_after: [Option<(usize, String)>; 3],
    lines_before: [Option<(usize, String)>; 3]
}

impl Default for BsEventStackTraceCode {
    fn default() -> Self {
        Self { lines_before: Default::default(), lines_after: Default::default() }
    }
}

impl BsEventStackTraceCode {
    // BugSnag allows the user to document the line number and code from up to
    // three lines of code on either side of the line that caused the
    // exception. Here, b1() allows you to set the first line number and
    // string of code from before the exception, a3() allows you to set the    
    // third line number and string after the exception, and so on.
    // Although it is not enforced, the intended order of these additional code
    // lines is as follows:
    // b3: code
    // b2: code
    // b1: code
    // Source line where the exception occurred
    // a1: code
    // a2: code
    // a3: code
    // ToDo: Does this match the order that BugSnag expects? The documentation
    // on this is unclear.
    pub fn b1(&mut self, line_number: usize, code: String) -> &Self {
        self.lines_before[0] = Some((line_number, code));

        self
    }

    pub fn b2(&mut self, line_number: usize, code: String) -> &Self {
        self.lines_before[1] = Some((line_number, code));

        self
    }

    pub fn b3(&mut self, line_number: usize, code: String) -> &Self {
        self.lines_before[2] = Some((line_number, code));

        self
    }

    pub fn a1(&mut self, line_number: usize, code: String) -> &Self {
        self.lines_after[0] = Some((line_number, code));

        self
    }

    pub fn a2(&mut self, line_number: usize, code: String) -> &Self {
        self.lines_after[1] = Some((line_number, code));

        self
    }

    pub fn a3(&mut self, line_number: usize, code: String) -> &Self {
        self.lines_after[2] = Some((line_number, code));

        self
    }

    // A shortcut to allow all six before/after lines to poulated in one call.
    // The function accepts an array of six tuples in the form of
    // (line_number, code), and are processed in the order of b1, b2, b3, a1,
    // a2, a3.
    pub fn populate(&mut self, lines: [Option<(usize, String)>; 6]) -> &Self {
        for (index, line) in lines.into_iter().enumerate() {
            if index < 3 {
                self.lines_before[index] = line;
            } else {
                self.lines_after[index - 3] = line;
            }
        }

        self
    }
}

