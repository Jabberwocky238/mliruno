# mlirformat：读、写、校验

mlirformat 回答关于一段 IR 的三个问题：读得进吗（parse），怎么写出（print），合法吗（verify）。它还包含
MLIR 23.1.5 全部上游方言的 op，以及声明 op、方言、注册表的宏。

pass、改写、fold、canonicalize、降级不在这里，在 [mlirpass](mlirpass.md)。

## 入口

```rust
pub fn parse<'a, O: Registry<'a>>(src: &'a str) -> R<(SSA<'a, O>, Vec<(String, String)>)>;
pub fn print<'a, O: Registry<'a>>(ssa: &SSA<'a, O>, aliases: &[(String, String)], generic: bool) -> Result<String, fmt::Error>;
pub fn verify<'a, O: Registry<'a>>(ssa: &SSA<'a, O>) -> Result<(), Invalid>;
```

三者都对 op 集合 `O` 泛型。`parse` 返回 IR 和读到的 alias；`print` 把它们写回（`generic = true` 时所有 op 都用通用形式）。

## 读

- 解析器直接建 `SSA`。名字作用域表只在解析器里；先使用后定义的名字经 `SSA::forward` / `define`；在 op 之前读到的
  region 读完后接到 op 上。
- 自定义形式按 op 名在 `O` 中查找（也会尝试默认方言和 `builtin` 前缀）。名字不在 `O` 里就是
  ``unregistered op `x.y` ``，自定义形式和通用形式都一样。
- op 自己的 `parse` 拒绝了文本，报的就是这个错误；解析器从不退回去把文本原样保留。
- 大的 block 在 op 边界处切开并行读，每块读进 `fork` 出来的 `SSA`，再按顺序 `absorb`。

## 写

打印器读 `SSA`，按 `mlir-opt` 的规则生成值和块的名字（`%0`、`%arg0`、asm 名字、`^bb1`），因此输出与 `mlir-opt`
逐字节一致。自定义形式打印不出来的 op 改用通用形式。

## 校验

`verify` 逐个 op 检查 `#[mlir::op]` 中声明的 ODS 约束和 trait、op 自己的 `VerifyOp`（如果有），以及各方言的
`VerifyDialect` 规则。校验器取 `&SSA` 和 `OpId`，经生成的访问器读操作数，经 `ssa.value_type` 读类型。

## 值层

属性和类型保留源文本，所以往返是精确的。`values` 为需要在 IR 上计算的代码解释这些文本：

| 什么 | 表示为 | MLIR |
|---|---|---|
| 数 | `ApInt`、`ApFloat` | `APInt`、`APFloat` |
| 常量 | `Const` ⇄ `Attribute` | `IntegerAttr`、`FloatAttr`、`DenseElementsAttr` |
| memref 布局 | `StridedLayout` ⇄ `Attribute` | `StridedLayoutAttr` |
| 仿射映射与集合 | `AffineMap`、`IntegerSet`、`AffineExpr` | 同名 |
| 位置 | `Loc`、`Loc::fuse` | `FusedLoc` |

## 布局

`src/` 由 `lib.rs`、`ir.rs`（校验）、`op.rs`（op 的声明：`Op`、spec、trait、共用的指令）、`parse.rs`、`print.rs`、
`values/`、`interfaces/`（一个 interface 一个文件）和 `dialects/` 组成。一个方言一个目录，一个 op 一个文件：
`dialects/<d>/<op>.rs`（结构体、它的 interface 实现、单元用例），`_types.rs` / `_syntax.rs` 放方言内各 op 共用的东西，
`mod.rs` 放方言的声明。

## feature

| feature | 默认 | 是什么 |
|---|---|---|
| `std` | 是 | 标准库和 moremath 的线程；关掉时为 `no_std` + `alloc` |
| `all-dialects` | 是 | 下面全部 `dialect.*` |
| `dialect.<name>` | 是 | 一个 MLIR 23.1.5 方言（共 46 个）；`builtin` 始终在。用到别的方言的会打开它 |

feature 没打开的方言不在上游注册表里：它的 op 是未注册的。
