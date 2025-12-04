use std::collections::HashMap;

use crate::lexer::{Token, TokenWithPos};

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

    fn expect(&mut self, expected: Token) -> Result<(), Box<dyn std::error::Error>> {
        if std::mem::discriminant(self.curr_token()) == std::mem::discriminant(&expected) {
            self.advance();
            Ok(())
        } else {
            Err(format!("Expected {:?}, got {:?}", expected, self.curr_token()).into())
        }
    }

    pub fn parse(&mut self) -> Result<JsonValue, Box<dyn std::error::Error>> {
        self.parse_value()
    }
    fn parse_value(&mut self) -> Result<JsonValue, Box<dyn std::error::Error>> {
        let token = self.curr_token();
        match token {
            Token::LeftBracket => self.parse_object(),
            Token::LeftSquare => self.parse_array(),
            Token::StringValue(string) => {
                let value = JsonValue::String(string);
                self.advance();
                Ok(value)
            }

            Token::Number(n) => {
                let value = JsonValue::Number(10);
                self.advance();
                Ok(value)
            }
            Token::Null => {
                let value = JsonValue::Null;
                self.advance();
                Ok(value)
            }
            Token::Bool(b) => {
                let value = JsonValue::Bool(b);
                self.advance();
                Ok(value)
            }
            _ => Err(format!("Unexpected token: {:?}", self.curr_token()).into()),
        }
    }

    fn parse_object(&mut self) -> Result<JsonValue, Box<dyn std::error::Error>> {
        // loop :
        // find key
        // find its json value
        // if there is a comma redo
        // else return the object
        let map: HashMap<String, JsonValue> = HashMap::new();
        self.advance();
        match self.curr_token() {
            Token::StringValue(s) => {
                self.advance();
                if self.curr_token() != Token::Colon {
                    return Err(format!("expected : Colon ;got {:?}", self.curr_token()).into());
                }
                let value = self.parse_value()?;
                map.insert(s, value);
            }
            _ => Err(format!("expected key ;got : {:?}", self.curr_token()).into()),
        }
        return JsonValue::Object(map);
    }

    fn parse_array(&mut self) -> Result<JsonValue, Box<dyn std::error::Error>> {
        todo!()
    }
}
