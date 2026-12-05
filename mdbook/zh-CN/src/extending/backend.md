# 一直到机器码

你的 pass 之后，模块降到 llvm 方言；从那里还剩两步。

```text
SSA<Ops>（llvm 方言）──mlirtarget──► .ll ──mlirllvm──► .o
```

## 导出：mlirtarget

mlirtarget 把 llvm 方言写成 LLVM IR 文本。在此之前把你自己的 op 降掉——降成 llvm 方言的 op、intrinsic 调用
（`llvm.call_intrinsic`，或声明一个 `llvm.*` 函数）或 `llvm.inline_asm`——导出器就不会看到它们。

## LLVM IR 到目标代码：mlirllvm

mlirllvm 不依赖 MLIR；它读 `.ll`，有自己的扩展点：往调用方持有的 `Registry` 里添加东西的 `Plugin`：

```rust
use mlirllvm::{OptLevel, Plugin, Registry, Target, compile, parse, write};

struct XuantieBackend;

impl Plugin for XuantieBackend {
    fn register(&self, r: &mut mlirllvm::Registry<'_>) {
        r.intrinsic(Box::new(ThMula));      // llvm.riscv.th.mula：签名、属性、降级
        r.pass(xuantie_peephole());          // 一个 LLVM IR pass，可由 -passes= 选择，也可进 -O pipeline
    }
}

let mut reg = Registry::builtin();
reg.load(&XuantieBackend);
let m = parse(&ll)?;
let target = Target::parse("riscv32-unknown-elf")?;
let obj = write(target, &compile(&m, &reg, target, OptLevel::O2, &pool)?)?;
```

一个 `Intrinsic` 给出名字、签名、属性和所属 target，调用在指令选择之前怎样**降级**，以及为 target 保留下来的调用
是哪条机器指令（`machine()`）。读 `.ll` 时调用了注册表里没有的 intrinsic 就是错误。

（mlirllvm 不在“不用动态派发”的规则之内——它的 intrinsic 和 pass 是 trait object——但注册表仍是调用方持有的值，
绝不是全局变量。）

## 后端不认识的指令

> **进行中**：mlirllvm 的 RISC-V 后端是 RV32I，扩展还不能加入带编码的**新机器指令**：intrinsic 只能降成 mlirllvm
> 认识的指令，RV32 的内联汇编只接受少数几个助记符。计划中的通用扩展点仿照上游：内联汇编里的 `.insn`
> （`.insn r opcode, funct3, funct7, rd, rs1, rs2` 及其他格式），以及能选择到这种编码的 intrinsic。厂商指令本身仍留在
> 扩展 crate 里。
