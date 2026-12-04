
@g = global [3 x [7 x double]] zeroinitializer

define void @nest(i32 %n) {
entry:
  br label %outer

outer.loopexit:                                   ; preds = %inner
  br label %outer

outer:                                            ; preds = %outer.loopexit, %entry
  %i = phi i32 [ 0, %entry ], [ %i1, %outer.loopexit ]
  %c = icmp slt i32 %i, %n
  br i1 %c, label %mid, label %done

mid:                                              ; preds = %outer
  %i1 = add nsw i32 %i, 1
  %si = sext i32 %i to i64
  %p = getelementptr inbounds [3 x [7 x double]], ptr @g, i64 0, i64 %si, i64 1
  br label %inner

inner:                                            ; preds = %body, %mid
  %j = phi i32 [ %i1, %mid ], [ %j1, %body ]
  %cj = icmp slt i32 %j, 3
  br i1 %cj, label %body, label %outer.loopexit

body:                                             ; preds = %inner
  %x = load double, ptr %p, align 8
  %sj = sext i32 %j to i64
  %q = getelementptr inbounds [3 x [7 x double]], ptr @g, i64 0, i64 %sj, i64 2
  store double %x, ptr %q, align 8
  %j1 = add nsw i32 %j, 1
  br label %inner

done:                                             ; preds = %outer
  ret void
}

define i32 @two_entries(i1 %a, i32 %x, i32 %y, i32 %n) {
entry:
  br i1 %a, label %left, label %right

left:                                             ; preds = %entry
  br label %head.preheader

right:                                            ; preds = %entry
  br label %head.preheader

head.preheader:                                   ; preds = %left, %right
  %i.ph = phi i32 [ %y, %right ], [ %x, %left ]
  %m = mul i32 %x, %y
  br label %head

head:                                             ; preds = %head.preheader, %head
  %i = phi i32 [ %i1, %head ], [ %i.ph, %head.preheader ]
  %k = phi i32 [ %i, %head ], [ 5, %head.preheader ]
  %i1 = add i32 %i, %m
  %c = icmp slt i32 %i1, %n
  br i1 %c, label %head, label %out

out:                                              ; preds = %head
  %k.lcssa = phi i32 [ %k, %head ]
  %i1.lcssa = phi i32 [ %i1, %head ]
  %r = add i32 %i1.lcssa, %k.lcssa
  ret i32 %r
}

define i32 @shared_exit(i1 %a, i32 %n) {
entry:
  br i1 %a, label %head.preheader, label %out

head.preheader:                                   ; preds = %entry
  br label %head

head:                                             ; preds = %head.preheader, %head
  %i = phi i32 [ %i1, %head ], [ 0, %head.preheader ]
  %i1 = add i32 %i, 1
  %c = icmp slt i32 %i1, %n
  br i1 %c, label %head, label %out.loopexit

out.loopexit:                                     ; preds = %head
  %i1.lcssa = phi i32 [ %i1, %head ]
  br label %out

out:                                              ; preds = %out.loopexit, %entry
  %r = phi i32 [ -1, %entry ], [ %i1.lcssa, %out.loopexit ]
  ret i32 %r
}
