; instcombine: icmp of shifts by constants (foldICmpShrConstant), of and-masks
; (foldICmpAndConstConst), x u> SMAX as a sign test; (X >> C) << C as an and.

define i1 @a(i8 %x) {
  %s = lshr i8 %x, 7
  %c = icmp ne i8 %s, 0
  ret i1 %c
}
define i1 @b(i8 %x) {
  %s = lshr i8 %x, 3
  %c = icmp ne i8 %s, 0
  ret i1 %c
}
define i1 @c(i8 %x) {
  %s = lshr i8 %x, 3
  %c = icmp eq i8 %s, 0
  ret i1 %c
}
define i1 @d(i8 %x) {
  %s = lshr i8 %x, 3
  %c = icmp eq i8 %s, 5
  ret i1 %c
}
define i1 @e(i8 %x) {
  %s = ashr i8 %x, 3
  %c = icmp ne i8 %s, 0
  ret i1 %c
}

define i1 @and_a(i8 %x) {
  %s = and i8 %x, -8
  %c = icmp ne i8 %s, 0
  ret i1 %c
}
define i1 @and_b(i8 %x) {
  %s = and i8 %x, -128
  %c = icmp ne i8 %s, 0
  ret i1 %c
}
define i1 @and_c(i8 %x) {
  %c = icmp ugt i8 %x, 127
  ret i1 %c
}

define i1 @and_one(i32 %x) {
  %m = and i32 %x, 1
  %c = icmp ne i32 %m, 0
  ret i1 %c
}

define i1 @ashr_ult(i32 %x) {
  %s = ashr i32 %x, 4
  %c = icmp ult i32 %s, 1000
  ret i1 %c
}

define i1 @ashr_sgt(i32 %x) {
  %s = ashr i32 %x, 4
  %c = icmp sgt i32 %s, 10
  ret i1 %c
}

define i1 @lshr_ugt(i32 %x) {
  %s = lshr i32 %x, 4
  %c = icmp ugt i32 %s, 10
  ret i1 %c
}

define i1 @exact_eq(i32 %x) {
  %s = lshr exact i32 %x, 4
  %c = icmp eq i32 %s, 3
  ret i1 %c
}

define i64 @shl_lshr(i64 %x) {
  %s = lshr i64 %x, 1
  %t = shl nuw i64 %s, 1
  ret i64 %t
}

define i32 @umax_kept(i32 %x) {
  %c = icmp ugt i32 %x, 2147483647
  %m = select i1 %c, i32 %x, i32 2147483647
  ret i32 %m
}
