@g = global [3 x [7 x double]] zeroinitializer

define void @nest(i32 %n) {
entry:
  br label %outer

outer:
  %i = phi i32 [ 0, %entry ], [ %i1, %inner ]
  %c = icmp slt i32 %i, %n
  br i1 %c, label %mid, label %done

mid:
  %i1 = add nsw i32 %i, 1
  br label %inner

inner:
  %j = phi i32 [ %i1, %mid ], [ %j1, %body ]
  %cj = icmp slt i32 %j, 3
  br i1 %cj, label %body, label %outer

body:
  %si = sext i32 %i to i64
  %p = getelementptr inbounds [3 x [7 x double]], ptr @g, i64 0, i64 %si, i64 1
  %x = load double, ptr %p, align 8
  %sj = sext i32 %j to i64
  %q = getelementptr inbounds [3 x [7 x double]], ptr @g, i64 0, i64 %sj, i64 2
  store double %x, ptr %q, align 8
  %j1 = add nsw i32 %j, 1
  br label %inner

done:
  ret void
}

define i32 @two_entries(i1 %a, i32 %x, i32 %y, i32 %n) {
entry:
  br i1 %a, label %left, label %right

left:
  br label %head

right:
  br label %head

head:
  %i = phi i32 [ %x, %left ], [ %y, %right ], [ %i1, %head ]
  %k = phi i32 [ 5, %left ], [ 5, %right ], [ %i, %head ]
  %m = mul i32 %x, %y
  %i1 = add i32 %i, %m
  %c = icmp slt i32 %i1, %n
  br i1 %c, label %head, label %out

out:
  %r = add i32 %i1, %k
  ret i32 %r
}

define i32 @shared_exit(i1 %a, i32 %n) {
entry:
  br i1 %a, label %head, label %out

head:
  %i = phi i32 [ 0, %entry ], [ %i1, %head ]
  %i1 = add i32 %i, 1
  %c = icmp slt i32 %i1, %n
  br i1 %c, label %head, label %out

out:
  %r = phi i32 [ -1, %entry ], [ %i1, %head ]
  ret i32 %r
}
