@c = private unnamed_addr constant { i8, i32, float, i16 } { i8 120, i32 1000, float 2.500000e+00, i16 -7 }, align 4
@arr = internal constant [3 x i64] [i64 1, i64 2, i64 3], align 8
@var = global i32 5, align 4

define i64 @load_const() {
entry:
  %a = load i64, ptr @c, align 4
  %b = load i64, ptr getelementptr inbounds (i8, ptr @c, i64 8), align 4
  %f = load float, ptr getelementptr inbounds (i8, ptr @c, i64 8), align 4
  %x = load i64, ptr getelementptr inbounds ([3 x i64], ptr @arr, i64 0, i64 2), align 8
  %v = load i32, ptr @var, align 4
  %fi = fptosi float %f to i64
  %vi = sext i32 %v to i64
  %s1 = add i64 %a, %b
  %s2 = add i64 %s1, %x
  %s3 = add i64 %s2, %fi
  %s4 = add i64 %s3, %vi
  ret i64 %s4
}

define i64 @pack(i32 %lo, i32 %hi) {
entry:
  %h = zext i32 %hi to i64
  %hs = shl i64 %h, 32
  %l = zext i32 %lo to i64
  %m = and i64 %hs, -4294967296
  %r = or i64 %m, %l
  ret i64 %r
}

define [2 x double] @agg() {
entry:
  %a = insertvalue [2 x double] poison, double 1.500000e+00, 0
  %b = insertvalue [2 x double] %a, double 2.500000e+00, 1
  ret [2 x double] %b
}
