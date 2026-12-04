
@ga = global i32 0
@gb = global i32 0

define double @empty_arms(double %a, double %b, i32 %c) {
entry:
  %t = icmp ne i32 %c, 0
  %a.b = select i1 %t, double %a, double %b
  ret double %a.b
}

define i32 @same_code(i32 %a, i32 %b, i1 %c) {
entry:
  %p = add i32 %a, %b
  %q = icmp slt i32 %a, %b
  call void @g(i32 %a)
  %. = select i1 %c, i32 1, i32 2
  %t = add i32 %., %a
  ret i32 %t
}

define i32 @same_returns(i32 %a, i1 %c) {
entry:
  call void @g(i32 %a)
  ret i32 %a
}

define i32 @different(i32 %a, i1 %c) {
entry:
  br i1 %c, label %x, label %y

common.ret:                                       ; preds = %y, %x
  ret i32 %a

x:                                                ; preds = %entry
  call void @g(i32 %a)
  br label %common.ret

y:                                                ; preds = %entry
  call void @g(i32 1)
  br label %common.ret
}

define ptr @globals(i1 %c) {
entry:
  %ga.gb = select i1 %c, ptr @ga, ptr @gb
  %d = ptrtoint ptr %ga.gb to i64
  %e = ptrtoint ptr %ga.gb to i64
  %f = sub i64 %d, %e
  %p = inttoptr i64 %f to ptr
  ret ptr %p
}

declare void @g(i32)
