use core::panic;

#[derive(Debug, Clone)]
pub enum Tokens {
    Number(i64),
    Plus,
    Minus,
    Mul,
    SemiColon,
    Let,
    Variable(String),
    Equal,
}

pub fn lexer(tokens: Vec<String>) -> Vec<Tokens> {
    let mut lexed_tokens = Vec::<Tokens>::new();
    
    use Tokens as T;
    for token in tokens {
        let start = token.chars().next().unwrap();
        if start.is_whitespace() {
            continue;
        }

        let mut skip = true;
        match token.as_str() {
            "+" => lexed_tokens.push(T::Plus),
            "-" => lexed_tokens.push(T::Minus),
            "*" => lexed_tokens.push(T::Mul),
            "=" => lexed_tokens.push(T::Equal),
            ";;" => lexed_tokens.push(T::SemiColon),
            _ => skip = false,
        }
        if skip { continue; }

        // currently just checking if it is a number
        if start.is_numeric() || (start == '-' && token.len() > 1) {
            // it is a number
            let number = token.parse::<i64>().unwrap_or_else(|err| panic!("{err:?}"));
            lexed_tokens.push(T::Number(number));
            continue;
        }

        // this means it is a word
        match token.as_str() {
            "let" => lexed_tokens.push(T::Let),
            _ => lexed_tokens.push(T::Variable(token))
        }
    }

    return lexed_tokens;
}