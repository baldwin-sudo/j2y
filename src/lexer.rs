use std::{char, error::Error, fmt};

#[derive(Debug, Clone)]
pub enum Token {
    StringValue(String),
    Number(String),
    Bool(bool),
    Null,
    LeftBracket,
    RightBracket,
    LeftSquare,
    RightSquare,
    Comma,
    Colon,
    EOF,
}

#[derive(Debug, Clone)]
pub struct TokenWithPos {
    pub token: Token,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::StringValue(s) => write!(f, "String(\"{}\")", s),
            Token::Number(n) => write!(f, "Number({})", n),
            Token::Bool(b) => write!(f, "Bool({})", b),
            Token::Null => write!(f, "Null"),
            Token::LeftBracket => write!(f, "{{"),
            Token::RightBracket => write!(f, "}}"),
            Token::LeftSquare => write!(f, "["),
            Token::RightSquare => write!(f, "]"),
            Token::Comma => write!(f, ","),
            Token::Colon => write!(f, ":"),
            Token::EOF => write!(f, "EOF"),
        }
    }
}

impl fmt::Display for TokenWithPos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{})", self.token)
    }
}

pub fn tokenize(expression: &str) -> Result<Vec<TokenWithPos>, Box<dyn Error>> {
    let chars: Vec<char> = expression.trim().chars().collect();
    let mut tokens = Vec::<TokenWithPos>::new();
    let mut current_string = String::new();
    let mut current_number = String::new();
    let mut is_string = false;
    let mut index = 0;

    while index < chars.len() {
        match next_token(
            &chars,
            &mut index,
            &mut current_string,
            &mut current_number,
            &mut is_string,
            &mut tokens,
        ) {
            Ok(Some(token)) => tokens.push(token),
            Ok(None) => {}           // No token ready yet, continue
            Err(e) => return Err(e), // Propagate error
        }
    }

    if !current_number.is_empty() {
        tokens.push(TokenWithPos {
            token: Token::Number(current_number),
        });
    }
    if !current_string.is_empty() {
        tokens.push(TokenWithPos {
            token: Token::StringValue(current_string),
        });
    }

    Ok(tokens)
}

fn next_token(
    chars: &Vec<char>,
    index: &mut usize,
    current_string: &mut String,
    current_number: &mut String,
    is_string: &mut bool,
    tokens: &mut Vec<TokenWithPos>,
) -> Result<Option<TokenWithPos>, Box<dyn Error>> {
    if *index >= chars.len() {
        return Ok(None);
    }

    let c = chars[*index];
    *index += 1;

    match c {
        '"' => {
            if *is_string {
                let token = TokenWithPos {
                    token: Token::StringValue(current_string.clone()),
                };
                current_string.clear();
                *is_string = false;
                Ok(Some(token))
            } else {
                *is_string = true;
                next_token(
                    chars,
                    index,
                    current_string,
                    current_number,
                    is_string,
                    tokens,
                )
            }
        }
        'n' if !*is_string => Ok(Some(tokenize_null(chars, index)?)),
        't' if !*is_string => Ok(Some(tokenize_true(chars, index)?)),
        'f' if !*is_string => Ok(Some(tokenize_false(chars, index)?)),
        'a'..='z' | 'A'..='Z' => {
            if *is_string {
                current_string.push(c);
                next_token(
                    chars,
                    index,
                    current_string,
                    current_number,
                    is_string,
                    tokens,
                )
            } else {
                Err(format!("Unexpected letter '{}' outside string literal", c).into())
            }
        }
        '0'..='9' => {
            if *is_string {
                current_string.push(c);
            } else {
                current_number.push(c);
            }
            next_token(
                chars,
                index,
                current_string,
                current_number,
                is_string,
                tokens,
            )
        }
        ',' => {
            flush_pending(current_string, current_number, tokens);
            Ok(Some(TokenWithPos {
                token: Token::Comma,
            }))
        }
        ':' => {
            flush_pending(current_string, current_number, tokens);
            Ok(Some(TokenWithPos {
                token: Token::Colon,
            }))
        }
        '{' => {
            flush_pending(current_string, current_number, tokens);
            Ok(Some(TokenWithPos {
                token: Token::LeftBracket,
            }))
        }
        '}' => {
            flush_pending(current_string, current_number, tokens);
            Ok(Some(TokenWithPos {
                token: Token::RightBracket,
            }))
        }
        '[' => {
            flush_pending(current_string, current_number, tokens);
            Ok(Some(TokenWithPos {
                token: Token::LeftSquare,
            }))
        }
        ']' => {
            flush_pending(current_string, current_number, tokens);
            Ok(Some(TokenWithPos {
                token: Token::RightSquare,
            }))
        }
        ' ' | '\t' | '\n' | '\r' => next_token(
            chars,
            index,
            current_string,
            current_number,
            is_string,
            tokens,
        ),
        _ => Err(format!("Unhandled character: '{}'", c).into()),
    }
}
fn flush_pending(
    current_string: &mut String,
    current_number: &mut String,
    tokens: &mut Vec<TokenWithPos>,
) {
    if !current_string.is_empty() {
        tokens.push(TokenWithPos {
            token: Token::StringValue(current_string.clone()),
        });
        current_string.clear();
    } else if !current_number.is_empty() {
        tokens.push(TokenWithPos {
            token: Token::Number(current_number.clone()),
        });
        current_number.clear();
    }
}
fn tokenize_null(chars: &Vec<char>, index: &mut usize) -> Result<TokenWithPos, Box<dyn Error>> {
    for expected_char in "null".chars().skip(1) {
        if *index >= chars.len() {
            return Err("incomplete literal ".into());
        }
        if expected_char != chars[*index] {
            return Err("bad char while parsing null literal".into());
        }
        *index += 1;
    }
    Ok(TokenWithPos { token: Token::Null })
}
fn tokenize_true(chars: &Vec<char>, index: &mut usize) -> Result<TokenWithPos, Box<dyn Error>> {
    for expected_char in "true".chars().skip(1) {
        if *index >= chars.len() {
            return Err("incomplete literal ".into());
        }
        if expected_char != chars[*index] {
            return Err("bad char while parsing true literal".into());
        }
        *index += 1;
    }
    Ok(TokenWithPos {
        token: Token::Bool(true),
    })
}

fn tokenize_false(chars: &Vec<char>, index: &mut usize) -> Result<TokenWithPos, Box<dyn Error>> {
    for expected_char in "false".chars().skip(1) {
        if *index >= chars.len() {
            return Err("incomplete literal ".into());
        }
        if expected_char != chars[*index] {
            return Err("bad char while parsing false literal".into());
        }
        *index += 1;
    }
    Ok(TokenWithPos {
        token: Token::Bool(false),
    })
}
