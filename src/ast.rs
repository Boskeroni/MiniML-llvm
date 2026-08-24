use core::panic;

use crate::lexer::Tokens;

#[derive(Debug, Copy, Clone)]
pub enum BinaryOppType {
    Mul,
    Add,
    Sub
}

#[derive(Debug, Clone)]
pub enum AstNode {
    Number(i64),
    BinaryOpp(Box<AstNode>, Box<AstNode>, BinaryOppType)
}

pub fn ast(tokens: Vec<Tokens>) -> Vec<AstNode> {
    let mut ast = Vec::<AstNode>::new();

    let mut i = 0;
    let mut temp = Vec::<AstNode>::new();
    
    use Tokens as T;
    use AstNode as A;
    while i < tokens.len() {
        let token = tokens[i];
        i += 1;
        match token {
            T::Number(e) => temp.push(A::Number(e)),
            T::SemiColon => {
                assert_eq!(temp.len(), 1, "{temp:?}");
                ast.push(temp[0].clone());
            }
            e => {
                let prev = temp.pop().unwrap();
                let next;
                if let T::Number(e) = tokens[i] {
                    next = e;
                } else {
                    panic!("binary operation by a non-number: {:?}", tokens[i]);
                }

                use BinaryOppType as B;
                let opp_type = match e {
                    T::Minus => B::Sub,
                    T::Mul => B::Mul,
                    T::Plus => B::Add,
                    _ => panic!("invalid"),
                };

                temp.push(A::BinaryOpp(Box::new(prev), Box::new(A::Number(next)), opp_type));
                i += 1;
            }
        }
    }

    return ast;
}