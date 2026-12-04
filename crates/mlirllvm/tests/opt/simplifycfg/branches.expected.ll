
declare void @g(i32)

define i32 @const_true(i32 %x) {
entry:
  call void @g(i32 1)
  ret i32 1
}

define i32 @same_dest(i32 %x, i32 %y) {
entry:
  ret i32 %x
}

define i32 @switch_const(i32 %x) {
entry:
  call void @g(i32 2)
  ret i32 2
}

define void @switch_default(i32 %x) {
entry:
  switch i32 %x, label %d [
    i32 1, label %a
    i32 3, label %b
  ]

common.ret:                                       ; preds = %d, %b, %a
  ret void

a:                                                ; preds = %entry
  call void @g(i32 1)
  br label %common.ret

b:                                                ; preds = %entry
  call void @g(i32 3)
  br label %common.ret

d:                                                ; preds = %entry
  call void @g(i32 0)
  br label %common.ret
}

define i32 @loop(i32 %n) {
entry:
  br label %head

head:                                             ; preds = %body, %entry
  %i = phi i32 [ 0, %entry ], [ %i1, %body ]
  %i1 = add i32 %i, 1
  %c = icmp slt i32 %i1, %n
  br i1 %c, label %body, label %exit

body:                                             ; preds = %head
  call void @g(i32 %i)
  br label %head

exit:                                             ; preds = %head
  ret i32 %i1
}
