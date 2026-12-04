
define i32 @select_unchanged(i1 %c, i32 %x) {
  %a = and i32 %x, 1
  %s = select i1 %c, i32 0, i32 %a
  ret i32 %s
}

define i32 @select_same(i1 %c, i32 %x) {
  ret i32 0
}

define i32 @select_one_side(i1 %c, i32 %x, i32 %z) {
  %a = or i32 %x, %z
  ret i32 %a
}

define i32 @phi_common(i1 %c, i32 %x) {
entry:
  br i1 %c, label %a, label %b

a:                                                ; preds = %entry
  br label %j

b:                                                ; preds = %entry
  br label %j

j:                                                ; preds = %b, %a
  ret i32 0
}

define i32 @phi_shift(i1 %c) {
entry:
  br i1 %c, label %a, label %b

a:                                                ; preds = %entry
  br label %j

b:                                                ; preds = %entry
  br label %j

j:                                                ; preds = %b, %a
  ret i32 poison
}
