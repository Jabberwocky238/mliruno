; an integer to a half or a bfloat, folded (rounded once; out of range an infinity); a scalar zeroinitializer written as its value
@z = global i8 zeroinitializer

define half @f() {
  %a = sitofp i32 -70000 to half
  ret half %a
}
define bfloat @g() {
  %a = uitofp i32 257 to bfloat
  ret bfloat %a
}
define half @h() {
  %a = sitofp i16 2049 to half
  ret half %a
}
