use std::{fs, sync::atomic::{AtomicUsize, Ordering}};

use crate::ast::AstNode::{self, Number};
static COUNT: AtomicUsize = AtomicUsize::new(1);

pub fn output_llvm(filename: &str, tree: Vec<AstNode>) {
    let mut file = String::new();

    let print_lines = print_lines(tree);

    file.push_str(&format!("; ModuleId = 'miniml'
source_filename = \"example.miniml\"
target triple = \"x86_64-pc-linux-gnu\"

@.str = private unnamed_addr constant [4 x i8] c\"%d\\0A\\00\", align 1

define i32 @main() {{
    %1 = getelementptr inbounds [4 x i8], [4 x i8]* @.str, i64 0, i64 0
    {print_lines}
    ret i32 0
}}

declare i32 @printf(i8*, ...)
    ", ));

    fs::write(filename, file).unwrap();
}

fn print_lines(tree: Vec<AstNode>) -> String {
    let mut s = String::new();

    for number in tree {
        let numbe;
        if let Number(num) = number {
            numbe = num;
        } else {
            panic!("");
        }

        // get the newest COUNT
        COUNT.fetch_add(1, Ordering::SeqCst);
        let c = COUNT.load(Ordering::SeqCst);
        s.push_str(&format!("\n\t%{c} = call i32 (i8*, ...) @printf(i8* %1, i32 {numbe})"));
    }

    return s;
}