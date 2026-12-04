target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128"

define i8 @add_sext(i8 %x) {
  %a = add i8 %x, -32
  ret i8 %a
}

define i8 @lshr_no(i32 %x) {
  %a = lshr i32 %x, 3
  %t = trunc i32 %a to i8
  ret i8 %t
}

define i8 @select(i1 %c, i8 %x, i8 %y) {
  %s = select i1 %c, i8 %x, i8 7
  %d = add i8 %s, %y
  ret i8 %d
}

define i8 @multi_use(i8 %x, ptr %p) {
  %a = zext i8 %x to i32
  %b = shl nuw nsw i32 %a, 1
  store i32 %b, ptr %p, align 4
  %t = trunc i32 %b to i8
  ret i8 %t
}

define i16 @twice(i32 %x, i32 %y) {
  %c = mul i32 %x, %y
  %d = lshr i32 %c, 2
  %t = trunc i32 %d to i16
  ret i16 %t
}

define i8 @loop(i8 %n) {
entry:
  %e = zext i8 %n to i32
  br label %l

l:                                                ; preds = %l, %entry
  %p = phi i32 [ %e, %entry ], [ %q, %l ]
  %q = add i32 %p, 3
  %t = trunc i32 %q to i8
  %c = icmp eq i8 %t, 0
  br i1 %c, label %x, label %l

x:                                                ; preds = %l
  ret i8 %t
}
