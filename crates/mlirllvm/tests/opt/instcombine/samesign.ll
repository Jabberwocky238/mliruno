define i1 @dominated(ptr %p) {
  %x = load i32, ptr %p, align 4
  %c = icmp sgt i32 %x, -1
  br i1 %c, label %a, label %b
a:
  %e = icmp slt i32 %x, 7
  ret i1 %e
b:
  %d = icmp ult i32 %x, -7
  ret i1 %d
}

define i1 @known(i32 %y) {
  %x = and i32 %y, 255
  %d = icmp slt i32 %x, 7
  ret i1 %d
}
