declare void @g(i32)

define void @sink(i32 %x, i1 %c) {
entry:
  %a = add i32 %x, 1
  %b = mul i32 %a, %x
  br i1 %c, label %then, label %end

then:
  call void @g(i32 %b)
  br label %end

end:
  ret void
}

define i32 @dead_branch(i32 %x) {
entry:
  br i1 true, label %a, label %b

a:
  br label %end

b:
  %y = add i32 %x, 1
  br label %end

end:
  %p = phi i32 [ %x, %a ], [ %y, %b ]
  ret i32 %p
}

define i32 @cond_known(i32 %x, i32 %y) {
entry:
  %cmp = icmp slt i32 %x, %y
  br i1 %cmp, label %then, label %end

then:
  %z = zext i1 %cmp to i32
  ret i32 %z

end:
  %w = zext i1 %cmp to i32
  ret i32 %w
}
