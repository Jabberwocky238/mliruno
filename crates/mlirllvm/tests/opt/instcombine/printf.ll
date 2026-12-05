@empty = private constant [1 x i8] zeroinitializer
@x = private constant [2 x i8] c"x\00"
@pct = private constant [3 x i8] c"%%\00"
@hello = private constant [7 x i8] c"hello\0A\00"
@fmt_s = private constant [3 x i8] c"%s\00"
@fmt_c = private constant [3 x i8] c"%c\00"
@fmt_sn = private constant [4 x i8] c"%s\0A\00"
@fmt_d = private constant [4 x i8] c"%d\0A\00"
@a = private constant [2 x i8] c"a\00"
@line = private constant [5 x i8] c"abc\0A\00"
@abc = private constant [4 x i8] c"abc\00"

declare i32 @printf(ptr, ...)
declare i32 @puts(ptr)

define void @puts_empty() {
  %1 = call i32 @puts(ptr @empty)
  %2 = call i32 @puts(ptr @abc)
  ret void
}

define void @noop() {
  %1 = call i32 (ptr, ...) @printf(ptr @empty)
  %2 = call i32 (ptr, ...) @printf(ptr @fmt_s, ptr @empty)
  ret void
}

define i32 @used() {
  %1 = call i32 (ptr, ...) @printf(ptr @empty)
  %2 = call i32 (ptr, ...) @printf(ptr @hello)
  %3 = add i32 %1, %2
  ret i32 %3
}

define void @to_putchar(i8 %c) {
  %1 = call i32 (ptr, ...) @printf(ptr @x)
  %2 = call i32 (ptr, ...) @printf(ptr @pct)
  %3 = tail call i32 (ptr, ...) @printf(ptr @fmt_s, ptr @a)
  %4 = call i32 (ptr, ...) @printf(ptr @fmt_c, i8 %c)
  ret void
}

define void @to_puts(ptr %p) {
  %1 = tail call i32 (ptr, ...) @printf(ptr @hello)
  %2 = call i32 (ptr, ...) @printf(ptr @fmt_s, ptr @line)
  %3 = call i32 (ptr, ...) @printf(ptr @fmt_sn, ptr %p)
  %4 = call i32 (ptr, ...) @printf(ptr @hello)
  ret void
}

define void @stays(ptr %p, i32 %d) {
  %1 = call i32 (ptr, ...) @printf(ptr @fmt_d, i32 %d)
  %2 = call i32 (ptr, ...) @printf(ptr @fmt_s, ptr @abc)
  %3 = call i32 (ptr, ...) @printf(ptr @fmt_s, ptr %p)
  %4 = call i32 (ptr, ...) @printf(ptr %p)
  ret void
}

define void @more_strings() {
  %1 = call i32 (ptr, ...) @printf(ptr @line)
  ret void
}
