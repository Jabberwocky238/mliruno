; two shifts of constants the same way: an inner shl of one use made the sum in place, else a new
; shift of the sum with the flags both had; ashrs past the width an ashr by the width less one
define i32 @ashr2(i32 %x) {
  %y = ashr i32 %x, 17
  %z = ashr i32 %y, 17
  ret i32 %z
}
define i32 @ashr3(i32 %x) {
  %y = ashr i32 %x, 3
  %z = ashr i32 %y, 4
  ret i32 %z
}
define i32 @lshr2(i32 %x) {
  %y = lshr i32 %x, 3
  %z = lshr i32 %y, 4
  ret i32 %z
}
define i32 @lshrbig(i32 %x) {
  %y = lshr i32 %x, 17
  %z = lshr i32 %y, 17
  ret i32 %z
}
define i32 @shl2(i32 %x) {
  %y = shl i32 %x, 3
  %z = shl i32 %y, 4
  ret i32 %z
}
define i32 @ashruse(i32 %x) {
  %y = ashr i32 %x, 3
  call void @use(i32 %y)
  %z = ashr i32 %y, 4
  ret i32 %z
}
declare void @use(i32)
define i32 @lshruse(i32 %x) {
  %y = lshr i32 %x, 3
  call void @use(i32 %y)
  %z = lshr i32 %y, 4
  ret i32 %z
}
define i32 @shluse(i32 %x) {
  %y = shl i32 %x, 3
  call void @use(i32 %y)
  %z = shl i32 %y, 4
  ret i32 %z
}
define i32 @shlnsw(i32 %x) {
  %y = shl nsw i32 %x, 3
  %z = shl nuw i32 %y, 4
  ret i32 %z
}
define i32 @lshrexact(i32 %x) {
  %y = lshr exact i32 %x, 3
  %z = lshr exact i32 %y, 4
  ret i32 %z
}
