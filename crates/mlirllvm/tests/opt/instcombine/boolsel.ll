; a select of booleans as and / or where the other value is poison only when the condition is;
; an int and a pointer cast back where the data layout keeps every bit
target datalayout = "e-p:64:64"

define i1 @and(i32 %x) {
  %a = icmp sgt i32 %x, 0
  %b = icmp slt i32 %x, 10
  %r = select i1 %a, i1 %b, i1 false
  ret i1 %r
}

define i1 @or(i32 %x) {
  %a = icmp sgt i32 %x, 10
  %b = icmp slt i32 %x, 0
  %r = select i1 %a, i1 true, i1 %b
  ret i1 %r
}

define i1 @kept(i1 %a, i1 %b) {
  %r = select i1 %a, i1 %b, i1 false
  ret i1 %r
}

define ptr @ptr_back(ptr %p) {
  %v = ptrtoint ptr %p to i64
  %q = inttoptr i64 %v to ptr
  ret ptr %q
}

define i64 @int_back(i64 %x) {
  %p = inttoptr i64 %x to ptr
  %v = ptrtoint ptr %p to i64
  ret i64 %v
}
