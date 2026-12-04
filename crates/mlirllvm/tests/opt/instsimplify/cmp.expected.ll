
define i1 @cmps(i32 %x, i1 %b) {
entry:
  ret i1 %b
}

define i32 @selects(i1 %c, i32 %x, i32 %y) {
entry:
  %s = add i32 %x, %y
  %t = add i32 %s, %x
  %u = add i32 %t, %y
  ret i32 %u
}

define i1 @select_bool(i1 %c) {
entry:
  ret i1 %c
}

define i32 @casts(i32 %x, i8 %y) {
entry:
  %w = zext i8 %y to i32
  %r = add i32 %x, %w
  ret i32 %r
}

define ptr @geps(ptr %p) {
entry:
  ret ptr %p
}

define i32 @extract(i32 %x, i32 %y) {
entry:
  %e = add i32 %x, %y
  ret i32 %e
}

define i32 @freeze(i32 noundef %x) {
entry:
  %r = add i32 %x, 7
  ret i32 %r
}
