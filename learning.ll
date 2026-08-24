; ModuleId = 'miniml'
source_filename = "example.miniml"
target triple = "x86_64-pc-linux-gnu"

@.str = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @main() {
    %1 = getelementptr inbounds [4 x i8], [4 x i8]* @.str, i64 0, i64 0
    
	%2 = add i32 5, 0
	%3 = add i32 7, 0
	%4 = mul i32 %2, %3
	%5 = add i32 2, 0
	%6 = sub i32 %4, %5
	%7 = add i32 19, 0
	%8 = add i32 %6, %7
	%9 = add i32 2007, 0
	%10 = mul i32 %8, %9
	%11 = call i32 (i8*, ...) @printf(i8* %1, i32 %10)
    ret i32 0
}

declare i32 @printf(i8*, ...)
    