declare void @g(i32)

define i32 @const_true(i32 %x) {
entry:
  br i1 true, label %a, label %b

a:
  call void @g(i32 1)
  br label %j

b:
  call void @g(i32 2)
  br label %j

j:
  %p = phi i32 [ 1, %a ], [ 2, %b ]
  ret i32 %p
}

define i32 @same_dest(i32 %x, i32 %y) {
entry:
  %c = icmp eq i32 %x, %y
  br i1 %c, label %j, label %j

j:
  ret i32 %x
}

define i32 @switch_const(i32 %x) {
entry:
  switch i32 2, label %d [
    i32 1, label %a
    i32 2, label %b
  ]

a:
  call void @g(i32 1)
  br label %j

b:
  call void @g(i32 2)
  br label %j

d:
  call void @g(i32 3)
  br label %j

j:
  %p = phi i32 [ 1, %a ], [ 2, %b ], [ 3, %d ]
  ret i32 %p
}

define void @switch_default(i32 %x) {
entry:
  switch i32 %x, label %d [
    i32 1, label %a
    i32 2, label %d
    i32 3, label %b
  ]

a:
  call void @g(i32 1)
  ret void

b:
  call void @g(i32 3)
  ret void

d:
  call void @g(i32 0)
  ret void
}

define i32 @loop(i32 %n) {
entry:
  br label %head

head:
  %i = phi i32 [ 0, %entry ], [ %i1, %latch ]
  %i1 = add i32 %i, 1
  %c = icmp slt i32 %i1, %n
  br i1 %c, label %body, label %exit

body:
  call void @g(i32 %i)
  br label %latch

latch:
  br label %head

exit:
  ret i32 %i1
}
