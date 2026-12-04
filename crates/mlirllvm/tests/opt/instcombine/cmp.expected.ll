
declare void @f()

define i32 @sle_const(i32 %x) {
entry:
  %cmp = icmp slt i32 %x, 11
  %r = zext i1 %cmp to i32
  ret i32 %r
}

define i32 @uge_const(i32 %x) {
entry:
  %cmp = icmp ugt i32 %x, 9
  %r = zext i1 %cmp to i32
  ret i32 %r
}

define i32 @const_lhs(i32 %x) {
entry:
  %cmp = icmp sgt i32 %x, 5
  %r = zext i1 %cmp to i32
  ret i32 %r
}

define void @ne_branch(i32 %x) {
entry:
  %tobool.not = icmp eq i32 %x, 0
  br i1 %tobool.not, label %end, label %then

then:                                             ; preds = %entry
  call void @f()
  br label %end

end:                                              ; preds = %then, %entry
  ret void
}

define void @zext_bool(i32 %x) {
entry:
  %tobool = icmp eq i32 %x, 0
  br i1 %tobool, label %then, label %end

then:                                             ; preds = %entry
  call void @f()
  br label %end

end:                                              ; preds = %then, %entry
  ret void
}

define i32 @not_cmp(i32 %x, i32 %y) {
entry:
  %cmp = icmp sge i32 %x, %y
  %r = zext i1 %cmp to i32
  ret i32 %r
}

define void @sge_branch(i32 %x, i32 %y) {
entry:
  %cmp.not = icmp slt i32 %x, %y
  br i1 %cmp.not, label %end, label %then

then:                                             ; preds = %entry
  call void @f()
  br label %end

end:                                              ; preds = %then, %entry
  ret void
}

define i32 @select_ne(i32 %x, i32 %a, i32 %b) {
entry:
  %cmp.not = icmp eq i32 %x, %a
  %s = select i1 %cmp.not, i32 %b, i32 %a
  ret i32 %s
}
