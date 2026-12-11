// ---
// description: canonicalize 把 x + 0 折叠成 x，并删掉不再使用的常量
// features: [canonicalize, arith, func]
// args: "%s -p builtin.module(canonicalize)"
// ---

// CHECK: func.func @f(%arg0: i32) -> i32 {
// CHECK-NOT: arith.constant
// CHECK-NOT: arith.addi
// CHECK: return %arg0 : i32
func.func @f(%arg0: i32) -> i32 {
  %c0 = arith.constant 0 : i32
  %0 = arith.addi %arg0, %c0 : i32
  return %0 : i32
}
