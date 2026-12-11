// ---
// description: 64 位 add（立即数）编码，sf 位取自目标寄存器 x0
// spec: "6.7"
// features: [aarch64, uno-mc]
// tool: uno-mc
// args: "--triple aarch64 --show-encoding %s"
// ---

// CHECK: add x0, x1, #12 // encoding: [0x20,0x30,0x00,0x91]
add x0, x1, #12
