; instcombine keeping its results valid: a compare of vectors simplified (of poison, of itself)
; a vector of i1; printf not made puts where @puts is a global of another kind.

@str = constant [5 x i8] c"foo\0A\00"
@puts = global i32 0

define <2 x i1> @eq_poison(<2 x i8> %x) {
  %r = icmp eq <2 x i8> %x, <i8 poison, i8 poison>
  ret <2 x i1> %r
}

define <2 x i1> @eq_self(<2 x i8> %x) {
  %r = icmp eq <2 x i8> %x, %x
  ret <2 x i1> %r
}

define i32 @no_puts() {
  %call = call i32 (ptr, ...) @printf(ptr @str)
  ret i32 0
}

declare i32 @printf(ptr, ...)
