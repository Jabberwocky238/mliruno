; SCCP does not fold a getelementptr of a scalable type into a constant expression.

define ptr @f() {
  %g = getelementptr <vscale x 4 x i32>, ptr null, i64 1
  ret ptr %g
}
