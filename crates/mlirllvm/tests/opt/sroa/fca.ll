%struct.pair = type { double, double }
%struct.mix = type { i32, [2 x i16] }

define %struct.pair @add([2 x double] %0, [2 x double] %1) {
entry:
  %r = alloca %struct.pair, align 8
  %a = alloca %struct.pair, align 8
  %b = alloca %struct.pair, align 8
  store [2 x double] %0, ptr %a, align 8
  store [2 x double] %1, ptr %b, align 8
  %x = load double, ptr %a, align 8
  %y = load double, ptr %b, align 8
  %s = fadd double %x, %y
  store double %s, ptr %r, align 8
  %r1 = getelementptr inbounds nuw %struct.pair, ptr %r, i32 0, i32 1
  %a1 = getelementptr inbounds nuw %struct.pair, ptr %a, i32 0, i32 1
  %x1 = load double, ptr %a1, align 8
  %b1 = getelementptr inbounds nuw %struct.pair, ptr %b, i32 0, i32 1
  %y1 = load double, ptr %b1, align 8
  %s1 = fadd double %x1, %y1
  store double %s1, ptr %r1, align 8
  %v = load %struct.pair, ptr %r, align 8
  ret %struct.pair %v
}

define i32 @mix(i32 %n) {
entry:
  %m = alloca %struct.mix, align 4
  store %struct.mix { i32 7, [2 x i16] [i16 1, i16 2] }, ptr %m, align 4
  store i32 %n, ptr %m, align 4
  %v = load %struct.mix, ptr %m, align 4
  %e = extractvalue %struct.mix %v, 1, 1
  %z = zext i16 %e to i32
  %f = extractvalue %struct.mix %v, 0
  %r = add i32 %z, %f
  ret i32 %r
}

declare void @use(ptr)

define void @escaped(%struct.pair %p) {
entry:
  %a = alloca %struct.pair, align 8
  store %struct.pair %p, ptr %a, align 8
  call void @use(ptr %a)
  ret void
}
