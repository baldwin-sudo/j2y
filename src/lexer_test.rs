use crate::lexer::Token;
#[cfg(test)]
use crate::lexer::tokenize; // Import your tokenize function
#[test]
fn test_simple_string() {
    let result = tokenize("\"hello\"").unwrap();
    assert_eq!(result.len(), 1);

    let token = &result[0].token;
    assert!(matches!(token, Token::StringValue(s) if s == "hello"));
}

#[test]
fn test_multiple_strings() {
    let result = tokenize("\"name\",\"age\"").unwrap();
    assert_eq!(result.len(), 3);

    assert!(matches!(&result[0].token, Token::StringValue(s) if s == "name"));
    assert!(matches!(&result[1].token, Token::Comma));
    assert!(matches!(&result[2].token, Token::StringValue(s) if s == "age"));
}

#[test]
fn test_string_with_colon() {
    let result = tokenize("\"key\":\"value\"").unwrap();
    assert_eq!(result.len(), 3);

    assert!(matches!(&result[0].token, Token::StringValue(s) if s == "key"));
    assert!(matches!(&result[1].token, Token::Colon));
    assert!(matches!(&result[2].token, Token::StringValue(s) if s == "value"));
}

#[test]
fn test_simple_number() {
    let result = tokenize("123").unwrap();
    assert_eq!(result.len(), 1);

    assert!(matches!(&result[0].token, Token::Number(n) if n == "123"));
}

#[test]
fn test_key_value_with_number() {
    let result = tokenize("\"age\":30").unwrap();
    assert_eq!(result.len(), 3);

    assert!(matches!(&result[0].token, Token::StringValue(s) if s == "age"));
    assert!(matches!(&result[1].token, Token::Colon));
    assert!(matches!(&result[2].token, Token::Number(n) if n == "30"));
}

#[test]
fn test_multiple_key_values() {
    let result = tokenize("\"name\":\"John\",\"age\":30").unwrap();
    assert_eq!(result.len(), 7);

    assert!(matches!(&result[0].token, Token::StringValue(s) if s == "name"));
    assert!(matches!(&result[1].token, Token::Colon));
    assert!(matches!(&result[2].token, Token::StringValue(s) if s == "John"));
    assert!(matches!(&result[3].token, Token::Comma));
    assert!(matches!(&result[4].token, Token::StringValue(s) if s == "age"));
    assert!(matches!(&result[5].token, Token::Colon));
    assert!(matches!(&result[6].token, Token::Number(n) if n == "30"));
}

#[test]
fn test_whitespace_handling() {
    let result = tokenize("  \"hello\"  ,  \"world\"  ").unwrap();
    assert_eq!(result.len(), 3);

    assert!(matches!(&result[0].token, Token::StringValue(s) if s == "hello"));
    assert!(matches!(&result[1].token, Token::Comma));
    assert!(matches!(&result[2].token, Token::StringValue(s) if s == "world"));
}

#[test]
fn test_error_letter_outside_string() {
    let result = tokenize("hello");
    assert!(result.is_err());
}

#[test]
fn test_empty_string() {
    let result = tokenize("\"\"").unwrap();
    assert_eq!(result.len(), 1);

    assert!(matches!(&result[0].token, Token::StringValue(s) if s == ""));
}

#[test]
fn test_string_with_numbers1() {
    let result = tokenize("\"123abc\"").unwrap();
    assert_eq!(result.len(), 1);

    assert!(matches!(&result[0].token, Token::StringValue(s) if s == "123abc"));
}

#[test]
fn test_string_with_numbers2() {
    let result = tokenize("123abc");

    assert!(result.is_err());
}
#[test]
fn test_string_with_numbers3() {
    let result = tokenize("\"abc123\"").unwrap();
    assert_eq!(result.len(), 1);

    assert!(matches!(&result[0].token, Token::StringValue(s) if s == "abc123"));
}

#[test]
fn test_null_literal() {
    let result = tokenize("null").unwrap();
    assert_eq!(result.len(), 1);
    assert!(matches!(&result[0].token, Token::Null));
}

#[test]
fn test_true_literal() {
    let result = tokenize("true").unwrap();
    assert_eq!(result.len(), 1);
    assert!(matches!(&result[0].token, Token::Bool(true)));
}

#[test]
fn test_false_literal() {
    let result = tokenize("false").unwrap();
    assert_eq!(result.len(), 1);
    assert!(matches!(&result[0].token, Token::Bool(false)));
}

#[test]
fn test_null_in_string() {
    let result = tokenize("\"null\"").unwrap();
    assert_eq!(result.len(), 1);
    assert!(matches!(&result[0].token, Token::StringValue(s) if s == "null"));
}

#[test]
fn test_true_in_string() {
    let result = tokenize("\"true\"").unwrap();
    assert_eq!(result.len(), 1);
    assert!(matches!(&result[0].token, Token::StringValue(s) if s == "true"));
}

#[test]
fn test_false_in_string() {
    let result = tokenize("\"false\"").unwrap();
    assert_eq!(result.len(), 1);
    assert!(matches!(&result[0].token, Token::StringValue(s) if s == "false"));
}

#[test]
fn test_key_value_with_null() {
    let result = tokenize("\"value\":null").unwrap();
    assert_eq!(result.len(), 3);

    assert!(matches!(&result[0].token, Token::StringValue(s) if s == "value"));
    assert!(matches!(&result[1].token, Token::Colon));
    assert!(matches!(&result[2].token, Token::Null));
}

#[test]
fn test_key_value_with_true() {
    let result = tokenize("\"active\":true").unwrap();
    assert_eq!(result.len(), 3);

    assert!(matches!(&result[0].token, Token::StringValue(s) if s == "active"));
    assert!(matches!(&result[1].token, Token::Colon));
    assert!(matches!(&result[2].token, Token::Bool(true)));
}

#[test]
fn test_key_value_with_false() {
    let result = tokenize("\"active\":false").unwrap();
    assert_eq!(result.len(), 3);

    assert!(matches!(&result[0].token, Token::StringValue(s) if s == "active"));
    assert!(matches!(&result[1].token, Token::Colon));
    assert!(matches!(&result[2].token, Token::Bool(false)));
}

#[test]
fn test_mixed_literals_and_values() {
    let result = tokenize("\"active\":true,\"name\":\"John\",\"age\":30,\"data\":null").unwrap();
    assert_eq!(result.len(), 15);
    // println!("result :{:?}", result);
    assert!(matches!(&result[0].token, Token::StringValue(s) if s == "active"));
    assert!(matches!(&result[1].token, Token::Colon));
    assert!(matches!(&result[2].token, Token::Bool(true)));
    assert!(matches!(&result[3].token, Token::Comma));
    assert!(matches!(&result[4].token, Token::StringValue(s) if s == "name"));
    assert!(matches!(&result[5].token, Token::Colon));
    assert!(matches!(&result[6].token, Token::StringValue(s) if s == "John"));
    assert!(matches!(&result[7].token, Token::Comma));
    assert!(matches!(&result[8].token, Token::StringValue(s) if s == "age"));
    assert!(matches!(&result[9].token, Token::Colon));
    assert!(matches!(&result[10].token, Token::Number(n) if n == "30"));
    assert!(matches!(&result[11].token, Token::Comma));
    assert!(matches!(&result[12].token, Token::StringValue(s) if s == "data"));
    assert!(matches!(&result[13].token, Token::Colon));
    assert!(matches!(&result[14].token, Token::Null));
}

#[test]
fn test_error_incomplete_null() {
    let result = tokenize("nul");
    assert!(result.is_err());
}

#[test]
fn test_error_incomplete_true() {
    let result = tokenize("tru");
    assert!(result.is_err());
}

#[test]
fn test_error_incomplete_false() {
    let result = tokenize("fals");
    assert!(result.is_err());
}
#[test]
fn test_left_brace() {
    let result = tokenize("{").unwrap();
    assert_eq!(result.len(), 1);
    assert!(matches!(&result[0].token, Token::LeftBracket));
}

#[test]
fn test_right_brace() {
    let result = tokenize("}").unwrap();
    assert_eq!(result.len(), 1);
    assert!(matches!(&result[0].token, Token::RightBracket));
}

#[test]
fn test_left_square_bracket() {
    let result = tokenize("[").unwrap();
    assert_eq!(result.len(), 1);
    assert!(matches!(&result[0].token, Token::LeftSquare));
}

#[test]
fn test_right_square_bracket() {
    let result = tokenize("]").unwrap();
    assert_eq!(result.len(), 1);
    assert!(matches!(&result[0].token, Token::RightSquare));
}

#[test]
fn test_empty_object() {
    let result = tokenize("{}").unwrap();
    assert_eq!(result.len(), 2);
    assert!(matches!(&result[0].token, Token::LeftBracket));
    assert!(matches!(&result[1].token, Token::RightBracket));
}

#[test]
fn test_empty_array() {
    let result = tokenize("[]").unwrap();
    assert_eq!(result.len(), 2);
    assert!(matches!(&result[0].token, Token::LeftSquare));
    assert!(matches!(&result[1].token, Token::RightSquare));
}

#[test]
fn test_simple_object() {
    let result = tokenize("{\"key\":\"value\"}").unwrap();
    assert_eq!(result.len(), 5);
    assert!(matches!(&result[0].token, Token::LeftBracket));
    assert!(matches!(&result[1].token, Token::StringValue(s) if s == "key"));
    assert!(matches!(&result[2].token, Token::Colon));
    assert!(matches!(&result[3].token, Token::StringValue(s) if s == "value"));
    assert!(matches!(&result[4].token, Token::RightBracket));
}

#[test]
fn test_simple_array() {
    let result = tokenize("[1,2,3]").unwrap();
    assert_eq!(result.len(), 7);
    assert!(matches!(&result[0].token, Token::LeftSquare));
    assert!(matches!(&result[1].token, Token::Number(n) if n == "1"));
    assert!(matches!(&result[2].token, Token::Comma));
    assert!(matches!(&result[3].token, Token::Number(n) if n == "2"));
    assert!(matches!(&result[4].token, Token::Comma));
    assert!(matches!(&result[5].token, Token::Number(n) if n == "3"));
    assert!(matches!(&result[6].token, Token::RightSquare));
}

#[test]
fn test_nested_object() {
    let result = tokenize("{\"obj\":{}}").unwrap();
    assert_eq!(result.len(), 6);
    assert!(matches!(&result[0].token, Token::LeftBracket));
    assert!(matches!(&result[1].token, Token::StringValue(s) if s == "obj"));
    assert!(matches!(&result[2].token, Token::Colon));
    assert!(matches!(&result[3].token, Token::LeftBracket));
    assert!(matches!(&result[4].token, Token::RightBracket));
    assert!(matches!(&result[5].token, Token::RightBracket));
}

#[test]
fn test_nested_array() {
    let result = tokenize("[[1,2]]").unwrap();
    assert_eq!(result.len(), 7);
    assert!(matches!(&result[0].token, Token::LeftSquare));
    assert!(matches!(&result[1].token, Token::LeftSquare));
    assert!(matches!(&result[2].token, Token::Number(n) if n == "1"));
    assert!(matches!(&result[3].token, Token::Comma));
    assert!(matches!(&result[4].token, Token::Number(n) if n == "2"));
    assert!(matches!(&result[5].token, Token::RightSquare));
    assert!(matches!(&result[6].token, Token::RightSquare));
}

#[test]
fn test_object_with_array() {
    let result = tokenize("{\"items\":[1,2]}").unwrap();
    assert_eq!(result.len(), 9);
    assert!(matches!(&result[0].token, Token::LeftBracket));
    assert!(matches!(&result[1].token, Token::StringValue(s) if s == "items"));
    assert!(matches!(&result[2].token, Token::Colon));
    assert!(matches!(&result[3].token, Token::LeftSquare));
    assert!(matches!(&result[4].token, Token::Number(n) if n == "1"));
    assert!(matches!(&result[5].token, Token::Comma));
    assert!(matches!(&result[6].token, Token::Number(n) if n == "2"));
    assert!(matches!(&result[7].token, Token::RightSquare));
    assert!(matches!(&result[8].token, Token::RightBracket));
}

#[test]
fn test_complex_structure() {
    let result =
        tokenize("{\"name\":\"John\",\"age\":30,\"active\":true,\"tags\":[\"a\",\"b\"]}").unwrap();
    assert_eq!(result.len(), 21);

    assert!(matches!(&result[0].token, Token::LeftBracket));
    assert!(matches!(&result[1].token, Token::StringValue(s) if s == "name"));
    assert!(matches!(&result[2].token, Token::Colon));
    assert!(matches!(&result[3].token, Token::StringValue(s) if s == "John"));
    assert!(matches!(&result[4].token, Token::Comma));
    assert!(matches!(&result[5].token, Token::StringValue(s) if s == "age"));
    assert!(matches!(&result[6].token, Token::Colon));
    assert!(matches!(&result[7].token, Token::Number(n) if n == "30"));
    assert!(matches!(&result[8].token, Token::Comma));
    assert!(matches!(&result[9].token, Token::StringValue(s) if s == "active"));
    assert!(matches!(&result[10].token, Token::Colon));
    assert!(matches!(&result[11].token, Token::Bool(true)));
    assert!(matches!(&result[12].token, Token::Comma));
    assert!(matches!(&result[13].token, Token::StringValue(s) if s == "tags"));
    assert!(matches!(&result[14].token, Token::Colon));
    assert!(matches!(&result[15].token, Token::LeftSquare));
    assert!(matches!(&result[16].token, Token::StringValue(s) if s == "a"));
    assert!(matches!(&result[17].token, Token::Comma));
    assert!(matches!(&result[18].token, Token::StringValue(s) if s == "b"));
    assert!(matches!(&result[19].token, Token::RightSquare));
    assert!(matches!(&result[20].token, Token::RightBracket));
}

#[test]
fn test_whitespace_around_braces() {
    let result = tokenize("  {  \"key\"  :  \"value\"  }  ").unwrap();
    assert_eq!(result.len(), 5);
    assert!(matches!(&result[0].token, Token::LeftBracket));
    assert!(matches!(&result[1].token, Token::StringValue(s) if s == "key"));
    assert!(matches!(&result[2].token, Token::Colon));
    assert!(matches!(&result[3].token, Token::StringValue(s) if s == "value"));
    assert!(matches!(&result[4].token, Token::RightBracket));
}
