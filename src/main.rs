use std::{env, fs, println};

use crate::llvm_ir::output_llvm;

mod tokenizer;
mod lexer;
mod ast;
mod llvm_ir;

fn main() {
    // all our values
    let path = env::args().nth(1).unwrap();
    let file = fs::read_to_string(path).unwrap();

    let tokens = tokenizer::tokenize(file);
    let lexed = lexer::lexer(tokens);
    let ast = ast::ast(lexed);
    println!("{ast:?}");

    output_llvm("learning.ll", ast);
}
