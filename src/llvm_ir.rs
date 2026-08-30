use core::panic;
use std::{format, fs, sync::atomic::{AtomicUsize, Ordering}};

use crate::ast::{AstNode, BinaryCondType};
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
        A::Condition(cond, then, other) => {
            // firstly need to handle the condition
            COUNT.fetch_add(1, Ordering::SeqCst);
            let c = COUNT.load(Ordering::SeqCst);


            use AstNode as A;
            let (left_c, right_c, symbol);
            if let A::BinaryCond(lhs, rhs, sym) = *cond {
                s.push_str(&handle_ast(*lhs));
                left_c = COUNT.load(Ordering::SeqCst);

                s.push_str(&handle_ast(*rhs));
                right_c = COUNT.load(Ordering::SeqCst);

                use BinaryCondType as B;
                symbol = match sym {
                    B::EQ => "eq",
                    B::GE => "sge",
                    B::GT => "sgt",
                    B::LE => "sle",
                    B::LT => "slt",
                };
            } else { panic!("condition should always start with comparison") }

            s.push_str(&format!("\n\t%cond{c} = icmp {symbol} i32 %{left_c}, %{right_c}"));

            // how would I get the label of something I havent yet programmed
            COUNT.fetch_add(1, Ordering::SeqCst);
            let label1_c = COUNT.load(Ordering::SeqCst);

            COUNT.fetch_add(1, Ordering::SeqCst);
            let label2_c = COUNT.load(Ordering::SeqCst);
            s.push_str(&format!("\n\tbr i1 %cond{c}, label %label{label1_c}, label %label{label2_c}"));
            
            // done for the THEN
            let then_block = handle_ast(*then);
            let final_then_c = COUNT.load(Ordering::SeqCst);

            let else_block = handle_ast(*other);
            let final_else_c = COUNT.load(Ordering::SeqCst);

            // make sure the same variable is final on both
            COUNT.fetch_add(1, Ordering::SeqCst);
            let base_c = COUNT.load(Ordering::SeqCst);

            COUNT.fetch_add(1, Ordering::SeqCst);
            let merge_c = COUNT.load(Ordering::SeqCst);

            s.push_str(&format!("\nlabel{label1_c}:"));
            s.push_str(&then_block);
            s.push_str(&format!("\n\tbr label %merge{merge_c}"));

            s.push_str(&format!("\nlabel{label2_c}:"));
            s.push_str(&else_block);
            s.push_str(&format!("\n\tbr label %merge{merge_c}"));

            // now creat the merge
            s.push_str(&format!("\nmerge{merge_c}:"));

            // now use the phi node to merge the branches properly
            COUNT.fetch_add(1, Ordering::SeqCst);
            let phi_c = COUNT.load(Ordering::SeqCst);

            s.push_str(&format!("\n\t%{phi_c} = phi i32 [ %{final_then_c}, %label{label1_c} ], [ %{final_else_c}, %label{label2_c} ]"));
        }
        _ => {}
    }

    return s;
}