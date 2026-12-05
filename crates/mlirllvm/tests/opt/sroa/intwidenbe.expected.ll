target datalayout = "E-m:m-p:32:32-i8:8:32-i16:16:32-i64:64-n32-S64"

declare void @use(i32, i32)

define void @halves(double %d) {
  %1 = bitcast double %d to i64
  %a.sroa.0.0.extract.shift = lshr i64 %1, 32
  %a.sroa.0.0.extract.trunc = trunc i64 %a.sroa.0.0.extract.shift to i32
  %2 = bitcast double %d to i64
  %a.sroa.0.4.extract.trunc = trunc i64 %2 to i32
  call void @use(i32 %a.sroa.0.0.extract.trunc, i32 %a.sroa.0.4.extract.trunc)
  ret void
}

define double @inside(double %d, i16 %h) {
  %1 = bitcast double %d to i64
  %a.2.insert.ext = zext i16 %h to i64
  %a.2.insert.shift = shl i64 %a.2.insert.ext, 32
  %a.2.insert.mask = and i64 %1, -281470681743361
  %a.2.insert.insert = or i64 %a.2.insert.mask, %a.2.insert.shift
  %2 = bitcast i64 %a.2.insert.insert to double
  ret double %2
}
