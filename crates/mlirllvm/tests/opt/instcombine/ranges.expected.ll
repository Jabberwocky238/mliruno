
define i1 @sext_const(i8 %x) {
  %a = icmp sgt i8 %x, 96
  ret i1 %a
}

define i1 @zext_signed(i8 %x) {
  %a = icmp ult i8 %x, 100
  ret i1 %a
}

define i1 @zext_too_big(i8 %x) {
  ret i1 true
}

define i1 @ext_ext(i8 %x, i16 %y) {
  %1 = sext i8 %x to i16
  %c = icmp sgt i16 %y, %1
  ret i1 %c
}

define i1 @range_and(i8 %x) {
  %1 = add i8 %x, -97
  %c = icmp ult i8 %1, 26
  ret i1 %c
}

define i1 @range_or(i32 %x) {
  %1 = add i32 %x, -21
  %c = icmp ult i32 %1, -11
  ret i1 %c
}

define i1 @range_mask(i32 %x) {
  %1 = and i32 %x, -3
  %c = icmp eq i32 %1, 4
  ret i1 %c
}

define i1 @range_add(i32 %x) {
  %1 = add i32 %x, 5
  %c = icmp ult i32 %1, 11
  ret i1 %c
}

define i32 @lobit(i32 %n) {
  %n.lobit = lshr i32 %n, 31
  ret i32 %n.lobit
}

define i32 @sign(i32 %m, i32 %n) {
  %a = icmp sgt i32 %m, 0
  %b = zext i1 %a to i32
  %n.lobit.neg = ashr i32 %n, 31
  %e = add nsw i32 %n.lobit.neg, %b
  ret i32 %e
}

define i64 @lobit_wide(i32 %n) {
  %n.lobit = lshr i32 %n, 31
  %d = zext nneg i32 %n.lobit to i64
  ret i64 %d
}
