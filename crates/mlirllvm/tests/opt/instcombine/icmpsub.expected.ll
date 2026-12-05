
define i1 @negs(i32 %a, i32 %b) {
  %e = icmp eq i32 %b, %a
  ret i1 %e
}

define i1 @sameb(i32 %a, i32 %b, i32 %x) {
  %e = icmp slt i32 %a, %b
  ret i1 %e
}

define i1 @nowrap(i32 %a, i32 %b, i32 %x) {
  %c = sub i32 %a, %x
  %d = sub i32 %b, %x
  %e = icmp slt i32 %c, %d
  ret i1 %e
}

define i1 @self(i32 %a, i32 %b) {
  %e = icmp ne i32 %b, 0
  ret i1 %e
}
