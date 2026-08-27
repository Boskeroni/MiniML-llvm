use core::panic;
use std::{iter::Peekable, unreachable};

use crate::lexer::Tokens;

#[derive(Debug, Copy, Clone)]
pub enum BinaryOppType {
    Mul,
    Add,
    Sub,
}

#[derive(Debug, Copy, Clone)]
pub enum BinaryCondType {
    GT,
    GE,
    EQ,
    LT,
    LE
}

#[derive(Debug, Clone)]
pub enum AstNode {
    Number(i64),
    BinaryOpp(Box<AstNode>, Box<AstNode>, BinaryOppType),
    BinaryCond(Box<AstNode>, Box<AstNode>, BinaryCondType),
    VariableAssign(String, Box<AstNode>),
    Variable(String),
    Condition(Box<AstNode>, Box<AstNode>, Box<AstNode>) // {cond} {then} {else}
}

pub fn ast(tokens: &mut Peekable<impl Iterator<Item = Tokens>>) -> Vec<AstNode> {
    let mut ast = Vec::new();

    while tokens.peek().is_some() {
        ast.push(create_ast_node(tokens));
    }

    return ast;
}

fn create_ast_node(tokens: &mut Peekable<impl Iterator<Item = Tokens>>) -> AstNode {
    let mut temp = Vec::<AstNode>::new();
    
    use Tokens as T;
    use AstNode as A;

    while tokens.peek().is_some() {
        let token = tokens.next().unwrap();
        match token {
            T::Number(e) => temp.push(A::Number(e)),
            T::Variable(name) => temp.push(A::Variable(name)),
            T::SemiColon | T::Then | T::Else => {
                // if temp has two values in it, the first should be a 
                // variable assignment
                if temp.len() == 2 {
                    if let A::VariableAssign(name, _) = &temp[0] {
                        return A::VariableAssign(name.to_string(), Box::new(temp[1].clone()));
                    }
                    if let A::BinaryCond(prev, _, cond) = &temp[0] {
                        // this should have been its own function I feel like
                        let lhs = prev.clone();
                        let rhs = temp[1].clone();
                        let cond = *cond;

                        return A::BinaryCond(lhs, Box::new(rhs), cond);
                    }
                }

                assert_eq!(temp.len(), 1, "{temp:?}");
                return temp[0].clone();
            }
            T::Let => {
                // next token must be a variable followed by an equals sign
                let var_name;
                if let T::Variable(name) = tokens.next().unwrap() {
                    var_name = name;
                } else {
                    panic!("Let not properly handled");
                }

                if let T::Equals = tokens.next().unwrap() { } else { panic!("no equals sign after variable") }

                assert!(temp.is_empty(), "You placed a let in the middle of an expression");
                
                // this is temporary, the actual value will get added later
                temp.push(A::VariableAssign(var_name.to_string(), Box::new(AstNode::Number(-1))));
            },
            T::If => {
                // this looks so clean but there is no way it is correct
                let cond = create_ast_node(tokens);
                let then = create_ast_node(tokens);
                let elss = create_ast_node(tokens);

                return A::Condition(Box::new(cond), Box::new(then), Box::new(elss));
            }
            T::Cond(cond) => {
                let prev = temp.pop().unwrap();

                use BinaryCondType as B;
                let cond_type = match cond.as_str() {
                    ">" => B::GT,
                    ">=" => B::GE,
                    "==" => B::EQ,
                    "<" => B::LT,
                    "<=" => B::LE,
                    _ => unreachable!(),
                };
                temp.push(A::BinaryCond(Box::new(prev), Box::new(A::Number(-1)), cond_type))
            }
            e => {
                let prev = temp.pop().unwrap();
                let next;

                match tokens.next().unwrap() {
                    T::Number(e) => next = A::Number(e),
                    T::Variable(e) => next = A::Variable(e),
                    _ => unreachable!(),
                }

                use BinaryOppType as B;
                let opp_type = match e {
                    T::Minus => B::Sub,
                    T::Mul => B::Mul,
                    T::Plus => B::Add,
                    _ => panic!("invalid"),
                };

                temp.push(A::BinaryOpp(Box::new(prev), Box::new(next), opp_type));
            }
        }
    }

    panic!("line was never closed");
}