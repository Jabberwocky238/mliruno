
@str = constant [5 x i8] c"foo\0A\00"
@puts = global i32 0

define <2 x i1> @eq_poison(<2 x i8> %x) {
  ret <2 x i1> poison
}

define <2 x i1> @eq_self(<2 x i8> %x) {
  ret <2 x i1> splat (i1 true)
}

define i32 @no_puts() {
  %call = call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @str)
  ret i32 0
}

declare i32 @printf(ptr, ...)
