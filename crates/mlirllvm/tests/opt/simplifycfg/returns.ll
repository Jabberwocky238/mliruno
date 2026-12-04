declare void @g(i32)

define i32 @rets(i32 %x) {
entry:
  %c = icmp slt i32 %x, 0
  br i1 %c, label %neg, label %pos

neg:
  call void @g(i32 1)
  ret i32 -1

pos:
  %d = icmp eq i32 %x, 0
  br i1 %d, label %zero, label %more

zero:
  ret i32 0

more:
  call void @g(i32 %x)
  ret i32 %x
}

define void @void_rets(i1 %c) {
entry:
  br i1 %c, label %a, label %b

a:
  call void @g(i32 1)
  ret void

b:
  ret void
}
