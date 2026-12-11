# ---
# description: 不认识的助记符报错并指出助记符
# features: [riscv, uno-mc]
# tool: uno-mc
# args: "--triple riscv64 %s"
# negative:
#   phase: parse
#   message: 方言 riscv 没有助记符 `bogus`
# ---

bogus a0, a1
