# mlirllvm：LLVM IR 到机器码

mlirllvm 是用 Rust 写的 LLVM：读写 `.ll` 的 LLVM IR、intrinsic、LLVM IR 上的 `-O0`..`-O3`，以及生成 CPU 机器码和
可重定位目标文件——即 LLVM 的 `opt` 和 `llc -filetype=obj` 的功能。它只依赖 moremath：不依赖 mlirformat、mlirpass，
也不经过 MLIR。工作区其余部分通过 `.ll` 文本与它衔接。

行为对齐 **LLVM 23.1.5**：每个 pass 对照 `opt -passes=<pass>`，每条编码对照 `llvm-mc`。

## 目录

| 路径 | 内容 | 对应上游 |
| --- | --- | --- |
| `src/ir/` | LLVM IR 的内存表示（module、function、block、instruction、type、constant）；读写 `.ll` | `IR`、`AsmParser` |
| `src/intrinsics/` | 一个 intrinsic 一个文件：名字与重载、签名、属性、降级 | `Intrinsics*.td` |
| `src/opt/` | LLVM IR 上的 pass、按名字的 `-passes=`、各级 `-O` 的 pipeline | `Transforms`、`PassBuilder` |
| `src/codegen/` | 按 CPU 的合法化、指令选择、寄存器分配、编码 | `CodeGen`、`Target/*` |
| `src/object/` | ELF、Mach-O、COFF；由 triple 得到目标 | `MC`、`Object` |

## pass 与 pipeline

`sroa`、`mem2reg`、`early-cse`、`instsimplify`、`instcombine`、`simplifycfg`、`sccp`、`gvn`、`licm`、`tailcallelim`。
pipeline 按函数拆成任务交给 moremath 的执行器，结果与执行器无关。

| 级别 | pipeline |
| --- | --- |
| `-O0` | 无 |
| `-O1` | sroa、mem2reg、early-cse、tailcallelim、simplifycfg、licm、sccp、instcombine、simplifycfg |
| `-O2`、`-O3` | 同 `-O1`，在 licm 之后加 gvn |

## 目标

| feature | CPU | 目标文件格式 |
| --- | --- | --- |
| `target.x86_64` | x86-64 | ELF、Mach-O、COFF |
| `target.aarch64` | AArch64（含 NEON） | ELF、Mach-O、COFF |
| `target.x86` | i686 + SSE2（cdecl） | ELF |
| `target.mips32` | MIPS32r2（o32，小端） | ELF |
| `target.mips64` | MIPS64r2（n64，小端） | ELF |
| `target.riscv32` | RV32I（ilp32） | ELF |

## 用法

```sh
cargo run -p mlirllvm --release -- -O2 -mtriple=x86_64-linux-gnu foo.ll -o foo.o
# mlirllvm [-O0|-O1|-O2|-O3] [-mtriple=<triple>] [-filetype=obj] [-o <out>] [--threads=<n>] [<in.ll>|-]
```

```rust
use mlirllvm::{OptLevel, Registry, Target, compile, parse, write};

let m = parse(&std::fs::read_to_string("foo.ll")?)?;
let registry = Registry::builtin();
let target = Target::parse("arm64-apple-macosx14.0")?;
let compiled = compile(&m, &registry, target, OptLevel::O2, &moremath::ThreadMulti::default())?;
std::fs::write("foo.o", write(target, &compiled)?)?;
```

mlirllvm 不依赖 MLIR，所以“不用动态派发”的规则不适用于它：它的 intrinsic 和 pass 是调用方持有的注册表里的
trait object（仍然没有全局变量）。
