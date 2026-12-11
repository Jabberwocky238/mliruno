# ---
# description: addi 编码为 I 型（opcode 0x13）
# features: [riscv, uno-mc]
# tool: uno-mc
# args: "--triple riscv64 --show-encoding %s"
# ---

# CHECK: addi a0, a1, 12 # encoding: [0x13,0x85,0xc5,0x00]
addi a0, a1, 12
