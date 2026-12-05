; compares of subtractions that cannot wrap the compare's way: of the sub's operands
define i1 @negs(i32 %a, i32 %b) {
  %c = sub i32 0, %a
  %d = sub i32 0, %b
  %e = icmp eq i32 %c, %d
  ret i1 %e
}
define i1 @sameb(i32 %a, i32 %b, i32 %x) {
  %c = sub nsw i32 %a, %x
  %d = sub nsw i32 %b, %x
  %e = icmp slt i32 %c, %d
  ret i1 %e
}
define i1 @nowrap(i32 %a, i32 %b, i32 %x) {
  %c = sub i32 %a, %x
  %d = sub i32 %b, %x
  %e = icmp slt i32 %c, %d
  ret i1 %e
}
define i1 @self(i32 %a, i32 %b) {
  %c = sub nuw i32 %a, %b
  %e = icmp ult i32 %c, %a
  ret i1 %e
}
