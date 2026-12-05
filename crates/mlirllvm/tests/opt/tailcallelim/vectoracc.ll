; Accumulator recursion: the accumulator's start a vector's identity (zeroinitializer); a
; function of no arguments, the accumulator a phi of the header's real predecessors.

define <4 x i32> @vec(<4 x i32> %x, i32 %n) {
entry:
  %c = icmp eq i32 %n, 0
  br i1 %c, label %done, label %rec

rec:
  %m = sub i32 %n, 1
  %r = call <4 x i32> @vec(<4 x i32> %x, i32 %m)
  %a = add <4 x i32> %r, %x
  ret <4 x i32> %a

done:
  ret <4 x i32> %x
}

declare i32 @helper()

define i32 @no_args() {
entry:
  %base = call i32 @helper()
  switch i32 %base, label %rec [
  i32 1, label %done
  i32 5, label %done
  ]

rec:
  %r = call i32 @no_args()
  %a = add nsw i32 %r, 1
  br label %done

done:
  %v = phi i32 [ %a, %rec ], [ %base, %entry ], [ %base, %entry ]
  ret i32 %v
}
