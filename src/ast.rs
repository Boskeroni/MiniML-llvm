use crate::lexer::Tokens;

#[derive(Debug, Clone)]
pub enum AstNode {
    Number(i64),
}

pub fn ast(tokens: Vec<Tokens>) -> Vec<AstNode> {
    let mut ast = Vec::<AstNode>::new();

    use Tokens as T;
    use AstNode as A;

    for token in tokens {
        // build on it, currently we only support numbers
        if let T::Number(e) = token {
            ast.push(A::Number(e));
        }
    }

    return ast;
}