target datalayout = "E-m:m-p:32:32-i8:8:32-i16:16:32-i64:64-n32-S64"

define i32 @mixed(i32 %0, i32 %1, i32 %2, i32 %3) {
  %.sroa.0.0.extract.shift = lshr i32 %0, 24
  %.sroa.0.0.extract.trunc = trunc i32 %.sroa.0.0.extract.shift to i8
  %.sroa.2.0.extract.trunc = trunc i32 %0 to i24
  %5 = bitcast i32 %2 to float
  %.sroa.6.12.extract.shift = lshr i32 %3, 16
  %.sroa.6.12.extract.trunc = trunc i32 %.sroa.6.12.extract.shift to i16
  %.sroa.8.12.extract.trunc = trunc i32 %3 to i16
  %6 = sext i8 %.sroa.0.0.extract.trunc to i32
  %7 = add nsw i32 %6, %1
  %8 = fptosi float %5 to i32
  %9 = add nsw i32 %7, %8
  %10 = sext i16 %.sroa.6.12.extract.trunc to i32
  %11 = add nsw i32 %9, %10
  ret i32 %11
}

define i8 @tail(i32 %0, i32 %1) {
  %.sroa.0.0.extract.shift = lshr i32 %0, 24
  %.sroa.0.0.extract.trunc = trunc i32 %.sroa.0.0.extract.shift to i8
  %.sroa.2.0.extract.trunc = trunc i32 %0 to i24
  ret i8 %.sroa.0.0.extract.trunc
}

define i32 @load(i8 %a, i8 %b, i16 %c) {
  %p.sroa.3.0.insert.ext = zext i16 %c to i32
  %p.sroa.3.0.insert.mask = and i32 undef, -65536
  %p.sroa.3.0.insert.insert = or i32 %p.sroa.3.0.insert.mask, %p.sroa.3.0.insert.ext
  %p.sroa.2.0.insert.ext = zext i8 %b to i32
  %p.sroa.2.0.insert.shift = shl i32 %p.sroa.2.0.insert.ext, 16
  %p.sroa.2.0.insert.mask = and i32 %p.sroa.3.0.insert.insert, -16711681
  %p.sroa.2.0.insert.insert = or i32 %p.sroa.2.0.insert.mask, %p.sroa.2.0.insert.shift
  %p.sroa.0.0.insert.ext = zext i8 %a to i32
  %p.sroa.0.0.insert.shift = shl i32 %p.sroa.0.0.insert.ext, 24
  %p.sroa.0.0.insert.mask = and i32 %p.sroa.2.0.insert.insert, 16777215
  %p.sroa.0.0.insert.insert = or i32 %p.sroa.0.0.insert.mask, %p.sroa.0.0.insert.shift
  ret i32 %p.sroa.0.0.insert.insert
}
