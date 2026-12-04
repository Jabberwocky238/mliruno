
declare void @g(i32)

define void @sink(i32 %x, i1 %c) {
entry:
  br i1 %c, label %then, label %end

then:                                             ; preds = %entry
  %a = add i32 %x, 1
  %b = mul i32 %a, %x
  call void @g(i32 %b)
  br label %end

end:                                              ; preds = %then, %entry
  ret void
}

define i32 @dead_branch(i32 %x) {
entry:
  br i1 true, label %a, label %b

a:                                                ; preds = %entry
  br label %end

b:                                                ; preds = %entry
  br label %end

end:                                              ; preds = %b, %a
  ret i32 %x
}

define i32 @cond_known(i32 %x, i32 %y) {
entry:
  %cmp = icmp slt i32 %x, %y
  br i1 %cmp, label %then, label %end

then:                                             ; preds = %entry
  ret i32 1

end:                                              ; preds = %entry
  ret i32 0
}
