; ModuleId = 'miniml'
source_filename = "example.miniml"
target triple = "x86_64-pc-linux-gnu"

@.str = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @main() {
    %1= getelementptr inbounds [4 x i8], [4 x i8]* @.str, i64 0, i64 0
    
	%3 = call i32 (i8*, ...) @printf(i8* %1, i32 -3)
	%4 = call i32 (i8*, ...) @printf(i8* %1, i32 200)
	%5 = call i32 (i8*, ...) @printf(i8* %1, i32 99)
    ret i32 0
}

declare i32 @printf(i8*, ...)
    