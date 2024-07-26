use std::collections::HashMap;

use serde::Serialize;

/**
 * Update, 11/29/2023: BugSnag replied to our report via Phill.
 * They provided a payload they claim works, but it is using
 * payloadVersion 3, whereas the documentation says payloadVersion
 * "must" be 5. We have been using 5 all along. I don't know why
 * their devs would send us a version 3 payload in response to a
 * question about the current API, which is apparently on version 5.
 * However, their example payload _does_ work with payloadVersion
 * set to 5, so the problem is still unsolved. It must be something
 * with the rest of our payload, but the rest of the payload works
 * as long as we don't provide more than three lines of non-empty
 * code context.
 * 
 * Follow up with Phill when he is available.
 * 
 * Another update, 11/29/2023: The working payload provided by the
 * BugSnag team works too well. The documentation clearly states
 * three lines of context before, and three lines of context after,
 * but you can apparently send as many lines as you like and the
 * event will be ingested. This is similar to our findings below,
 * but with our payload, it only works when the lines of code are
 * empty.
 * 
 * There seems to be a bug in the Bugsnag API, because the official documentation
 * is completely wrong about this field. Here is the documentation from their
 * webite.
 * 
 * The code in this file surrounding this line. This is an object containing
 * key value pairs where each key is a line number and each value is the
 * code from that line. You can include up to three lines on either side of
 * the line where the error occurred. These will be displayed on the bugsnag
 * dashboard when you expand that line.
 *   {
 *       "1231": "  def a",
 *       "1232": "",
 *       "1233": "    if problem?",
 *       "1234": "      raise 'something went wrong'",
 *       "1235": "    end"
 *       "1236": "",
 *       "1237": "  end"
 *  }
 * 
 * First of all, the example data shown above is not valid JSON. There is a comma
 * missing from one of the lines.
 * 
 * Secondly, that documentation blurb seems to be saying you can send up to six
 * lines to the API. That would be three lines before the exception line, and
 * three lines after. However, the example has seven lines. Let's assume seven
 * lines is correct, so three before, then the actual line where the exception
 * occurred, and then three after. This would be fine, if a little confusing,
 * except that it doesn't work. You cannot send seven lines of code to the API.
 * If you try, your event will not be registered in Bugsnag.
 * 
 * In fact, you can only send a total of three lines with actual code in them.
 * Assume the exception happened on line 1234. This data is fine, and Bugsnag
 * will ingest it.
 * 
 *    "code": {
 *        "1232": "some code",
 *        "1233": "some code 2",
 *        "1234": "some code 4"
 *    }
 * 
 * This will also work.
 * 
 *    "code": {
 *       "1232": "before",
 *       "1234": "on",
 *       "1235": "after"
 *   }
 * 
 * Notice there is one line on either side of the exception, and even a gap in the
 * line numbers. No problem. However, the following payload does NOT work, and
 * results in no event being ingested into Bugsnag.
 * 
 *    "code": {
 *       "1232": "before",
 *       "1234": "on",
 *       "1235": "after",
 *       "1236": "one more"
 *   }
 * 
 * Wait, there's more. The following payload does work.
 *
 *    "code": {
 *       "1232": "before",
 *       "1234": "on",
 *       "1235": "after",
 *       "1236": "",
 *       "1237": "",
 *       "1238": "",
 *       "1239": "",
 *       "1240": "",
 *       "1241": "",
 *       "1242": "",
 *       "1243": "",
 *       "1244": ""
 *   }
 * 
 * Apparently you can have as many lines as you want, as long as they are empty.
 * All of the above lines show up in the Bugsnag UI, so they are not being
 * discarded. However, if you put text in more than three lines, your entire
 * payload will be ignored.
 * 
 * Due to the above issue, I am completely revamping this struct to accept only
 * three total lines of code.
 * 
 * Storing entire broken payload for future reference.
 *
 * {
 *   "apiKey": "API_KEY",
 *   "payloadVersion": "5",
 *   "notifier": {  
 *   "name": "Bugsnag Ruby",
 *     "version": "1.0.11",
 *     "url": "https://github.com/bugsnag/bugsnag-ruby"
 *   },
 *   "events": [
 *     {
 *       "exceptions": [
 *         {
 *           "errorClass": "NoMethodError",
 *           "message": "Unable to connect to database",
 *           "stacktrace": [
 *             {
 *               "file": "controllers/auth/session_controller.rb",
 *               "lineNumber": 1234,
 *               "columnNumber": 123,
 *               "method": "create",
 *               "inProject": true,
 *               "code": {
 *                   "1232": "before",
 *                   "1234": "on",
 *                   "1235": "after",
 *                   "1236": "",
 *                   "1237": "",
 *                   "1238": "",
 *                   "1239": "",
 *                   "1240": ""
 *               },
 *               "frameAddress": "0x000000010d131040",
 *               "loadAddress": "0x000000010d12e000",
 *               "isLR": false,
 *               "isPC": true,
 *               "symbolAddress": "0x000000010d130fe6",
 *               "machoFile": "/System/Library/Frameworks/Foundation.framework/Foundation",
 *               "machoLoadAddress": "0x000000010d12e000",
 *               "machoUUID": "B3196052-BAF1-3EA5-AD28-F9E6ECCF0B03",
 *               "machoVMAddress": "0x0000000100000000",
 *               "codeIdentifier": "b6b529d5e58421a0fba0fa2c5c2c5f3e"
 *             }
 *           ],
 *           "type": "android"
 *         }
 *       ]
 *    }
 *  ]
 * }
*/

#[derive(Debug)]
pub struct StackTraceCodeBuilder {
    code: HashMap<usize, String>
}

impl StackTraceCodeBuilder {
    pub fn add(&mut self, line_number: usize, code: impl Into<String>) -> &mut Self {
        self.code.insert(line_number, code.into());

        self
    }

    pub fn set_code(&mut self, code: HashMap<usize, String>) -> &mut Self {
        self.code = code;

        self
    }

    pub fn remove(&mut self, line_number: usize) -> &mut Self {
        self.code.remove(&line_number);

        self
    }

    pub fn get(&self, index: usize) -> Option<String> {
      match self.code.get(&index) {
        Some(code) => Some(code.clone()),
        None => None,
      }
    }

    pub fn code(&self) -> &HashMap<usize, String> {
      &self.code
    }

    pub fn build(&self) -> StackTraceCode {
        StackTraceCode {
            code: self.code.clone(),
        }
    }
}

#[derive(Clone, Default, Debug, Serialize, Eq, PartialEq)]
pub struct StackTraceCode {
    #[serde(flatten)]
    pub code: HashMap<usize, String>
}

impl StackTraceCode {
    pub fn builder() -> StackTraceCodeBuilder {
        StackTraceCodeBuilder {
            code: HashMap::default(),
        }
    }
}

impl From<&[(usize, &str)]> for StackTraceCode {
    fn from(value: &[(usize, &str)]) -> Self {
        let mut code: HashMap<usize, String> = HashMap::default();

        value.into_iter().for_each(|(line_number, line)| {
            code.insert(*line_number, line.to_string());
        });

        StackTraceCode { code: code }
    }
}

impl<T, J> From<HashMap<T, J>> for StackTraceCode
where
  HashMap<usize, std::string::String>: From<HashMap<T, J>>
{
    fn from(value: HashMap<T, J>) -> Self {
        StackTraceCode { code: value.into() }
    }
}


#[cfg(test)]
mod tests {
    mod error_payload {
        use crate::error::payload::events::stack_trace_code::StackTraceCode;

        #[test]
        pub fn test_stacktrace_code_builder() {
            let mut builder = StackTraceCode::builder();
            builder.add(10, "PRINT HELLO")
            .add(20, "PRINT WORLD")
            .add(30, "GOTO 10");
    
            assert_eq!(builder.code().len(), 3);
            assert_eq!("PRINT HELLO", builder.get(10).unwrap());
            assert_eq!("PRINT WORLD", builder.get(20).unwrap());
            assert_eq!("GOTO 10", builder.get(30).unwrap());
    
            builder.add(30, "The end");
            assert_eq!(builder.code().len(), 3);
            assert_eq!("PRINT HELLO", builder.get(10).unwrap());
            assert_eq!("PRINT WORLD", builder.get(20).unwrap());
            assert_eq!("The end", builder.get(30).unwrap());
        }
    }
}
