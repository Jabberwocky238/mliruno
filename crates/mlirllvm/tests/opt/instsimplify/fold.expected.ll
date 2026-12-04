
define i32 @ints() {
entry:
  ret i32 1879048179
}

define i1 @int_cmps() {
entry:
  ret i1 true
}

define i32 @poisons() {
entry:
  ret i32 poison
}

define i64 @int_casts() {
entry:
  ret i64 -1
}

define double @floats() {
entry:
  ret double -4.500000e+00
}

define float @float32() {
entry:
  ret float 3.000000e-01
}

define i1 @fcmps() {
entry:
  ret i1 false
}

define i32 @fp_to_int() {
entry:
  ret i32 poison
}
