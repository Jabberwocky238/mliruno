
define i32 @both(i1 %c) {
  %r = select i1 %c, i32 7, i32 4095
  ret i32 %r
}

define i32 @one(i1 %c, i32 %x) {
  %1 = mul i32 %x, 3
  %r = select i1 %c, i32 %1, i32 21
  ret i32 %r
}

define i32 @uses(i1 %c) {
  %v = select i1 %c, i32 8, i32 4096
  call void @use(i32 %v)
  %r = add nsw i32 %v, -1
  ret i32 %r
}

declare void @use(i32)
