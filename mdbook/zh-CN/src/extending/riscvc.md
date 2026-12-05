# 案例：玄铁 RISC-V C 编译器

> **计划中**：`examples/riscvc` 正在编写；本章描述它的设计，随实现更新。

`examples/riscvc` 是一个面向 RV32、带平头哥玄铁 `XThead*` 扩展的 C 编译器，完全作为 mliruno 的扩展来构建：

- 有自己的 Cargo workspace，不是 mliruno workspace 的成员；
- 只依赖已发布的 crate（最新的 mliruno）；
- 玄铁**不属于**上游 MLIR，所以它的全部——方言、pattern、pass、后端插件——都在 example 里；mliruno 只增加通用的扩展点。

它覆盖独立工具链 [riscvc](https://github.com/Jabberwocky238/riscvc) 的全部功能，并且更多。

## 管线

```text
 C ──前端──► func/arith/cf/memref/llvm + xuantie ──玄铁 pass──► llvm 方言
   ──mlirtarget──► .ll ──mlirllvm + XuantieBackend──► .o ──ld──► ELF ──sim──► 运行
```

| 阶段 | 来自 |
|---|---|
| C 前端 | example（独立的 riscvc 没有） |
| MLIR 的解析、打印、校验 | mlirformat，在 example 的注册表 `Ops`（上游方言 + `xuantie`）上 |
| 通用 pass（`canonicalize`、`cse`、降到 llvm） | mlirpass |
| 玄铁指令选择（`th.mula`、`th.addsl`、`th.mveqz`、`th.ext` 等） | example 的 pattern 与 pass |
| `.ll` 导出 | mlirtarget |
| RV32 机器码 | mlirllvm（`target.riscv32`）+ example 的 `XuantieBackend` 插件 |
| 汇编器、链接器、反汇编器、模拟器 | example，像 riscvc 一样可按指令集模块扩展 |

## 扩展

LLVM 在 RV32 上支持的十个玄铁标量扩展：`XTheadBa`、`XTheadBb`、`XTheadBs`、`XTheadCmo`、`XTheadCondMov`、
`XTheadFMemIdx`、`XTheadMac`、`XTheadMemIdx`、`XTheadMemPair`、`XTheadSync`；每个都可在运行时选择，就像 `-march`
（`rv32imfc_xtheadmac_xtheadcondmov`）。

## 对照

与 mliruno 一样：期望输出来自参照工具（打开玄铁 feature 的 LLVM `clang`、`llc`、`llvm-mc`、`llvm-objdump`、`ld.lld`），
提交后原样比较；程序在模拟器里运行，结果与 LLVM 编出的对比。
