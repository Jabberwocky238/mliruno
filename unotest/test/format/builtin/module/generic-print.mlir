// ---
// description: --mlir-print-op-generic 把 module 与 func 按通用格式打印，属性放在 <{..}> 里
// features: [builtin, func]
// flags: [generic]
// ---

// CHECK: "builtin.module"() ({
// CHECK-NEXT: "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
// CHECK-NOT: func.func @f
func.func @f() {
  return
}
