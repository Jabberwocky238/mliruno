; foldICmpEquality: A & P2 == P2 as A & P2 != 0; (X + P2) & P2 == 0 as X & P2 == P2 (the add of
; other uses); foldICmpAndShift: (X >> C3) & C2 == C1 as X & (C2 << C3) == C1 << C3 (the shift of
; other uses), and what loses bits a constant; the compare inverted for its branch, the
; operations moved to where they are used.

declare void @u(i32)

define i1 @pow2(i32 %y) {
  %a = and i32 %y, 4
  %c = icmp eq i32 %a, 4
  ret i1 %c
}

define i1 @offset(i32 %y) {
  %s = add i32 %y, 1
  call void @u(i32 %s)
  %a = and i32 %s, 1
  %c = icmp eq i32 %a, 0
  ret i1 %c
}

define i1 @shift(i32 %x) {
  %s = lshr i32 %x, 3
  call void @u(i32 %s)
  %a = and i32 %s, 6
  %c = icmp eq i32 %a, 2
  ret i1 %c
}

define i1 @shift_lost(i32 %x) {
  %s = shl i32 %x, 4
  call void @u(i32 %s)
  %a = and i32 %s, 255
  %c = icmp eq i32 %a, 3
  ret i1 %c
}

define i1 @shift_var(i32 %x, i32 %y) {
  %s = lshr i32 %x, %y
  %a = and i32 %s, 1
  %c = icmp eq i32 %a, 0
  ret i1 %c
}

define void @chain(i32 %x, i1 %c) {
  %20 = add nsw i32 %x, -4
  %21 = lshr exact i32 %20, 2
  %22 = add nuw nsw i32 %21, 1
  %23 = and i32 %22, 1
  br i1 %c, label %a, label %b
a:
  %26 = and i32 %22, 2147483646
  call void @u(i32 %26)
  br label %b
b:
  %56 = icmp eq i32 %23, 0
  br i1 %56, label %d, label %e
d:
  call void @u(i32 1)
  ret void
e:
  ret void
}
