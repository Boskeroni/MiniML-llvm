#[derive(Debug, Copy, Clone)]
pub enum Tokens {
    Number(i64),
    SemiColon,
}

pub fn lexer(tokens: Vec<String>) -> Vec<Tokens> {
    let mut lexed_tokens = Vec::<Tokens>::new();
    
    use Tokens as T;
    for token in tokens {
        let start = token.chars().next().unwrap();

        // currently just checking if it is a number
        if start.is_numeric() || start == '-' {
            // it is a number
            let number = token.parse::<i64>().unwrap();
            lexed_tokens.push(T::Number(number));
            continue;
        }

        if start == ';' {
            lexed_tokens.push(T::SemiColon);
            continue;
        }
    }

    return lexed_tokens;
}