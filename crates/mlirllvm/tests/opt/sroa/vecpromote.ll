; SROA: vector promotion through a synthesized <4 x i32>, and allocas a stored pointer is of looked at again after promotion

%struct.s = type { <2 x i64> }

define void @f(<2 x i64> %v) {
  %a = alloca [4 x i32], align 16
  %p = getelementptr inbounds [4 x i32], ptr %a, i64 0, i64 0
  %q = bitcast ptr %p to ptr
  %r = getelementptr inbounds %struct.s, ptr %q, i32 0, i32 0
  store <2 x i64> %v, ptr %r, align 1
  %x = load i32, ptr %a, align 16
  %g = getelementptr inbounds [4 x i32], ptr %a, i64 0, i64 3
  %y = load i32, ptr %g, align 4
  call void @use(i32 %x, i32 %y)
  ret void
}

define void @g(<2 x i64> %v) {
  %a = alloca [4 x i32], align 16
  store <2 x i64> %v, ptr %a, align 16
  %x = load i32, ptr %a, align 16
  %g = getelementptr inbounds [4 x i32], ptr %a, i64 0, i64 3
  %y = load i32, ptr %g, align 4
  call void @use(i32 %x, i32 %y)
  ret void
}

define void @h(<2 x i64> %v) {
  %p = alloca ptr, align 8
  %1 = alloca [4 x i32], align 16
  store ptr %1, ptr %p, align 8
  %q = load ptr, ptr %p, align 8
  store <2 x i64> %v, ptr %q, align 1
  %x = load i32, ptr %1, align 16
  %g = getelementptr inbounds [4 x i32], ptr %1, i64 0, i64 3
  %y = load i32, ptr %g, align 4
  %x2 = load i32, ptr %1, align 16
  %y2 = load i32, ptr %g, align 4
  call void @use4(i32 %x, i32 %y, i32 %x2, i32 %y2)
  ret void
}

declare void @use(i32, i32)
declare void @use4(i32, i32, i32, i32)
