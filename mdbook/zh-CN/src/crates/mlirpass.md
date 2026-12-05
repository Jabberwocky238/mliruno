# mlirpass：变换

mlirpass 负责改变 IR：pass 管理器、模式改写、方言转换、分析、fold 与 canonicalize，以及上游不涉及 LLVM 的变换和
下降（`*-to-llvm` 在 mlirllvm 一侧）。它工作在 mlircontext 的 `SSA<O>` 上，其中一切都对 op 集合 `O` 泛型。

> **进行中**：迁到 `SSA<O>` 的工作正在进行。还没移植的源码放在 `src/legacy/`（不参与构建），移植一个搬走一个。

## pass 是类型

```rust
pub trait Pass<'a, O, X> {
    const NAME: &'static str;
    const ANCHOR: Option<&'static str> = None;
    const OPTIONS: &'static [&'static str] = &[];

    /// 在 `op` 上运行；可以并行的工作交给 `x`
    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, x: &X) -> Result<(), Error>;
}
```

pass 对 op 的需求写在约束里。`trivial-dce` 只需要一个注册表；`reconcile-unrealized-casts` 需要 cast op：

```rust
impl<'a, O: Registry, X: Executor + Sync> Pass<'a, O, X> for TrivialDce { .. }
impl<'a, O: Registry + Contains<UnrealizedConversionCast<'a>>, X: Executor + Sync> Pass<'a, O, X>
    for ReconcileUnrealizedCasts { .. }
```

## pass 集合与管线

pass 集合是类型列表：`()`、`(P, Rest)` 或 `BothPasses<A, B>`（trait `PassSet`）。上游与方言无关的 pass 是

```rust
pub type Transforms = (Canonicalizer, (Cse, (StripDebugInfo, (TrivialDce, ()))));
```

使用方的集合写成 `BothPasses<Transforms, Mine>`，不需要宏。

- `--pass-pipeline` 是运行时的字符串，pass 按名字在集合里查找。集合里名字唯一（`check_unique`），所以集合怎么排列、
  怎么组合，结果都一样。
- 查找是对静态类型列表逐个比较，单态化：不存函数指针，不需要反射。
- `PassManager<'a, O, X, P, V>` 记下管线中的 pass 名与选项，经 `P` 派发。每个 pass 之后的校验也是类型
  （`trait Verify`；不校验用 `NoVerify`）。

```rust
let pm = mlirpass::parse::<O, X, BothPasses<Transforms, Mine>, NoVerify>(
    "builtin.module(func.func(canonicalize,cse))")?;
pm.run(&mut ssa, module, &moremath::ThreadMulti::default())?;
```

## pattern

```rust
pub trait Pattern<'a, O> {
    const NAME: &'static str;
    const BENEFIT: u16 = 1;
    fn matches(op: &O) -> bool { true }
    fn apply(r: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool;
}
```

集合是 `()`、`(P, Rest)`、`BothPatterns<A, B>`（trait `Patterns`）。尝试的顺序由 `Selection` 决定：先按 benefit，
再按名字，与类型列表的书写顺序无关。

驱动：

- `apply_greedily`：贪心的 pattern 驱动，带 fold（`GreedyConfig`）。
- `apply_partial_conversion`、`apply_type_conversion`：方言转换；要转换哪些 op、哪些 op 非法，也都是 op 集合（`OpSet<O>`）。

## rewriter

所有修改经过 `Rewriter`（`create`、`create_block`、`replace_op`、`replace_op_uses`、`erase_op`、`convert_block_args`
等）。上游 rewriter 记录的东西——撤销日志、worklist 通知、增量校验——由 rewriter 而不是 `SSA` 保存。

## 在这里定义的 interface

涉及 pass 过程的 interface——fold、canonicalization pattern、常量物化、bufferize、inline、`ConvertToLLVM` /
`ConvertToEmitC`——在 mlirpass 定义，并在这里给 mlirformat 的 op 实现。每个方言在自己的 `mod.rs` 里列出哪个 op
实现了哪个 interface，由 mlirpass 自己的宏写出 enum 层的派发。

## 布局

| 路径 | 内容 | 对应上游 |
|---|---|---|
| `pass.rs` | `Pass`、`PassSet`、`PassManager`、管线语法、`Verify` | `mlir/Pass` |
| `rewrite.rs` | `Rewriter`、`Pattern`、贪心驱动、方言转换 | `PatternMatch`、`GreedyPatternRewriteDriver`、`DialectConversion` |
| `analysis.rs` | effect、支配关系、data layout、memref 布局 | `Analysis`、`Interfaces` |
| `symbols.rs` | 符号表 | `SymbolTable` |
| `transforms/` | 与方言无关的 pass | `mlir/lib/Transforms` |
| `dialects/<d>/` | 方言的 interface、fold、canonicalize、它自己的变换 | `Dialect/*/IR`、`Dialect/*/Transforms` |
| `conversion/` | 方言到方言的下降（`scf_to_emitc.rs`、`tosa_to_linalg.rs` 等） | `mlir/lib/Conversion` |

## feature

`dialect.<name>` 打开一个方言的 pass 和 pattern；跨方言的 pass 在它涉及的方言都打开时才编译。`std` 默认打开；
关掉时为 `no_std` + `alloc`。
