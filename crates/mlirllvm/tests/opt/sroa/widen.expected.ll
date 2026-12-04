
define i64 @mk(i32 %0) {
  %2 = shl nsw i32 %0, 1
  %.sroa.2.0.insert.ext = zext i32 %2 to i64
  %.sroa.2.0.insert.shift = shl i64 %.sroa.2.0.insert.ext, 32
  %.sroa.2.0.insert.mask = and i64 undef, 4294967295
  %.sroa.2.0.insert.insert = or i64 %.sroa.2.0.insert.mask, %.sroa.2.0.insert.shift
  %.sroa.0.0.insert.ext = zext i32 %0 to i64
  %.sroa.0.0.insert.mask = and i64 %.sroa.2.0.insert.insert, -4294967296
  %.sroa.0.0.insert.insert = or i64 %.sroa.0.0.insert.mask, %.sroa.0.0.insert.ext
  ret i64 %.sroa.0.0.insert.insert
}

define float @unpack(i64 %v) {
  %p.sroa.0.0.extract.trunc = trunc i64 %v to i32
  %1 = bitcast i32 %p.sroa.0.0.extract.trunc to float
  %p.sroa.2.0.extract.shift = lshr i64 %v, 32
  %p.sroa.2.0.extract.trunc = trunc i64 %p.sroa.2.0.extract.shift to i32
  %2 = bitcast i32 %p.sroa.2.0.extract.trunc to float
  %s = fadd float %1, %2
  ret float %s
}

define i32 @conv(float %x) {
  %1 = bitcast float %x to i32
  ret i32 %1
}
