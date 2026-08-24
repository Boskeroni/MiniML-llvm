use core::panic;
use std::println;

use crate::lexer::Tokens;

#[derive(Debug, Clone)]
pub enum AstNode {
    Number(i64),
    Add(Box<AstNode>, Box<AstNode>),
    Minus(Box<AstNode>, Box<AstNode>),
    Mul(Box<AstNode>, Box<AstNode>),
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
            T::Mul => {
                let prev = temp.pop().unwrap();
                let next;
                if let T::Number(e) = tokens[i] {
                    next = e;
                } else {
                    panic!("multiplying by a non-number: {:?}", tokens[i]);
                }

                temp.push(A::Mul(Box::new(prev), Box::new(A::Number(next))));
                i += 1;
            }
            T::Minus => {
                let prev = temp.pop().unwrap();
                let next;
                if let T::Number(e) = tokens[i] {
                    next = e;
                } else {
                    panic!("subtracting by a non-number");
                }

                temp.push(A::Minus(Box::new(prev), Box::new(A::Number(next))));
                i += 1;
            }
            T::Plus => {
                let prev = temp.pop().unwrap();
                let next;
                if let T::Number(e) = tokens[i] {
                    next = e;
                } else {
                    panic!("adding by a non-number");
                }

                temp.push(A::Add(Box::new(prev), Box::new(A::Number(next))));
                i += 1;
            }
            T::SemiColon => {
                assert_eq!(temp.len(), 1, "{temp:?}");
                ast.push(temp[0].clone());
            }
        }
    }

    return ast;
}