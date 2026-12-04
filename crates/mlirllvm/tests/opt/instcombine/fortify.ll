target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "arm64-apple-macosx14.0.0"

@.str = private unnamed_addr constant [6 x i8] c"hello\00", align 1
@.str.1 = private unnamed_addr constant [6 x i8] c"%s=%d\00", align 1
@.str.2 = private unnamed_addr constant [2 x i8] c"k\00", align 1
@long = private unnamed_addr constant [12 x i8] c"hello world\00", align 1

define i32 @copies(ptr noundef %p) #0 {
  %1 = alloca [64 x i8], align 1
  %2 = call ptr @__strcpy_chk(ptr noundef %1, ptr noundef @.str, i64 noundef 64) #1
  %3 = call i32 @strcmp(ptr noundef %1, ptr noundef @.str) #1
  %4 = icmp sgt i32 %3, 0
  %5 = zext i1 %4 to i32
  %6 = call i32 @strcmp(ptr noundef %1, ptr noundef @.str) #1
  %7 = icmp slt i32 %6, 0
  %8 = sext i1 %7 to i32
  %9 = add i32 %5, %8
  %10 = call i32 @strcmp(ptr noundef @.str, ptr noundef %1) #1
  %11 = add i32 %9, %10
  %12 = call i32 @strcmp(ptr noundef %p, ptr noundef @.str) #1
  %13 = icmp eq i32 %12, 0
  %14 = zext i1 %13 to i32
  %15 = add i32 %11, %14
  ret i32 %15
}

define ptr @checked(ptr noundef %d, ptr noundef %s) #0 {
  %1 = call ptr @__strcpy_chk(ptr noundef %d, ptr noundef %s, i64 noundef -1) #1
  %2 = call ptr @__strcpy_chk(ptr noundef %1, ptr noundef @long, i64 noundef 8) #1
  %3 = call ptr @__strcpy_chk(ptr noundef %2, ptr noundef %s, i64 noundef 16) #1
  ret ptr %3
}

define i32 @prints(ptr noundef %d, i64 noundef %n, i32 noundef %v) #0 {
  %1 = alloca [64 x i8], align 1
  %2 = call i32 (ptr, i64, i32, i64, ptr, ...) @__snprintf_chk(ptr noundef %1, i64 noundef 64, i32 noundef 0, i64 noundef 64, ptr noundef @.str.1, ptr noundef @.str.2, i32 noundef %v) #1
  %3 = call i32 (ptr, i64, i32, i64, ptr, ...) @__snprintf_chk(ptr noundef %d, i64 noundef %n, i32 noundef 0, i64 noundef %n, ptr noundef @.str.1, ptr noundef @.str.2, i32 noundef %2) #1
  %4 = call i32 (ptr, i64, i32, i64, ptr, ...) @__snprintf_chk(ptr noundef %d, i64 noundef 8, i32 noundef 1, i64 noundef 64, ptr noundef @.str.1, ptr noundef @.str.2, i32 noundef %3) #1
  %5 = call i32 (ptr, i64, i32, i64, ptr, ...) @__snprintf_chk(ptr noundef %d, i64 noundef 128, i32 noundef 0, i64 noundef 64, ptr noundef @.str.1, ptr noundef @.str.2, i32 noundef %4) #1
  %6 = call i32 (ptr, ...) @printf(ptr noundef @.str.1, ptr noundef %1, i32 noundef %5)
  ret i32 %6
}

declare ptr @__strcpy_chk(ptr noundef, ptr noundef, i64 noundef) #1

declare i32 @strcmp(ptr noundef, ptr noundef) #1

declare i32 @__snprintf_chk(ptr noundef, i64 noundef, i32 noundef, i64 noundef, ptr noundef, ...) #2

declare i32 @printf(ptr noundef, ...) #2

attributes #0 = { noinline nounwind ssp uwtable(sync) "frame-pointer"="non-leaf" }
attributes #1 = { nounwind }
attributes #2 = { "frame-pointer"="non-leaf" }
