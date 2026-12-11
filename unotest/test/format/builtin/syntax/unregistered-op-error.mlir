// ---
// description: 未注册的 op 直接报错，并指出 op 名（mliruno 不允许未知 op）
// features: [builtin, func]
// negative:
//   phase: parse
//   message: unregistered op `foo.bar`
// ---

func.func @f() {
  "foo.bar"() : () -> ()
  return
}
