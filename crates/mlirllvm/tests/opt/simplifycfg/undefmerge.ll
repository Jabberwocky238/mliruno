; A block of a jump only folded into its successor: a phi's undef from a predecessor that also
; brings a value takes that value (LLVM's redirectValuesFromPredecessorsToPhi), so that a block
; gives one value.

define i8 @f(i32 %u, ptr %A) {
V:
  switch i32 %u, label %W [
  i32 0, label %W
  i32 1, label %Y
  i32 2, label %X
  i32 4, label %Y
  ]

W:
  store i32 1, ptr %A, align 4
  br label %Y

X:
  br label %Y

Y:
  %v = phi i8 [ undef, %V ], [ 1, %X ], [ 2, %W ], [ undef, %V ]
  ret i8 %v
}
