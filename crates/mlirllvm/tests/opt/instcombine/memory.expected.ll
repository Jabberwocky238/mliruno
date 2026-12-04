
@c = private unnamed_addr constant { i8, i32, float, i16 } { i8 120, i32 1000, float 2.500000e+00, i16 -7 }, align 4
@arr = internal constant [3 x i64] [i64 1, i64 2, i64 3], align 8
@var = global i32 5, align 4

define i64 @load_const() {
entry:
  %v = load i32, ptr @var, align 4
  %vi = sext i32 %v to i64
  %s4 = add nsw i64 %vi, 285740955074685
  ret i64 %s4
}

define i64 @pack(i32 %lo, i32 %hi) {
entry:
  %h = zext i32 %hi to i64
  %hs = shl nuw i64 %h, 32
  %l = zext i32 %lo to i64
  %r = or disjoint i64 %hs, %l
  ret i64 %r
}

define [2 x double] @agg() {
entry:
  ret [2 x double] [double 1.500000e+00, double 2.500000e+00]
}
