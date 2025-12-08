use std::collections::HashMap;

use crate::lexer::{Token, TokenWithPos};
#[derive(Debug)]
pub enum JsonValue {
    String(String),
    Bool(bool),
    Null,
    Number(f64),
    Object(HashMap<String, JsonValue>),
    Array(Vec<JsonValue>),
}
pub struct Parser {
    tokens: Vec<TokenWithPos>,
    index: usize,
}

impl Parser {
    pub fn new(tokens: Vec<TokenWithPos>) -> Self {
        Parser { tokens, index: 0 }
    }

    fn curr_token(&self) -> &Token {
        if self.index < self.tokens.len() {
            &self.tokens[self.index].token
        } else {
            &Token::EOF
        }
    }

    fn advance(&mut self) {
        if self.index < self.tokens.len() {
            self.index += 1;
        }
    }

    pub fn parse(&mut self) -> Result<JsonValue, Box<dyn std::error::Error>> {
        let value = self.parse_value()?;

        // After parsing the root value, we should be at EOF
        self.advance();
        if !matches!(self.curr_token(), Token::EOF) {
            return Err(format!("Expected EOF, but found: {:?}", self.curr_token()).into());
        }

        Ok(value)
    }

    fn parse_value(&mut self) -> Result<JsonValue, Box<dyn std::error::Error>> {
        let token = self.curr_token();
        match token {
            Token::LeftBracket => self.parse_object(),
            Token::LeftSquare => self.parse_array(),
            Token::StringValue(string) => {
                let value = JsonValue::String(string.to_string());
                self.advance();
                Ok(value)
            }
            Token::Number(n) => {
                let value = JsonValue::Number(n.parse::<f64>()?);
                self.advance();
                Ok(value)
            }
            Token::Null => {
                let value = JsonValue::Null;
                self.advance();
                Ok(value)
            }
            Token::Bool(b) => {
                let value = JsonValue::Bool(*b);
                self.advance();
                Ok(value)
            }
            Token::EOF => Err("Unexpected EOF while parsing value".into()),
            _ => Err(format!("Unexpected token: {:?}", self.curr_token()).into()),
        }
    }

    fn parse_object(&mut self) -> Result<JsonValue, Box<dyn std::error::Error>> {
        let mut map: HashMap<String, JsonValue> = HashMap::new();
        self.advance();

        loop {
            // expect the key
            let key = match self.curr_token() {
                Token::StringValue(s) => {
                    let k = s.clone();
                    self.advance();
                    k
                }
                Token::RightBracket => {
                    // handle empty object
                    break;
                }
                Token::EOF => {
                    return Err("Unexpected EOF in object, expected key or '}'".into());
                }
                _ => return Err(format!("expected key; got: {:?}", self.curr_token()).into()),
            };

            // Expect colon
            if !matches!(self.curr_token(), Token::Colon) {
                return Err(format!("expected ':'; got: {:?}", self.curr_token()).into());
            }
            self.advance();

            // expect value
            let value = self.parse_value()?;
            map.insert(key, value);

            // Check for comma or end
            match self.curr_token() {
                Token::Comma => {
                    self.advance();
                    // Continue to next key-value pair
                }
                Token::RightBracket => {
                    self.advance();
                    break;
                }
                Token::EOF => {
                    return Err("Unexpected EOF in object, expected ',' or '}'".into());
                }
                _ => {
                    return Err(
                        format!("expected ',' or '}}'; got: {:?}", self.curr_token()).into(),
                    );
                }
            }
        }

        Ok(JsonValue::Object(map))
    }

    fn parse_array(&mut self) -> Result<JsonValue, Box<dyn std::error::Error>> {
        let mut array: Vec<JsonValue> = Vec::new();
        self.advance();

        if matches!(self.curr_token(), Token::RightSquare) {
            self.advance();
            return Ok(JsonValue::Array(array));
        }

        loop {
            let value = self.parse_value()?;
            array.push(value);

            // expect a comma or ]
            match self.curr_token() {
                Token::Comma => {
                    self.advance();
                    // Continue to next value
                }
                Token::RightSquare => {
                    self.advance();
                    break;
                }
                Token::EOF => {
                    return Err("Unexpected EOF in array, expected ',' or ']'".into());
                }
                _ => {
                    return Err(format!("expected ',' or ']'; got: {:?}", self.curr_token()).into());
                }
            }
        }

        Ok(JsonValue::Array(array))
    }
}
