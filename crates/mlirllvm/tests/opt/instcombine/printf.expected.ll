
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
@str = private unnamed_addr constant [6 x i8] c"hello\00", align 1
@str.1 = private unnamed_addr constant [4 x i8] c"abc\00", align 1
@str.2 = private unnamed_addr constant [6 x i8] c"hello\00", align 1
@str.3 = private unnamed_addr constant [4 x i8] c"abc\00", align 1

declare i32 @printf(ptr, ...)

; Function Attrs: nofree nounwind
declare noundef i32 @puts(ptr noundef readonly captures(none)) #0

define void @puts_empty() {
  %putchar = call i32 @putchar(i32 10)
  %1 = call i32 @puts(ptr noundef nonnull dereferenceable(1) @abc)
  ret void
}

define void @noop() {
  ret void
}

define i32 @used() {
  %1 = call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @hello)
  ret i32 %1
}

define void @to_putchar(i8 %c) {
  %putchar = call i32 @putchar(i32 120)
  %putchar1 = call i32 @putchar(i32 37)
  %putchar2 = tail call i32 @putchar(i32 97)
  %1 = zext i8 %c to i32
  %putchar3 = call i32 @putchar(i32 %1)
  ret void
}

define void @to_puts(ptr %p) {
  %puts = tail call i32 @puts(ptr nonnull dereferenceable(1) @str)
  %puts1 = call i32 @puts(ptr nonnull dereferenceable(1) @str.1)
  %puts2 = call i32 @puts(ptr nonnull dereferenceable(1) %p)
  %puts3 = call i32 @puts(ptr nonnull dereferenceable(1) @str.2)
  ret void
}

define void @stays(ptr %p, i32 %d) {
  %1 = call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @fmt_d, i32 %d)
  %2 = call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @fmt_s, ptr nonnull @abc)
  %3 = call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @fmt_s, ptr %p)
  %4 = call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) %p)
  ret void
}

define void @more_strings() {
  %puts = call i32 @puts(ptr nonnull dereferenceable(1) @str.3)
  ret void
}

; Function Attrs: nofree nounwind
declare noundef i32 @putchar(i32 noundef) #0

attributes #0 = { nofree nounwind }
