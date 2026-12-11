// ---
// description: RV64 上 i32 的 arith.addi 选成 addw，结果放在 a0 返回
// spec: "6.5"
// features: [convert-arith-to-riscv, riscv-regalloc, arith, func, riscv]
// args: "%s --target=riscv64 -march=rv64gc -mabi=lp64d -p 'builtin.module(convert-arith-to-riscv{march=rv64gc abi=lp64d},riscv-regalloc{march=rv64gc})' -S"
// ---

// CHECK: .globl add
// CHECK: add:
// CHECK: addw a0,
// CHECK-NEXT: ret
func.func @add(%a: i32, %b: i32) -> i32 {
  %0 = arith.addi %a, %b : i32
  return %0 : i32
}
