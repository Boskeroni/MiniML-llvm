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
    BinaryOpp(Box<AstNode>, Box<AstNode>, BinaryOppType),
    VariableAssign(String, Box<AstNode>),
    Variable(String),
}

pub fn ast(tokens: Vec<Tokens>) -> Vec<AstNode> {
    let mut ast = Vec::<AstNode>::new();

    let mut i = 0;
    let mut temp = Vec::<AstNode>::new();
    
    use Tokens as T;
    use AstNode as A;
    while i < tokens.len() {
        let token = tokens[i].clone();
        i += 1;
        match token {
            T::Number(e) => temp.push(A::Number(e)),
            T::Variable(name) => temp.push(A::Variable(name)),
            T::SemiColon => {
                // if temp has two values in it, the first should be a 
                // variable assignment
                if temp.len() == 2 {
                    if let A::VariableAssign(name, _) = &temp[0] {
                        ast.push(A::VariableAssign(name.to_string(), Box::new(temp[1].clone())));
                        temp.clear();
                        continue;
                    }
                }

                assert_eq!(temp.len(), 1, "{temp:?}");
                ast.push(temp[0].clone());
                temp.clear();
            }
            T::Let => {
                // next token must be a variable followed by an equals sign
                let var_name;
                if let T::Variable(name) = &tokens[i] {
                    var_name = name;
                } else {
                    panic!("Let not properly handled");
                }

                if let T::Equal = &tokens[i+1] { } else { panic!("no equals sign after variable") }

                assert!(temp.is_empty(), "You placed a let in the middle of an expression");
                
                // this is temporary, the actual value will get added later
                temp.push(A::VariableAssign(var_name.to_string(), Box::new(AstNode::Number(-1))));

                i += 2
            },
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