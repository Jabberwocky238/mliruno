target datalayout = "e-p:64:64"

define i1 @and(i32 %x) {
  %1 = add i32 %x, -1
  %r = icmp ult i32 %1, 9
  ret i1 %r
}

define i1 @or(i32 %x) {
  %r = icmp ugt i32 %x, 10
  ret i1 %r
}

define i1 @kept(i1 %a, i1 %b) {
  %r = select i1 %a, i1 %b, i1 false
  ret i1 %r
}

define ptr @ptr_back(ptr %p) {
  ret ptr %p
}

define i64 @int_back(i64 %x) {
  ret i64 %x
}
