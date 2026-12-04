target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128"

define i8 @add_sext(i8 %x) {
  %s = sext i8 %x to i32
  %a = add nsw i32 %s, -32
  %t = trunc nuw nsw i32 %a to i8
  ret i8 %t
}

define i8 @lshr_no(i32 %x) {
  %a = lshr i32 %x, 3
  %t = trunc i32 %a to i8
  ret i8 %t
}

define i8 @select(i1 %c, i8 %x, i8 %y) {
  %a = zext i8 %x to i32
  %b = zext i8 %y to i32
  %s = select i1 %c, i32 %a, i32 7
  %d = add i32 %s, %b
  %t = trunc i32 %d to i8
  ret i8 %t
}

define i8 @multi_use(i8 %x, ptr %p) {
  %a = zext i8 %x to i32
  %b = add i32 %a, %a
  store i32 %b, ptr %p, align 4
  %t = trunc i32 %b to i8
  ret i8 %t
}

define i16 @twice(i32 %x, i32 %y) {
  %a = zext i32 %x to i64
  %b = zext i32 %y to i64
  %c = mul i64 %a, %b
  %d = lshr i64 %c, 2
  %t = trunc i64 %d to i16
  ret i16 %t
}

define i8 @loop(i8 %n) {
entry:
  %e = zext i8 %n to i32
  br label %l
l:
  %p = phi i32 [ %e, %entry ], [ %q, %l ]
  %q = add i32 %p, 3
  %t = trunc i32 %q to i8
  %c = icmp eq i8 %t, 0
  br i1 %c, label %x, label %l
x:
  ret i8 %t
}
