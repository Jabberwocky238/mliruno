# mlirllvm

[English](README.md)

用 Rust 写的 LLVM：读写 `.ll` 的 LLVM IR、intrinsic、LLVM IR 上的 `-O0`..`-O3`，以及由它生成 CPU 机器码和
可重定位目标文件——即 LLVM 的 `opt` 和 `llc -filetype=obj` 的功能。只依赖 [moremath](../moremath)：不依赖
mlirformat、mlirpass，也不经过 MLIR。工作区的其余部分通过 `.ll` 文本与它衔接（mlirtarget 把 llvm 方言写成 `.ll`）。

行为对齐 **LLVM 23.1.5**（llvm-project `llvmorg-23.1.5`）：每个 pass 对照 23.1.5 的 `opt -passes=<pass>` 输出，
每条编码对照 `llvm-mc`。

## 目录

| 路径 | 内容 | 对应上游 |
| --- | --- | --- |
| `src/ir/` | LLVM IR 的内存表示（module、function、block、instruction、type、constant）；读写 `.ll` | `IR`、`AsmParser` |
| `src/intrinsics/` | 一个 intrinsic 一个文件：名字与重载、签名、属性、降级；`aarch64/` 是目标专属的 | `Intrinsics*.td` |
| `src/opt/` | LLVM IR 上的 pass、按名字的 `-passes=`、各级 `-O` 的 pipeline | `Transforms`、`PassBuilder` |
| `src/codegen/` | 按 CPU 的合法化、指令选择、寄存器分配、编码、JIT stencil | `CodeGen`、`Target/*` |
| `src/object/` | ELF、Mach-O、COFF；由 triple 得到目标 | `MC`、`Object` |
| `src/plugin.rs` | `Plugin` 与 `Registry`：从外部添加 intrinsic 和 pass | — |
| `src/main.rs` | `llc` 式的二进制 `mlirllvm` | `llc` |
| `scripts/` | 从 LLVM td 生成指令选择表（`isel.py`、`isel_dag.py`）、intrinsic 清单、`.ll` 语料 | — |

## Pass 与 pipeline

`sroa`、`mem2reg`、`early-cse`、`instsimplify`、`instcombine`、`simplifycfg`、`sccp`、`gvn`、`licm`、
`tailcallelim`。函数 pass 看到一个函数和模块的其余部分；pipeline 按函数拆成任务交给 moremath 的执行器
（`ThreadSingle` 或 `ThreadMulti`），结果与执行器无关。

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

`all-targets`（默认）打开全部；`std`（默认）提供二进制和 `ThreadMulti`。不开 `std` 时为 `no_std` + `alloc`。
32 位目标和 MIPS64 在 `-O0` 用 LLVM 的快速选择器（每个值放在栈帧槽里）。

## 用法

```sh
cargo run -p mlirllvm --release -- -O2 -mtriple=x86_64-linux-gnu foo.ll -o foo.o
# mlirllvm [-O0|-O1|-O2|-O3] [-mtriple=<triple>] [-filetype=obj] [-o <out>] [--threads=<n>] [-print-lir] [<in.ll>|-]
```

没有 `-mtriple` 时用模块的 `target triple`；没有 `-o` 时目标文件写在输入旁边，名为 `<stem>.o`。

```rust
use mlirllvm::{OptLevel, Registry, Target, compile, parse, write};

let m = parse(&std::fs::read_to_string("foo.ll")?)?;
let registry = Registry::builtin();
let target = Target::parse("arm64-apple-macosx14.0")?;
let compiled = compile(&m, &registry, target, OptLevel::O2, &moremath::ThreadMulti::default())?;
std::fs::write("foo.o", write(target, &compiled)?)?;
```

像 `opt -passes=` 一样只跑一条 pipeline（`examples/dumpopt.rs`）：

```rust
let mut m = mlirllvm::parse(&text)?;
let passes = mlirllvm::Passes::builtin();
passes.parse("sroa,instcombine,simplifycfg")?.run(&mut m, &moremath::ThreadSingle);
print!("{m}");
```

## 扩展

`Plugin` 把自己带来的东西注册进 `Registry`（`Registry::load`）：intrinsic（`Intrinsic`：签名、属性、降级）和
pass（`FunctionPass`、`ModulePass`），同名的会被替换。没有全局变量：注册表是调用方持有的值。读 `.ll` 时遇到
注册表里没有的 `llvm.*` 声明直接报错。

机器指令也可以从外部扩展：一个保留给目标的 intrinsic，如果它的 `machine()` 是 `LegalOp::Ext(name)`，就是一条名为
`name` 的指令，后端请 `Insts` 给出编码（`compile_with(.., &insts)`；`Riscv32Emit { optimism, insts }`）。后端
把操作数读进寄存器（常量直接给出它的值），插件写出指令字，后端再把结果写回。后端对 `Insts` 泛型，没有动态派发。
示例见 `tests/xuantie.rs`：平头哥玄铁的 `th.addsl`、`th.ff1`、`th.rev`、`th.mveqz`（XTheadBa、XTheadBb、
XTheadCondMov），RV32，用 llvm-mc 核对。

## 测试

```sh
cargo test -p mlirllvm                                   # 单元测试、tests/opt、plugin
cargo test -p mlirllvm --test machine_code               # 编码对照 llvm-mc（LLVM_MC），并在进程内运行
MLIRLLVM_LL_CORPUS=<dir> cargo test -p mlirllvm --test ll_corpus -- --ignored   # .ll 往返
```

- `tests/opt/<pass>/*.ll` 与 `*.expected.ll`：23.1.5 的 `opt -passes=<pass>` 的输出。
- `scripts/ll_corpus.sh` 生成 `ll_corpus` 用的语料：clang 为每个 `tests/e2e` 程序、每个目标、`-O0` 与 `-O2` 写出的 `.ll`。
- 验收：工作区根的 `scripts/accept/p3a.sh`。

## 许可证

MIT
