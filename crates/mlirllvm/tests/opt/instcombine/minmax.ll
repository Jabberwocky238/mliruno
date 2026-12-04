define i32 @smin(i32 %a, i32 %b) {
  %c = icmp sgt i32 %a, %b
  %r = select i1 %c, i32 %b, i32 %a
  ret i32 %r
}

define i32 @smax(i32 %a, i32 %b) {
  %c = icmp sgt i32 %a, %b
  %r = select i1 %c, i32 %a, i32 %b
  ret i32 %r
}

define i64 @umin(i64 %a, i64 %b) {
  %c = icmp ult i64 %a, %b
  %r = select i1 %c, i64 %a, i64 %b
  ret i64 %r
}

define i8 @umax(i8 %a, i8 %b) {
  %c = icmp ult i8 %a, %b
  %r = select i1 %c, i8 %b, i8 %a
  ret i8 %r
}

define i32 @twice(i32 %a, i32 %b, i32 %d) {
  %c = icmp slt i32 %a, %b
  %r = select i1 %c, i32 %a, i32 %b
  %e = icmp slt i32 %d, %b
  %s = select i1 %e, i32 %d, i32 %b
  %t = add i32 %r, %s
  ret i32 %t
}

define i32 @not_minmax(i32 %a, i32 %b, i32 %x) {
  %c = icmp eq i32 %a, %b
  %r = select i1 %c, i32 %a, i32 %x
  ret i32 %r
}

define <4 x i32> @vector(<4 x i32> %a, <4 x i32> %b) {
  %c = icmp ugt <4 x i32> %a, %b
  %r = select <4 x i1> %c, <4 x i32> %a, <4 x i32> %b
  ret <4 x i32> %r
}
