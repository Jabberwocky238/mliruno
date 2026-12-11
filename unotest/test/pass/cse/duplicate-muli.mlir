// ---
// description: cse 合并两条相同的 arith.muli，后续使用改用第一条的结果
// features: [cse, arith, func]
// args: "%s -p builtin.module(cse)"
// ---

// CHECK: %0 = arith.muli %arg0, %arg1 : i32
// CHECK-NEXT: %1 = arith.addi %0, %0 : i32
// CHECK-NOT: arith.muli
func.func @f(%arg0: i32, %arg1: i32) -> i32 {
  %0 = arith.muli %arg0, %arg1 : i32
  %1 = arith.muli %arg0, %arg1 : i32
  %2 = arith.addi %0, %1 : i32
  return %2 : i32
}
