
%struct.pair = type { double, double }
%struct.mix = type { i32, [2 x i16] }

define %struct.pair @add([2 x double] %0, [2 x double] %1) {
entry:
  %.fca.0.extract1 = extractvalue [2 x double] %0, 0
  %.fca.1.extract2 = extractvalue [2 x double] %0, 1
  %.fca.0.extract = extractvalue [2 x double] %1, 0
  %.fca.1.extract = extractvalue [2 x double] %1, 1
  %s = fadd double %.fca.0.extract1, %.fca.0.extract
  %s1 = fadd double %.fca.1.extract2, %.fca.1.extract
  %v.fca.0.insert = insertvalue %struct.pair poison, double %s, 0
  %v.fca.1.insert = insertvalue %struct.pair %v.fca.0.insert, double %s1, 1
  ret %struct.pair %v.fca.1.insert
}

define i32 @mix(i32 %n) {
entry:
  %v.fca.0.insert = insertvalue %struct.mix poison, i32 %n, 0
  %v.fca.1.0.insert = insertvalue %struct.mix %v.fca.0.insert, i16 1, 1, 0
  %v.fca.1.1.insert = insertvalue %struct.mix %v.fca.1.0.insert, i16 2, 1, 1
  %e = extractvalue %struct.mix %v.fca.1.1.insert, 1, 1
  %z = zext i16 %e to i32
  %f = extractvalue %struct.mix %v.fca.1.1.insert, 0
  %r = add i32 %z, %f
  ret i32 %r
}

declare void @use(ptr)

define void @escaped(%struct.pair %p) {
entry:
  %a = alloca %struct.pair, align 8
  %p.fca.0.extract = extractvalue %struct.pair %p, 0
  %p.fca.0.gep = getelementptr inbounds %struct.pair, ptr %a, i32 0, i32 0
  store double %p.fca.0.extract, ptr %p.fca.0.gep, align 8
  %p.fca.1.extract = extractvalue %struct.pair %p, 1
  %p.fca.1.gep = getelementptr inbounds %struct.pair, ptr %a, i32 0, i32 1
  store double %p.fca.1.extract, ptr %p.fca.1.gep, align 8
  call void @use(ptr %a)
  ret void
}
