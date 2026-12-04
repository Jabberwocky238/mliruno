define i1 @sext_const(i8 %x) {
  %s = sext i8 %x to i32
  %a = icmp sgt i32 %s, 96
  ret i1 %a
}

define i1 @zext_signed(i8 %x) {
  %s = zext i8 %x to i32
  %a = icmp slt i32 %s, 100
  ret i1 %a
}

define i1 @zext_too_big(i8 %x) {
  %s = zext i8 %x to i32
  %a = icmp ult i32 %s, 1000
  ret i1 %a
}

define i1 @ext_ext(i8 %x, i16 %y) {
  %a = sext i8 %x to i32
  %b = sext i16 %y to i32
  %c = icmp slt i32 %a, %b
  ret i1 %c
}

define i1 @range_and(i8 %x) {
  %a = icmp sgt i8 %x, 96
  %b = icmp slt i8 %x, 123
  %c = and i1 %a, %b
  ret i1 %c
}

define i1 @range_or(i32 %x) {
  %a = icmp ult i32 %x, 10
  %b = icmp ugt i32 %x, 20
  %c = or i1 %a, %b
  ret i1 %c
}

define i1 @range_mask(i32 %x) {
  %a = icmp eq i32 %x, 4
  %b = icmp eq i32 %x, 6
  %c = or i1 %a, %b
  ret i1 %c
}

define i1 @range_add(i32 %x) {
  %y = add i32 %x, 5
  %a = icmp ult i32 %y, 10
  %b = icmp eq i32 %x, 5
  %c = or i1 %a, %b
  ret i1 %c
}

define i32 @lobit(i32 %n) {
  %c = icmp slt i32 %n, 0
  %d = zext i1 %c to i32
  ret i32 %d
}

define i32 @sign(i32 %m, i32 %n) {
  %a = icmp sgt i32 %m, 0
  %b = zext i1 %a to i32
  %c = icmp slt i32 %n, 0
  %d = zext i1 %c to i32
  %e = sub nsw i32 %b, %d
  ret i32 %e
}

define i64 @lobit_wide(i32 %n) {
  %c = icmp slt i32 %n, 0
  %d = zext i1 %c to i64
  ret i64 %d
}
