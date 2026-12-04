
define i32 @identities(i32 %x, i32 %y) {
entry:
  ret i32 %x
}

define i32 @self(i32 %x) {
entry:
  %i = add i32 %x, %x
  %j = add i32 %i, 1
  ret i32 %j
}

define i32 @absorb(i32 %x) {
entry:
  ret i32 -1
}

define i32 @reassoc(i32 %x, i32 %y) {
entry:
  %t = add i32 %x, -1
  %v = add i32 %t, %x
  %w = add i32 %v, %x
  ret i32 %w
}

define i32 @undefs(i32 %x) {
entry:
  ret i32 -1
}

define i32 @dead(i32 %x, ptr %p) {
entry:
  %v = load volatile i32, ptr %p, align 4
  ret i32 %x
}
