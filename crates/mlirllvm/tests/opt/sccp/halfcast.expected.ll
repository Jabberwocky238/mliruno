
@z = global i8 0

define half @f() {
  ret half -inf
}

define bfloat @g() {
  ret bfloat 2.560000e+02
}

define half @h() {
  ret half 2.048000e+03
}
