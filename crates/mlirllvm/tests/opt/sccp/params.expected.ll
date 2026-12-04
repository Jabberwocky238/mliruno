
declare void @use(i32)

define i32 @ranged(i32 range(i32 0, 3) %a, i32 %b) {
  %1 = icmp eq i32 %a, 0
  br i1 %1, label %done, label %more

more:                                             ; preds = %0
  %2 = add nsw i32 %a, -1
  %3 = icmp eq i32 %2, 0
  br i1 %3, label %done, label %last

last:                                             ; preds = %more
  call void @use(i32 1)
  br label %done

done:                                             ; preds = %last, %more, %0
  %r = phi i32 [ %b, %0 ], [ 1, %more ], [ 1, %last ]
  ret i32 %r
}

define range(i8 -4, 4) i8 @negative(i8 range(i8 -4, 4) %x) {
  %1 = select i1 true, i8 %x, i8 9
  ret i8 %1
}

define i1 @wide(i64 range(i64 10, 20) %x) {
  ret i1 true
}
