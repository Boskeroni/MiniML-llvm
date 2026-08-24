pub fn tokenize(file: String) -> Vec<String> {
    // so far just do numbers
    let mut temp = String::new();
    let mut tokens = Vec::<String>::new();

    for c in file.chars() {
        if c.is_whitespace() {
            if !temp.is_empty() {
                tokens.push(temp.clone());
                temp.clear();
            }

            continue;
        }
        if c == ';' {
            // check if this is the first or second
            if temp == ";" {
                tokens.push(";;".to_string());
                temp.clear();
                continue;
            } else if !temp.is_empty() {
                tokens.push(temp.clone());
                temp.clear();
            }
        }

        temp.push(c);
    }

    if !temp.is_empty() {
        tokens.push(temp.clone());
    }

    return tokens;
}