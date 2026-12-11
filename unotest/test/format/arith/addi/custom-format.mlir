// ---
// description: arith.addi 的 custom 格式读入后原样打印，且输出能读回
// spec: "6.8"
// features: [arith, func]
// flags: [roundtrip]
// ---

// CHECK: func.func @f(%arg0: i32, %arg1: i32) -> i32 {
// CHECK-NEXT: %0 = arith.addi %arg0, %arg1 : i32
// CHECK-NEXT: return %0 : i32
func.func @f(%arg0: i32, %arg1: i32) -> i32 {
  %0 = arith.addi %arg0, %arg1 : i32
  return %0 : i32
}
