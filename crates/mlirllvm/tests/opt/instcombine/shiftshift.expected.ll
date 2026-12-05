
define i32 @ashr2(i32 %x) {
  %z = ashr i32 %x, 31
  ret i32 %z
}

define i32 @ashr3(i32 %x) {
  %z = ashr i32 %x, 7
  ret i32 %z
}

define i32 @lshr2(i32 %x) {
  %z = lshr i32 %x, 7
  ret i32 %z
}

define i32 @lshrbig(i32 %x) {
  ret i32 0
}

define i32 @shl2(i32 %x) {
  %y = shl i32 %x, 7
  ret i32 %y
}

define i32 @ashruse(i32 %x) {
  %y = ashr i32 %x, 3
  call void @use(i32 %y)
  %z = ashr i32 %x, 7
  ret i32 %z
}

declare void @use(i32)

define i32 @lshruse(i32 %x) {
  %y = lshr i32 %x, 3
  call void @use(i32 %y)
  %z = lshr i32 %x, 7
  ret i32 %z
}

define i32 @shluse(i32 %x) {
  %y = shl i32 %x, 3
  call void @use(i32 %y)
  %z = shl i32 %x, 7
  ret i32 %z
}

define i32 @shlnsw(i32 %x) {
  %y = shl i32 %x, 7
  ret i32 %y
}

define i32 @lshrexact(i32 %x) {
  %z = lshr exact i32 %x, 7
  ret i32 %z
}
