declare void @use(i32)

define i32 @ranged(i32 range(i32 0, 3) %a, i32 %b) {
  %1 = icmp eq i32 %a, 0
  br i1 %1, label %done, label %more

more:
  %2 = add nsw i32 %a, -1
  %3 = icmp eq i32 %2, 0
  br i1 %3, label %done, label %last

last:
  call void @use(i32 %2)
  %4 = icmp ult i32 %a, 3
  %5 = zext i1 %4 to i32
  br label %done

done:
  %r = phi i32 [ %b, %0 ], [ 1, %more ], [ %5, %last ]
  ret i32 %r
}

define i8 @negative(i8 range(i8 -4, 4) %x) {
  %1 = icmp slt i8 %x, 4
  %2 = select i1 %1, i8 %x, i8 9
  ret i8 %2
}

define i1 @wide(i64 range(i64 10, 20) %x) {
  %1 = icmp ugt i64 %x, 9
  ret i1 %1
}
