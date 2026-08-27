use std::{fs, sync::atomic::{AtomicUsize, Ordering}};

use crate::ast::AstNode;
static COUNT: AtomicUsize = AtomicUsize::new(1);

pub fn output_llvm(filename: &str, tree: Vec<AstNode>) {
    let mut file = String::new();

    let mut lines = String::new();
    for ast in tree {
        let print_line = !matches!(ast, AstNode::VariableAssign(_, _));

        lines.push_str(&handle_ast(ast));
        // get the newest COUNT

        if print_line {
            COUNT.fetch_add(1, Ordering::SeqCst);
            let c = COUNT.load(Ordering::SeqCst);

            // make sure we print out whatever our last value is
            lines.push_str(&format!("\n\t%{c} = call i32 (i8*, ...) @printf(i8* %1, i32 %{})", c-1));
        }

    }

    file.push_str(&format!("; ModuleId = 'miniml'
source_filename = \"example.miniml\"
target triple = \"x86_64-pc-linux-gnu\"

@.str = private unnamed_addr constant [4 x i8] c\"%d\\0A\\00\", align 1

define i32 @main() {{
    %1 = getelementptr inbounds [4 x i8], [4 x i8]* @.str, i64 0, i64 0
    {lines}
    ret i32 0
}}

declare i32 @printf(i8*, ...)
    ", ));

    fs::write(filename, file).unwrap();
}

// possibly return two strings, one for the main function and one for the header
fn handle_ast(ast: AstNode) -> String {
    let mut s = String::new();

    // set the variable
    use AstNode as A;
    match ast {
        A::Number(num) => {
            COUNT.fetch_add(1, Ordering::SeqCst);
            let c = COUNT.load(Ordering::SeqCst);

            s.push_str(&format!("\n\t%{c} = add i32 {num}, 0"))
        }
        A::Variable(name) => {
            COUNT.fetch_add(1, Ordering::SeqCst);
            let c = COUNT.load(Ordering::SeqCst);

            s.push_str(&format!("\n\t%{c} = add i32 %{name}, 0"))         
        }
        A::BinaryOpp(num1, num2, opp) => {
            let param1_s;
            if let A::Number(e) = *num1 {
                param1_s = format!("{e}");
            } else {
                s.push_str(&handle_ast(*num1));
                param1_s = format!("%{}", COUNT.load(Ordering::SeqCst));
            }

            let param2_s;
            if let A::Number(e) = *num2 {
                param2_s = format!("{e}");
            } else {
                s.push_str(&handle_ast(*num2));
                param2_s = format!("%{}", COUNT.load(Ordering::SeqCst));
            }

            COUNT.fetch_add(1, Ordering::SeqCst);
            let c = COUNT.load(Ordering::SeqCst);

            use crate::ast::BinaryOppType as B;
            let opp_str = match opp {
                B::Add => "add",
                B::Mul => "mul",
                B::Sub => "sub",
            };

            s.push_str(&format!("\n\t%{c} = {opp_str} i32 {param1_s}, {param2_s}"));
        }
        A::VariableAssign(name, num) => {
            // this should be easy
            s.push_str(&handle_ast(*num));
            let num1_c = COUNT.load(Ordering::SeqCst);

            s.push_str(&format!("\n\t%{name} = add i32 %{num1_c}, 0"));
        }
        A::Condition(_cond, _then, _other) => {

        }
        A::BinaryCond(_, _, _) => {
            
        }
    }

    return s;
}