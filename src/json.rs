//! Minimal JSON reader and writer. Zero third-party crates.
//! Accepts objects, arrays, strings, numbers, booleans, and null.
//! Object key order is preserved.

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonError {
    pub message: String,
}

impl JsonError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            bytes: text.as_bytes(),
            pos: 0,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Some(b)
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.pos += 1;
        }
    }

    fn expect(&mut self, want: u8) -> Result<(), JsonError> {
        match self.bump() {
            Some(got) if got == want => Ok(()),
            Some(got) => Err(JsonError::new(format!(
                "expected '{}' at byte {}, found '{}'",
                want as char, self.pos, got as char
            ))),
            None => Err(JsonError::new(format!(
                "expected '{}' at end of input",
                want as char
            ))),
        }
    }

    fn parse_value(&mut self) -> Result<Json, JsonError> {
        self.skip_ws();
        match self.peek() {
            Some(b'n') => self.parse_literal(b"null", Json::Null),
            Some(b't') => self.parse_literal(b"true", Json::Bool(true)),
            Some(b'f') => self.parse_literal(b"false", Json::Bool(false)),
            Some(b'"') => Ok(Json::String(self.parse_string()?)),
            Some(b'[') => self.parse_array(),
            Some(b'{') => self.parse_object(),
            Some(b'-' | b'0'..=b'9') => self.parse_number(),
            Some(other) => Err(JsonError::new(format!(
                "unexpected byte '{}' at {}",
                other as char, self.pos
            ))),
            None => Err(JsonError::new("unexpected end of input")),
        }
    }

    fn parse_literal(&mut self, lit: &[u8], value: Json) -> Result<Json, JsonError> {
        for expected in lit {
            match self.bump() {
                Some(got) if got == *expected => {}
                _ => {
                    return Err(JsonError::new(format!(
                        "invalid literal at byte {}",
                        self.pos
                    )))
                }
            }
        }
        Ok(value)
    }

    fn parse_string(&mut self) -> Result<String, JsonError> {
        self.expect(b'"')?;
        let mut out = String::new();
        loop {
            match self.bump() {
                Some(b'"') => return Ok(out),
                Some(b'\\') => match self.bump() {
                    Some(b'"') => out.push('"'),
                    Some(b'\\') => out.push('\\'),
                    Some(b'/') => out.push('/'),
                    Some(b'b') => out.push('\u{0008}'),
                    Some(b'f') => out.push('\u{000c}'),
                    Some(b'n') => out.push('\n'),
                    Some(b'r') => out.push('\r'),
                    Some(b't') => out.push('\t'),
                    Some(b'u') => {
                        let mut code = 0u32;
                        for _ in 0..4 {
                            let digit = self
                                .bump()
                                .ok_or_else(|| JsonError::new("truncated unicode escape"))?;
                            let value = match digit {
                                b'0'..=b'9' => u32::from(digit - b'0'),
                                b'a'..=b'f' => u32::from(digit - b'a' + 10),
                                b'A'..=b'F' => u32::from(digit - b'A' + 10),
                                _ => {
                                    return Err(JsonError::new("invalid unicode escape"));
                                }
                            };
                            code = (code << 4) | value;
                        }
                        let ch = char::from_u32(code)
                            .ok_or_else(|| JsonError::new("invalid unicode scalar"))?;
                        out.push(ch);
                    }
                    Some(other) => {
                        return Err(JsonError::new(format!(
                            "invalid escape '\\{}'",
                            other as char
                        )))
                    }
                    None => return Err(JsonError::new("truncated escape")),
                },
                Some(byte) if byte < 0x20 => {
                    return Err(JsonError::new("unescaped control character in string"))
                }
                Some(byte) => {
                    // Reconstruct UTF-8 from the original slice. The current
                    // byte is already consumed; walk the scalar that starts
                    // at pos-1.
                    let start = self.pos - 1;
                    let width = utf8_width(byte)
                        .ok_or_else(|| JsonError::new("invalid utf-8 in string"))?;
                    if start + width > self.bytes.len() {
                        return Err(JsonError::new("truncated utf-8 in string"));
                    }
                    let slice = &self.bytes[start..start + width];
                    let text = std::str::from_utf8(slice)
                        .map_err(|_| JsonError::new("invalid utf-8 in string"))?;
                    out.push_str(text);
                    self.pos = start + width;
                }
                None => return Err(JsonError::new("unterminated string")),
            }
        }
    }

    fn parse_number(&mut self) -> Result<Json, JsonError> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek() {
            Some(b'0') => {
                self.pos += 1;
            }
            Some(b'1'..=b'9') => {
                self.pos += 1;
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => return Err(JsonError::new("invalid number")),
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(JsonError::new("invalid fraction"));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(JsonError::new("invalid exponent"));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        let text = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| JsonError::new("invalid number utf-8"))?;
        Ok(Json::Number(text.to_string()))
    }

    fn parse_array(&mut self) -> Result<Json, JsonError> {
        self.expect(b'[')?;
        self.skip_ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Json::Array(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.bump() {
                Some(b',') => {
                    self.skip_ws();
                }
                Some(b']') => return Ok(Json::Array(items)),
                _ => return Err(JsonError::new("expected ',' or ']' in array")),
            }
        }
    }

    fn parse_object(&mut self) -> Result<Json, JsonError> {
        self.expect(b'{')?;
        self.skip_ws();
        let mut items = Vec::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Json::Object(items));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(JsonError::new("expected string key in object"));
            }
            let key = self.parse_string()?;
            self.skip_ws();
            self.expect(b':')?;
            let value = self.parse_value()?;
            items.push((key, value));
            self.skip_ws();
            match self.bump() {
                Some(b',') => {
                    self.skip_ws();
                }
                Some(b'}') => return Ok(Json::Object(items)),
                _ => return Err(JsonError::new("expected ',' or '}' in object")),
            }
        }
    }
}

fn utf8_width(byte: u8) -> Option<usize> {
    if byte < 0x80 {
        Some(1)
    } else if byte & 0xe0 == 0xc0 {
        Some(2)
    } else if byte & 0xf0 == 0xe0 {
        Some(3)
    } else if byte & 0xf8 == 0xf0 {
        Some(4)
    } else {
        None
    }
}

/// Parse one JSON value. Trailing whitespace is allowed; trailing data is not.
pub fn parse(text: &str) -> Result<Json, JsonError> {
    let mut parser = Parser::new(text);
    let value = parser.parse_value()?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return Err(JsonError::new("trailing data after JSON value"));
    }
    Ok(value)
}

impl Json {
    pub fn as_object(&self) -> Option<&[(String, Json)]> {
        match self {
            Json::Object(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Json]> {
        match self {
            Json::Array(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::String(text) => Some(text),
            _ => None,
        }
    }

    pub fn get<'a>(&'a self, key: &str) -> Option<&'a Json> {
        self.as_object()?
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    }
}

/// Escape a JSON string, including surrounding quotes.
pub fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
