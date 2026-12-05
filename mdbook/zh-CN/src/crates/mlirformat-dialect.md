# 方言与注册表

只有三个概念：**op**、**方言**、**注册表**。

## 方言

方言只在一处声明：它的 `mod.rs` 里的 `#[mlir::dialect]`。宏写出的 enum **就是**方言，命名为 `<名字>Dialect`，
命名空间是 `Dialect::NAMESPACE`：

```rust
#[mlir::dialect(
    "cf",
    ops = [Br<'a>, CondBr<'a>, Assert<'a>, Switch<'a>],
    interfaces = [BranchOpInterface(Br, CondBr, Switch)]
)]
pub enum CfDialect<'a> {}
// 写出：enum CfDialect<'a> { Br(Box<Br<'a>>), CondBr(Box<CondBr<'a>>), .. }
```

- 列出的 op 名字不在该命名空间下时编译不过。
- `interfaces = [..]` 列出哪个 op 实现了哪个 interface，宏据此写出 enum 层的派发（见 [interface](mlirformat-interface.md)）。
- 方言级校验是在这个 enum 上 `impl VerifyDialect`。

## 注册表

注册表是方言 enum 组成的 enum，只有一层：

```rust
#[mlir::registry]
enum Core<'a> {
    Builtin(BuiltinDialect<'a>),
    Func(FuncDialect<'a>),
    Arith(ArithDialect<'a>),
    Cf(CfDialect<'a>),
    #[cfg(feature = "dialect.scf")]
    Scf(ScfDialect<'a>),
}
```

它写出 mlircontext 的 `Registry`、mlirformat 的 `Registry`（按 `match` 读、打印、校验）、每个方言的 `Embed<D>`，
以及经 `Leaf`（op 所属的方言）的 blanket 实现得到的每个 op 的 `Contains<T>`——注册表不需要知道方言里有哪些 op。

## 全部上游方言

没有 `UpstreamOp` 这个类型。便利宏把上游方言写成**你自己的** enum 的变体，每个只在对应 `dialect.<name>` feature
打开时写出：

```rust
#[mlirformat::mlir::upstream]   // 写出 Cf(CfDialect)、Arith(ArithDialect) …… 打开了的上游方言
#[mlir::registry]
enum Ops<'a> { Mine(MyDialect<'a>) }   // 没有自己的方言时就是空的
```

## 方言依赖

一个方言需要另一个时（nvgpu → nvvm → llvm），由 Cargo feature 的依赖表达；一个测试检查它与上游的
`dependentDialects` 一致。

## 上游方言

`affine`、`arith`、`async`、`bufferization`、`builtin`、`cf`、`complex`、`emitc`、`func`、`gpu`、`index`、`linalg`、
`llvm`、`math`、`memref`、`pdl`、`scf`、`shape`、`tensor`、`tosa`、`ub`、`vector`、`x86`、`arm_neon`、`arm_sve`、
`arm_sme`、`nvgpu`、`nvvm`、`amdgpu`、`rocdl`、`xegpu`、`xevm`、`spirv`、`acc`、`irdl`、`ml_program`、`mpi`、`omp`、
`pdl_interp`、`ptr`、`quant`、`shard`、`smt`、`sparse_tensor`、`transform`、`vcix`、`wasmssa`。

每个方言是 mlirformat 的一个模块（`mlirformat::scf` 等）——这是唯一允许 `pub mod` 的地方。
