# MiniML-llvm

A compiler for MiniML, a small ML-family functional language, written from scratch in Rust. It compiles MiniML source to LLVM IR with **zero dependencies**: the lexer, parser and code generator are all hand-written, and the IR is emitted as text rather than through LLVM bindings.

> **Status:** work in progress. See [Language support](#language-support) for what compiles today.

## Example
MiniML source:

```ocaml
let x = 10 ;;
if x >= 10 then 10 * x else 2019 - x ;;

fun f ( n : int ) : int is 
    n ;;

f(20) ;;
```

Emitted LLVM IR:

```llvm
; ModuleId = 'miniml'
source_filename = "example.miniml"
target triple = "x86_64-pc-linux-gnu"

@.str = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define internal i64 @f (ptr i64i64 %n: )
	%14 = add i32 %n, 0

define i32 @main() {
    %1 = getelementptr inbounds [4 x i8], [4 x i8]* @.str, i64 0, i64 0
    
	%x = add i32 10, 0
	%3 = add i32 %x, 0
	%4 = add i32 10, 0
	%cond2 = icmp sge i32 %3, %4
	br i1 %cond2, label %label5, label %label6
label5:
	%7 = add i32 %x, 0
	%8 = mul i32 10, %7
	br label %merge11
label6:
	%9 = add i32 %x, 0
	%10 = sub i32 2019, %9
	br label %merge11
merge11:
	%12 = phi i32 [ %8, %label5 ], [ %10, %label6 ]
	%13 = call i32 (i8*, ...) @printf(i8* %1, i32 %12)
	%15 = call i32 (i8*, ...) @printf(i8* %1, i32 %14)
	%16 = add i32 %f(20), 0
	%17 = call i32 (i8*, ...) @printf(i8* %1, i32 %16)
    ret i32 0
}

declare i32 @printf(i8*, ...)
    
```

## How it works
- **Lexer:** hand-written, turns source text into tokens.
- **Parser:** hand-written recursive descent, builds the AST.
- **Code generator:** walks the AST and writes LLVM IR as text.

Because there are no LLVM bindings (no `inkwell`, no `llvm-sys`), the compiler builds with nothing but `cargo`. LLVM is only needed to run the IR it produces.

## Language support

| Feature | State |
| --- | --- |
| Arithmetic expressions | Done |
| `let` bindings | Done |
| Conditionals | Done |
| First-class functions | Done |
| Higher-order functions | Done |

## Getting started

### Requirements

- A recent stable [Rust toolchain](https://rustup.rs/) to build the compiler
- LLVM tools (`clang` or `lli`) to run the IR it emits

### Build

```sh
git clone https://github.com/Boskeroni/MiniML-llvm.git
cd MiniML-llvm
cargo build --release
```

### Compile and run a program
```sh
# compile MiniML to LLVM IR
cargo run --release -- miniml/<program> > out.ll

# run it directly with the LLVM interpreter
lli out.ll

# or build a native executable
clang out.ll -o out
./out
```

## Project layout

```
src/      the compiler: lexer, parser, code generator
miniml/   example MiniML programs
```

<!-- TODO: list what you learned from, as in your other READMEs. The LLVM Language Reference is the obvious first entry:
- [LLVM Language Reference](https://llvm.org/docs/LangRef.html)
-->
