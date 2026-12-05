
define ptr @f() {
  %g = getelementptr <vscale x 4 x i32>, ptr null, i64 1
  ret ptr %g
}
