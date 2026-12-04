define double @empty_arms(double %a, double %b, i32 %c) {
entry:
  %t = icmp ne i32 %c, 0
  br i1 %t, label %x, label %y

x:
  br label %j

y:
  br label %j

j:
  %r = phi double [ %a, %x ], [ %b, %y ]
  ret double %r
}

define i32 @same_code(i32 %a, i32 %b, i1 %c) {
entry:
  br i1 %c, label %x, label %y

x:
  %p = add nsw i32 %a, %b
  %q = icmp slt i32 %a, %b
  call void @g(i32 %a)
  br label %j

y:
  %p2 = add i32 %b, %a
  %q2 = icmp sgt i32 %b, %a
  call void @g(i32 %a)
  br label %j

j:
  %r = phi i32 [ 1, %x ], [ 2, %y ]
  %s = phi i32 [ %a, %x ], [ %a, %y ]
  %t = add i32 %r, %s
  ret i32 %t
}

define i32 @same_returns(i32 %a, i1 %c) {
entry:
  br i1 %c, label %x, label %y

x:
  call void @g(i32 %a)
  ret i32 %a

y:
  call void @g(i32 %a)
  ret i32 %a
}

define i32 @different(i32 %a, i1 %c) {
entry:
  br i1 %c, label %x, label %y

x:
  call void @g(i32 %a)
  ret i32 %a

y:
  call void @g(i32 1)
  ret i32 %a
}

define ptr @globals(i1 %c) {
entry:
  br i1 %c, label %x, label %y

x:
  br label %j

y:
  br label %j

j:
  %r = phi ptr [ @ga, %x ], [ @gb, %y ]
  %s = phi ptr [ @ga, %x ], [ @gb, %y ]
  %d = ptrtoint ptr %r to i64
  %e = ptrtoint ptr %s to i64
  %f = sub i64 %d, %e
  %p = inttoptr i64 %f to ptr
  ret ptr %p
}

@ga = global i32 0
@gb = global i32 0

declare void @g(i32)
