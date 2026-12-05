
define void @f(<2 x i64> %v) {
  %1 = bitcast <2 x i64> %v to <4 x i32>
  %a.sroa.0.0.vec.extract = extractelement <4 x i32> %1, i64 0
  %a.sroa.0.12.vec.extract = extractelement <4 x i32> %1, i64 3
  call void @use(i32 %a.sroa.0.0.vec.extract, i32 %a.sroa.0.12.vec.extract)
  ret void
}

define void @g(<2 x i64> %v) {
  %1 = bitcast <2 x i64> %v to <4 x i32>
  %a.sroa.0.0.vec.extract = extractelement <4 x i32> %1, i64 0
  %a.sroa.0.12.vec.extract = extractelement <4 x i32> %1, i64 3
  call void @use(i32 %a.sroa.0.0.vec.extract, i32 %a.sroa.0.12.vec.extract)
  ret void
}

define void @h(<2 x i64> %v) {
  %1 = bitcast <2 x i64> %v to <4 x i32>
  %.sroa.0.0.vec.extract = extractelement <4 x i32> %1, i64 0
  %.sroa.0.12.vec.extract = extractelement <4 x i32> %1, i64 3
  %.sroa.0.0.vec.extract3 = extractelement <4 x i32> %1, i64 0
  %.sroa.0.12.vec.extract5 = extractelement <4 x i32> %1, i64 3
  call void @use4(i32 %.sroa.0.0.vec.extract, i32 %.sroa.0.12.vec.extract, i32 %.sroa.0.0.vec.extract3, i32 %.sroa.0.12.vec.extract5)
  ret void
}

declare void @use(i32, i32)

declare void @use4(i32, i32, i32, i32)
