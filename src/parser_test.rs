#[cfg(test)]
use crate::parser::Parser;
use crate::{
    lexer::{Token, TokenWithPos},
    parser::JsonValue,
};
#[test]
fn test_parse_string() {
    let tokens = vec![TokenWithPos {
        token: Token::StringValue("hello".to_string()),
    }];
    let mut parser = Parser::new(tokens);
    let result = parser.parse().unwrap();
    assert!(matches!(result, JsonValue::String(s) if s == "hello"));
}

#[test]
fn test_parse_number() {
    let tokens = vec![TokenWithPos {
        token: Token::Number("42".to_string()),
    }];
    let mut parser = Parser::new(tokens);
    let result = parser.parse().unwrap();
    assert!(matches!(result, JsonValue::Number(n) if n == 42.0));
}

#[test]
fn test_parse_bool_true() {
    let tokens = vec![TokenWithPos {
        token: Token::Bool(true),
    }];
    let mut parser = Parser::new(tokens);
    let result = parser.parse().unwrap();
    assert!(matches!(result, JsonValue::Bool(true)));
}

#[test]
fn test_parse_bool_false() {
    let tokens = vec![TokenWithPos {
        token: Token::Bool(false),
    }];
    let mut parser = Parser::new(tokens);
    let result = parser.parse().unwrap();
    assert!(matches!(result, JsonValue::Bool(false)));
}

#[test]
fn test_parse_null() {
    let tokens = vec![TokenWithPos { token: Token::Null }];
    let mut parser = Parser::new(tokens);
    let result = parser.parse().unwrap();
    assert!(matches!(result, JsonValue::Null));
}

#[test]
fn test_parse_empty_object() {
    let tokens = vec![
        TokenWithPos {
            token: Token::LeftBracket,
        },
        TokenWithPos {
            token: Token::RightBracket,
        },
    ];
    let mut parser = Parser::new(tokens);
    let result = parser.parse().unwrap();
    assert!(matches!(result, JsonValue::Object(ref m) if m.is_empty()));
}

#[test]
fn test_parse_simple_object() {
    let tokens = vec![
        TokenWithPos {
            token: Token::LeftBracket,
        },
        TokenWithPos {
            token: Token::StringValue("name".to_string()),
        },
        TokenWithPos {
            token: Token::Colon,
        },
        TokenWithPos {
            token: Token::StringValue("John".to_string()),
        },
        TokenWithPos {
            token: Token::RightBracket,
        },
    ];
    let mut parser = Parser::new(tokens);
    let result = parser.parse().unwrap();
    assert!(matches!(&result, JsonValue::Object(m) if {
        m.get("name").map_or(false, |v| matches!(v, JsonValue::String(s) if s == "John"))
    }));
}

#[test]
fn test_parse_object_with_multiple_keys() {
    let tokens = vec![
        TokenWithPos {
            token: Token::LeftBracket,
        },
        TokenWithPos {
            token: Token::StringValue("name".to_string()),
        },
        TokenWithPos {
            token: Token::Colon,
        },
        TokenWithPos {
            token: Token::StringValue("John".to_string()),
        },
        TokenWithPos {
            token: Token::Comma,
        },
        TokenWithPos {
            token: Token::StringValue("age".to_string()),
        },
        TokenWithPos {
            token: Token::Colon,
        },
        TokenWithPos {
            token: Token::Number("30".to_string()),
        },
        TokenWithPos {
            token: Token::RightBracket,
        },
    ];
    let mut parser = Parser::new(tokens);
    let result = parser.parse().unwrap();
    println!("object with multiple keys {:?}", result);
    assert!(matches!(&result, JsonValue::Object(m) if {
        m.len() == 2 &&
        m.get("name").map_or(false, |v| matches!(v, JsonValue::String(s) if s == "John")) &&
        m.get("age").map_or(false, |v| matches!(v, JsonValue::Number(n) if *n == 30.0))
    }));
}
#[test]
fn test_parse_object_with_boolean() {
    let tokens = vec![
        TokenWithPos {
            token: Token::LeftBracket,
        },
        TokenWithPos {
            token: Token::StringValue("active".to_string()),
        },
        TokenWithPos {
            token: Token::Colon,
        },
        TokenWithPos {
            token: Token::Bool(true),
        },
        TokenWithPos {
            token: Token::RightBracket,
        },
    ];
    let mut parser = Parser::new(tokens);
    let result = parser.parse().unwrap();
    assert!(matches!(&result, JsonValue::Object(m) if {
        m.get("active").map_or(false, |v| matches!(v, JsonValue::Bool(true)))
    }));
}

#[test]
fn test_parse_object_with_null() {
    let tokens = vec![
        TokenWithPos {
            token: Token::LeftBracket,
        },
        TokenWithPos {
            token: Token::StringValue("data".to_string()),
        },
        TokenWithPos {
            token: Token::Colon,
        },
        TokenWithPos { token: Token::Null },
        TokenWithPos {
            token: Token::RightBracket,
        },
    ];
    let mut parser = Parser::new(tokens);
    let result = parser.parse().unwrap();
    assert!(matches!(&result, JsonValue::Object(m) if {
        m.get("data").map_or(false, |v| matches!(v, JsonValue::Null))
    }));
}

#[test]
fn test_parse_empty_array() {
    let tokens = vec![
        TokenWithPos {
            token: Token::LeftSquare,
        },
        TokenWithPos {
            token: Token::RightSquare,
        },
    ];
    let mut parser = Parser::new(tokens);
    let result = parser.parse().unwrap();
    assert!(matches!(result, JsonValue::Array(ref a) if a.is_empty()));
}

#[test]
fn test_parse_simple_array() {
    let tokens = vec![
        TokenWithPos {
            token: Token::LeftSquare,
        },
        TokenWithPos {
            token: Token::Number("1".to_string()),
        },
        TokenWithPos {
            token: Token::Comma,
        },
        TokenWithPos {
            token: Token::Number("2".to_string()),
        },
        TokenWithPos {
            token: Token::Comma,
        },
        TokenWithPos {
            token: Token::Number("3".to_string()),
        },
        TokenWithPos {
            token: Token::RightSquare,
        },
    ];
    let mut parser = Parser::new(tokens);
    let result = parser.parse().unwrap();
    assert!(matches!(&result, JsonValue::Array(a) if {
        a.len() == 3 &&
        matches!(a[0], JsonValue::Number(n) if n == 1.0) &&
        matches!(a[1], JsonValue::Number(n) if n == 2.0) &&
        matches!(a[2], JsonValue::Number(n) if n == 3.0)
    }));
}

#[test]
fn test_parse_array_with_strings() {
    let tokens = vec![
        TokenWithPos {
            token: Token::LeftSquare,
        },
        TokenWithPos {
            token: Token::StringValue("a".to_string()),
        },
        TokenWithPos {
            token: Token::Comma,
        },
        TokenWithPos {
            token: Token::StringValue("b".to_string()),
        },
        TokenWithPos {
            token: Token::RightSquare,
        },
    ];
    let mut parser = Parser::new(tokens);
    let result = parser.parse().unwrap();
    assert!(matches!(&result, JsonValue::Array(a) if {
        a.len() == 2 &&
        matches!(a[0], JsonValue::String(ref s) if s == "a") &&
        matches!(a[1], JsonValue::String(ref s) if s == "b")
    }));
}

#[test]
fn test_error_missing_colon() {
    let tokens = vec![
        TokenWithPos {
            token: Token::LeftBracket,
        },
        TokenWithPos {
            token: Token::StringValue("key".to_string()),
        },
        TokenWithPos {
            token: Token::StringValue("value".to_string()),
        },
    ];
    let mut parser = Parser::new(tokens);
    assert!(parser.parse().is_err());
}

#[test]
fn test_error_missing_key() {
    let tokens = vec![
        TokenWithPos {
            token: Token::LeftBracket,
        },
        TokenWithPos {
            token: Token::Number("123".to_string()),
        },
    ];
    let mut parser = Parser::new(tokens);
    assert!(parser.parse().is_err());
}

#[test]
fn test_error_invalid_token() {
    let tokens = vec![TokenWithPos {
        token: Token::Comma,
    }];
    let mut parser = Parser::new(tokens);
    assert!(parser.parse().is_err());
}
#[test]
fn test_parse_complex_nested_structure() {
    // JSON: {"name":"Alice","age":28,"active":true,"score":98.5,"data":null,"tags":["rust","parser","json"],"metadata":{"version":"1.0","author":"developer"}}
    let tokens = vec![
        // Opening brace
        TokenWithPos {
            token: Token::LeftBracket,
        },
        // "name": "Alice"
        TokenWithPos {
            token: Token::StringValue("name".to_string()),
        },
        TokenWithPos {
            token: Token::Colon,
        },
        TokenWithPos {
            token: Token::StringValue("Alice".to_string()),
        },
        TokenWithPos {
            token: Token::Comma,
        },
        // "age": 28
        TokenWithPos {
            token: Token::StringValue("age".to_string()),
        },
        TokenWithPos {
            token: Token::Colon,
        },
        TokenWithPos {
            token: Token::Number("28".to_string()),
        },
        TokenWithPos {
            token: Token::Comma,
        },
        // "active": true
        TokenWithPos {
            token: Token::StringValue("active".to_string()),
        },
        TokenWithPos {
            token: Token::Colon,
        },
        TokenWithPos {
            token: Token::Bool(true),
        },
        TokenWithPos {
            token: Token::Comma,
        },
        // "score": 98.5
        TokenWithPos {
            token: Token::StringValue("score".to_string()),
        },
        TokenWithPos {
            token: Token::Colon,
        },
        TokenWithPos {
            token: Token::Number("98.5".to_string()),
        },
        TokenWithPos {
            token: Token::Comma,
        },
        // "data": null
        TokenWithPos {
            token: Token::StringValue("data".to_string()),
        },
        TokenWithPos {
            token: Token::Colon,
        },
        TokenWithPos { token: Token::Null },
        TokenWithPos {
            token: Token::Comma,
        },
        // "tags": ["rust", "parser", "json"]
        TokenWithPos {
            token: Token::StringValue("tags".to_string()),
        },
        TokenWithPos {
            token: Token::Colon,
        },
        TokenWithPos {
            token: Token::LeftSquare,
        },
        TokenWithPos {
            token: Token::StringValue("rust".to_string()),
        },
        TokenWithPos {
            token: Token::Comma,
        },
        TokenWithPos {
            token: Token::StringValue("parser".to_string()),
        },
        TokenWithPos {
            token: Token::Comma,
        },
        TokenWithPos {
            token: Token::StringValue("json".to_string()),
        },
        TokenWithPos {
            token: Token::RightSquare,
        },
        TokenWithPos {
            token: Token::Comma,
        },
        // "metadata": {"version": "1.0", "author": "developer"}
        TokenWithPos {
            token: Token::StringValue("metadata".to_string()),
        },
        TokenWithPos {
            token: Token::Colon,
        },
        TokenWithPos {
            token: Token::LeftBracket,
        },
        TokenWithPos {
            token: Token::StringValue("version".to_string()),
        },
        TokenWithPos {
            token: Token::Colon,
        },
        TokenWithPos {
            token: Token::StringValue("1.0".to_string()),
        },
        TokenWithPos {
            token: Token::Comma,
        },
        TokenWithPos {
            token: Token::StringValue("author".to_string()),
        },
        TokenWithPos {
            token: Token::Colon,
        },
        TokenWithPos {
            token: Token::StringValue("developer".to_string()),
        },
        TokenWithPos {
            token: Token::RightBracket,
        },
        // Closing brace
        TokenWithPos {
            token: Token::RightBracket,
        },
    ];

    let mut parser = Parser::new(tokens);
    let result = parser.parse().unwrap();

    // Verify the structure
    assert!(matches!(&result, JsonValue::Object(m) if {
        // Check name (string)
        let has_name = m.get("name")
            .map_or(false, |v| matches!(v, JsonValue::String(s) if s == "Alice"));

        // Check age (number)
        let has_age = m.get("age")
            .map_or(false, |v| matches!(v, JsonValue::Number(n) if *n == 28.0));

        // Check active (bool)
        let has_active = m.get("active")
            .map_or(false, |v| matches!(v, JsonValue::Bool(true)));

        // Check score (float)
        let has_score = m.get("score")
            .map_or(false, |v| matches!(v, JsonValue::Number(n) if *n == 98.5));

        // Check data (null)
        let has_data = m.get("data")
            .map_or(false, |v| matches!(v, JsonValue::Null));

        // Check tags (array of strings)
        let has_tags = m.get("tags")
            .map_or(false, |v| matches!(v, JsonValue::Array(arr) if {
                arr.len() == 3 &&
                matches!(arr[0], JsonValue::String(ref s) if s == "rust") &&
                matches!(arr[1], JsonValue::String(ref s) if s == "parser") &&
                matches!(arr[2], JsonValue::String(ref s) if s == "json")
            }));

        // Check metadata (nested object)
        let has_metadata = m.get("metadata")
            .map_or(false, |v| matches!(v, JsonValue::Object(meta) if {
                meta.get("version")
                    .map_or(false, |v| matches!(v, JsonValue::String(s) if s == "1.0")) &&
                meta.get("author")
                    .map_or(false, |v| matches!(v, JsonValue::String(s) if s == "developer"))
            }));

        has_name && has_age && has_active && has_score && has_data && has_tags && has_metadata
    }));
}
