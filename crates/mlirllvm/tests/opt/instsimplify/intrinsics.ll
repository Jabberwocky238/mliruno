define void @f(ptr %p) {
  %1 = call i32 @llvm.ctlz.i32(i32 0, i1 false)
  store volatile i32 %1, ptr %p, align 4
  %2 = call i32 @llvm.ctlz.i32(i32 0, i1 true)
  store volatile i32 %2, ptr %p, align 4
  %3 = call i32 @llvm.cttz.i32(i32 0, i1 false)
  store volatile i32 %3, ptr %p, align 4
  %4 = call i64 @llvm.cttz.i64(i64 96, i1 true)
  store volatile i64 %4, ptr %p, align 4
  %5 = call i128 @llvm.ctlz.i128(i128 1, i1 false)
  store volatile i128 %5, ptr %p, align 4
  %6 = call i8 @llvm.ctpop.i8(i8 -1)
  store volatile i8 %6, ptr %p, align 1
  %7 = call i16 @llvm.bswap.i16(i16 4660)
  store volatile i16 %7, ptr %p, align 2
  %8 = call i64 @llvm.bswap.i64(i64 81985529216486895)
  store volatile i64 %8, ptr %p, align 4
  %9 = call i32 @llvm.abs.i32(i32 -2147483648, i1 false)
  store volatile i32 %9, ptr %p, align 4
  %10 = call i32 @llvm.abs.i32(i32 -2147483648, i1 true)
  store volatile i32 %10, ptr %p, align 4
  %11 = call i8 @llvm.abs.i8(i8 -5, i1 true)
  store volatile i8 %11, ptr %p, align 1
  %12 = call i8 @llvm.smin.i8(i8 -3, i8 4)
  store volatile i8 %12, ptr %p, align 1
  %13 = call i8 @llvm.umin.i8(i8 -3, i8 4)
  store volatile i8 %13, ptr %p, align 1
  %14 = call i8 @llvm.smax.i8(i8 -3, i8 4)
  store volatile i8 %14, ptr %p, align 1
  %15 = call i8 @llvm.umax.i8(i8 -3, i8 4)
  store volatile i8 %15, ptr %p, align 1
  %16 = call i8 @llvm.fshl.i8(i8 -127, i8 3, i8 3)
  store volatile i8 %16, ptr %p, align 1
  %17 = call i8 @llvm.fshr.i8(i8 -127, i8 3, i8 3)
  store volatile i8 %17, ptr %p, align 1
  %18 = call i8 @llvm.fshl.i8(i8 5, i8 3, i8 8)
  store volatile i8 %18, ptr %p, align 1
  %19 = call i8 @llvm.fshr.i8(i8 5, i8 3, i8 16)
  store volatile i8 %19, ptr %p, align 1
  %20 = call i32 @llvm.fshl.i32(i32 1, i32 -2147483648, i32 33)
  store volatile i32 %20, ptr %p, align 4
  %21 = call i8 @llvm.sadd.sat.i8(i8 100, i8 100)
  store volatile i8 %21, ptr %p, align 1
  %22 = call i8 @llvm.sadd.sat.i8(i8 -100, i8 -100)
  store volatile i8 %22, ptr %p, align 1
  %23 = call i8 @llvm.ssub.sat.i8(i8 -100, i8 100)
  store volatile i8 %23, ptr %p, align 1
  %24 = call i8 @llvm.uadd.sat.i8(i8 200, i8 100)
  store volatile i8 %24, ptr %p, align 1
  %25 = call i8 @llvm.usub.sat.i8(i8 3, i8 5)
  store volatile i8 %25, ptr %p, align 1
  %26 = call i128 @llvm.sadd.sat.i128(i128 170141183460469231731687303715884105727, i128 1)
  store volatile i128 %26, ptr %p, align 4
  %27 = call { i32, i1 } @llvm.sadd.with.overflow.i32(i32 2147483647, i32 1)
  store volatile { i32, i1 } %27, ptr %p, align 4
  %28 = call { i32, i1 } @llvm.ssub.with.overflow.i32(i32 -2147483648, i32 1)
  store volatile { i32, i1 } %28, ptr %p, align 4
  %29 = call { i32, i1 } @llvm.usub.with.overflow.i32(i32 0, i32 1)
  store volatile { i32, i1 } %29, ptr %p, align 4
  %30 = call { i32, i1 } @llvm.uadd.with.overflow.i32(i32 -1, i32 1)
  store volatile { i32, i1 } %30, ptr %p, align 4
  %31 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 4611686018427387903, i64 3)
  store volatile { i64, i1 } %31, ptr %p, align 4
  %32 = call { i64, i1 } @llvm.umul.with.overflow.i64(i64 4294967296, i64 4294967295)
  store volatile { i64, i1 } %32, ptr %p, align 4
  %33 = call { i8, i1 } @llvm.smul.with.overflow.i8(i8 -128, i8 -1)
  store volatile { i8, i1 } %33, ptr %p, align 1
  %34 = call { i8, i1 } @llvm.sadd.with.overflow.i8(i8 1, i8 2)
  store volatile { i8, i1 } %34, ptr %p, align 1
  %35 = call double @llvm.minnum.f64(double 1.500000e+00, double +qnan)
  store volatile double %35, ptr %p, align 8
  %36 = call double @llvm.minnum.f64(double 0.000000e+00, double -0.000000e+00)
  store volatile double %36, ptr %p, align 8
  %37 = call double @llvm.maxnum.f64(double -0.000000e+00, double 0.000000e+00)
  store volatile double %37, ptr %p, align 8
  %38 = call double @llvm.minimum.f64(double -0.000000e+00, double 0.000000e+00)
  store volatile double %38, ptr %p, align 8
  %39 = call double @llvm.maximum.f64(double 2.000000e+00, double -inf)
  store volatile double %39, ptr %p, align 8
  %40 = call double @llvm.floor.f64(double -5.000000e-01)
  store volatile double %40, ptr %p, align 8
  %41 = call double @llvm.ceil.f64(double -5.000000e-01)
  store volatile double %41, ptr %p, align 8
  %42 = call double @llvm.round.f64(double 2.500000e+00)
  store volatile double %42, ptr %p, align 8
  %43 = call double @llvm.round.f64(double -2.500000e+00)
  store volatile double %43, ptr %p, align 8
  %44 = call double @llvm.roundeven.f64(double 2.500000e+00)
  store volatile double %44, ptr %p, align 8
  %45 = call double @llvm.rint.f64(double -1.500000e+00)
  store volatile double %45, ptr %p, align 8
  %46 = call double @llvm.nearbyint.f64(double 3.500000e+00)
  store volatile double %46, ptr %p, align 8
  %47 = call double @llvm.trunc.f64(double -2.700000e+00)
  store volatile double %47, ptr %p, align 8
  %48 = call float @llvm.floor.f32(float 1.000000e+20)
  store volatile float %48, ptr %p, align 4
  %49 = call double @llvm.floor.f64(double +inf)
  store volatile double %49, ptr %p, align 8
  %50 = call double @llvm.fabs.f64(double -nan(0x5))
  store volatile double %50, ptr %p, align 8
  %51 = call float @llvm.copysign.f32(float 3.000000e+00, float -0.000000e+00)
  store volatile float %51, ptr %p, align 4
  %52 = call double @llvm.fma.f64(double 1.000000e-01, double 1.000000e+01, double -1.000000e+00)
  store volatile double %52, ptr %p, align 8
  %53 = call float @llvm.fmuladd.f32(float 1.000000e-01, float 1.000000e+01, float -1.000000e+00)
  store volatile float %53, ptr %p, align 4
  ret void
}

declare i32 @llvm.ctlz.i32(i32, i1 immarg)
declare i32 @llvm.cttz.i32(i32, i1 immarg)
declare i64 @llvm.cttz.i64(i64, i1 immarg)
declare i128 @llvm.ctlz.i128(i128, i1 immarg)
declare i8 @llvm.ctpop.i8(i8)
declare i16 @llvm.bswap.i16(i16)
declare i64 @llvm.bswap.i64(i64)
declare i32 @llvm.abs.i32(i32, i1 immarg)
declare i8 @llvm.abs.i8(i8, i1 immarg)
declare i8 @llvm.smin.i8(i8, i8)
declare i8 @llvm.umin.i8(i8, i8)
declare i8 @llvm.smax.i8(i8, i8)
declare i8 @llvm.umax.i8(i8, i8)
declare i8 @llvm.fshl.i8(i8, i8, i8)
declare i8 @llvm.fshr.i8(i8, i8, i8)
declare i32 @llvm.fshl.i32(i32, i32, i32)
declare i8 @llvm.sadd.sat.i8(i8, i8)
declare i8 @llvm.ssub.sat.i8(i8, i8)
declare i8 @llvm.uadd.sat.i8(i8, i8)
declare i8 @llvm.usub.sat.i8(i8, i8)
declare i128 @llvm.sadd.sat.i128(i128, i128)
declare { i32, i1 } @llvm.sadd.with.overflow.i32(i32, i32)
declare { i32, i1 } @llvm.ssub.with.overflow.i32(i32, i32)
declare { i32, i1 } @llvm.usub.with.overflow.i32(i32, i32)
declare { i32, i1 } @llvm.uadd.with.overflow.i32(i32, i32)
declare { i64, i1 } @llvm.smul.with.overflow.i64(i64, i64)
declare { i64, i1 } @llvm.umul.with.overflow.i64(i64, i64)
declare { i8, i1 } @llvm.smul.with.overflow.i8(i8, i8)
declare { i8, i1 } @llvm.sadd.with.overflow.i8(i8, i8)
declare double @llvm.minnum.f64(double, double)
declare double @llvm.maxnum.f64(double, double)
declare double @llvm.minimum.f64(double, double)
declare double @llvm.maximum.f64(double, double)
declare double @llvm.floor.f64(double)
declare double @llvm.ceil.f64(double)
declare double @llvm.round.f64(double)
declare double @llvm.roundeven.f64(double)
declare double @llvm.rint.f64(double)
declare double @llvm.nearbyint.f64(double)
declare double @llvm.trunc.f64(double)
declare float @llvm.floor.f32(float)
declare double @llvm.fabs.f64(double)
declare float @llvm.copysign.f32(float, float)
declare double @llvm.fma.f64(double, double, double)
declare float @llvm.fmuladd.f32(float, float, float)
