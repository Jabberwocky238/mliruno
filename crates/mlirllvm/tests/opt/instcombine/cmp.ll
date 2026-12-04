declare void @f()

define i32 @sle_const(i32 %x) {
entry:
  %cmp = icmp sle i32 %x, 10
  %r = zext i1 %cmp to i32
  ret i32 %r
}

define i32 @uge_const(i32 %x) {
entry:
  %cmp = icmp uge i32 %x, 10
  %r = zext i1 %cmp to i32
  ret i32 %r
}

define i32 @const_lhs(i32 %x) {
entry:
  %cmp = icmp slt i32 5, %x
  %r = zext i1 %cmp to i32
  ret i32 %r
}

define void @ne_branch(i32 %x) {
entry:
  %tobool = icmp ne i32 %x, 0
  br i1 %tobool, label %then, label %end

then:
  call void @f()
  br label %end

end:
  ret void
}

define void @zext_bool(i32 %x) {
entry:
  %tobool = icmp eq i32 %x, 0
  %conv = zext i1 %tobool to i32
  %tobool1 = icmp ne i32 %conv, 0
  br i1 %tobool1, label %then, label %end

then:
  call void @f()
  br label %end

end:
  ret void
}

define i32 @not_cmp(i32 %x, i32 %y) {
entry:
  %cmp = icmp slt i32 %x, %y
  %lnot = xor i1 %cmp, true
  %r = zext i1 %lnot to i32
  ret i32 %r
}

define void @sge_branch(i32 %x, i32 %y) {
entry:
  %cmp = icmp sge i32 %x, %y
  br i1 %cmp, label %then, label %end

then:
  call void @f()
  br label %end

end:
  ret void
}

define i32 @select_ne(i32 %x, i32 %a, i32 %b) {
entry:
  %cmp = icmp ne i32 %x, %a
  %s = select i1 %cmp, i32 %a, i32 %b
  ret i32 %s
}
