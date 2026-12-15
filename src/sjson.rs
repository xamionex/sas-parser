//! Parser for Desalinated SJSON files (JSON-like syntax with unquoted keys and `=` values).
use serde_json::{Map, Number, Value};

struct Parser<'a> {
    chars: Vec<char>,
    pos: usize,
    _text: &'a str,
}

impl<'a> Parser<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            chars: text.chars().collect(),
            pos: 0,
            _text: text,
        }
    }

    fn error<T>(&self, message: impl Into<String>) -> Result<T, String> {
        Err(format!("{} at offset {}", message.into(), self.pos))
    }

    fn skip_ws(&mut self) {
        loop {
            while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() {
                self.pos += 1;
            }
            if self.pos + 1 < self.chars.len()
                && self.chars[self.pos] == '/'
                && self.chars[self.pos + 1] == '/'
            {
                while self.pos < self.chars.len() && self.chars[self.pos] != '\n' {
                    self.pos += 1;
                }
                continue;
            }
            if self.pos < self.chars.len() && self.chars[self.pos] == '#' {
                while self.pos < self.chars.len() && self.chars[self.pos] != '\n' {
                    self.pos += 1;
                }
                continue;
            }
            break;
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn parse_document(&mut self) -> Result<Value, String> {
        self.skip_ws();
        let value = if self.pos < self.chars.len()
            && self.chars[self.pos] != '{'
            && self.chars[self.pos] != '['
            && self.looks_like_bare_object()
        {
            Value::Object(self.parse_bare_object()?)
        } else {
            self.parse_value()?
        };
        self.skip_ws();
        if self.pos < self.chars.len() {
            return self.error("trailing characters after SJSON value");
        }
        Ok(value)
    }

    fn looks_like_bare_object(&mut self) -> bool {
        let save = self.pos;
        let key = self.read_key();
        self.skip_ws();
        let result = !key.is_empty() && self.peek() == Some('=');
        self.pos = save;
        result
    }

    fn parse_bare_object(&mut self) -> Result<Map<String, Value>, String> {
        let mut object = Map::new();
        loop {
            self.skip_ws();
            if self.pos >= self.chars.len() {
                break;
            }
            let key = self.read_key();
            if key.is_empty() {
                return self.error("expected object key");
            }
            self.skip_ws();
            if self.peek() != Some('=') {
                return self.error("expected '=' after object key");
            }
            self.pos += 1;
            let value = self.parse_value()?;
            object.insert(key, value);
            self.skip_ws();
            if self.peek() == Some(',') {
                self.pos += 1;
                continue;
            }
            if self.pos < self.chars.len() {
                return self.error("expected ',' or end of object");
            }
            break;
        }
        Ok(object)
    }

    fn parse_object(&mut self) -> Result<Map<String, Value>, String> {
        let mut object = Map::new();
        self.pos += 1;
        loop {
            self.skip_ws();
            if self.peek() == Some('}') {
                self.pos += 1;
                return Ok(object);
            }
            if self.pos >= self.chars.len() {
                return self.error("unterminated object");
            }
            let key = if self.peek() == Some('"') {
                self.parse_string()?
            } else {
                let key = self.read_key();
                if key.is_empty() {
                    return self.error("expected object key");
                }
                key
            };
            self.skip_ws();
            if self.peek() != Some('=') {
                return self.error("expected '=' after object key");
            }
            self.pos += 1;
            let value = self.parse_value()?;
            object.insert(key, value);
            self.skip_ws();
            if self.peek() == Some(',') {
                self.pos += 1;
                continue;
            }
            if self.peek() == Some('}') {
                self.pos += 1;
                return Ok(object);
            }
            return self.error("expected ',' or '}' in object");
        }
    }

    fn parse_array(&mut self) -> Result<Vec<Value>, String> {
        let mut array = Vec::new();
        self.pos += 1;
        loop {
            self.skip_ws();
            if self.peek() == Some(']') {
                self.pos += 1;
                return Ok(array);
            }
            if self.pos >= self.chars.len() {
                return self.error("unterminated array");
            }
            array.push(self.parse_value()?);
            self.skip_ws();
            if self.peek() == Some(',') {
                self.pos += 1;
                continue;
            }
            if self.peek() == Some(']') {
                self.pos += 1;
                return Ok(array);
            }
            return self.error("expected ',' or ']' in array");
        }
    }

    fn parse_value(&mut self) -> Result<Value, String> {
        self.skip_ws();
        let Some(c) = self.peek() else {
            return self.error("unexpected end of input");
        };
        match c {
            '{' => Ok(Value::Object(self.parse_object()?)),
            '[' => Ok(Value::Array(self.parse_array()?)),
            '"' | '\'' => Ok(Value::String(self.parse_string()?)),
            't' if self.starts_with("true") => {
                self.pos += 4;
                Ok(Value::Bool(true))
            }
            'f' if self.starts_with("false") => {
                self.pos += 5;
                Ok(Value::Bool(false))
            }
            'n' if self.starts_with("null") => {
                self.pos += 4;
                Ok(Value::Null)
            }
            '-' | '0'..='9' => self.parse_number(),
            _ => self.error(format!("unexpected character '{c}'")),
        }
    }

    fn starts_with(&self, text: &str) -> bool {
        let other: Vec<char> = text.chars().collect();
        self.pos + other.len() <= self.chars.len()
            && self.chars[self.pos..self.pos + other.len()] == other[..]
    }

    fn parse_number(&mut self) -> Result<Value, String> {
        let start = self.pos;
        if self.peek() == Some('-') {
            self.pos += 1;
        }
        while self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            if c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-') {
                self.pos += 1;
            } else {
                break;
            }
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        if text.contains('.') || text.contains('e') || text.contains('E') {
            let value: f64 = text
                .parse()
                .map_err(|_| format!("invalid number '{text}' at offset {start}"))?;
            Number::from_f64(value)
                .map(Value::Number)
                .ok_or_else(|| format!("invalid number '{text}' at offset {start}"))
        } else {
            let value: i64 = text
                .parse()
                .map_err(|_| format!("invalid number '{text}' at offset {start}"))?;
            Ok(Value::Number(Number::from(value)))
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        let quote = self.chars[self.pos];
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            self.pos += 1;
            if c == quote {
                return Ok(out);
            }
            if c != '\\' {
                out.push(c);
                continue;
            }
            let Some(esc) = self.peek() else {
                return self.error("unterminated string escape");
            };
            self.pos += 1;
            match esc {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                '"' => out.push('"'),
                '\'' => out.push('\''),
                '\\' => out.push('\\'),
                'u' => {
                    if self.pos + 4 > self.chars.len() {
                        return self.error("short unicode escape");
                    }
                    let hex: String = self.chars[self.pos..self.pos + 4].iter().collect();
                    self.pos += 4;
                    let code = u32::from_str_radix(&hex, 16)
                        .map_err(|_| format!("invalid unicode escape '{hex}'"))?;
                    if let Some(ch) = char::from_u32(code) {
                        out.push(ch);
                    }
                }
                other => out.push(other),
            }
        }
        self.error("unterminated string")
    }

    fn read_key(&mut self) -> String {
        let start = self.pos;
        while self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            if c.is_alphanumeric() || matches!(c, '_' | '.' | '-' | '/') {
                self.pos += 1;
            } else {
                break;
            }
        }
        self.chars[start..self.pos].iter().collect()
    }
}

pub fn parse_sjson(text: &str) -> Result<Value, String> {
    Parser::new(text).parse_document()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bare_objects_arrays_and_comments() {
        let value = parse_sjson(
            r#"
            // leading comment
            root = {
                name = "sword",
                values = [1, 2.5, -3],
                flag = true,
                nested = { X = 10, Y = 20 },
                escaped = "a\"b\\c"
            },
            list = [
                { eid = "NONE", value = "0" }
            ]
            "#,
        )
        .unwrap();
        assert_eq!(value["root"]["name"], "sword");
        assert_eq!(value["root"]["values"][1], 2.5);
        assert_eq!(value["root"]["flag"], true);
        assert_eq!(value["root"]["nested"]["Y"], 20);
        assert_eq!(value["root"]["escaped"], "a\"b\\c");
        assert_eq!(value["list"][0]["eid"], "NONE");
    }

    #[test]
    fn parses_plain_array_and_reports_errors() {
        let value = parse_sjson("[{ name = \"a\", id = 1 }]").unwrap();
        assert_eq!(value[0]["id"], 1);
        assert!(parse_sjson("{ name = }").is_err());
        assert!(parse_sjson("[1, 2").is_err());
    }
}
