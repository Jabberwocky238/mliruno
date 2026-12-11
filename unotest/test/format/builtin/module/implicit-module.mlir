// ---
// description: 顶层不是 builtin.module 时，读入后包进一个隐式的 module
// features: [builtin, func]
// ---

// CHECK: module {
// CHECK-NEXT: func.func @f() {
// CHECK-NEXT: return
func.func @f() {
  return
}
