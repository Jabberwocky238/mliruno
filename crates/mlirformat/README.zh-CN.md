# mlirformat

[English](README.md)

MLIR 文本 ⇄ IR ⇄ 类型化的 Rust op，专为并行读写大模块而设计。

MLIR 行为对齐 **MLIR 23.1.5**（llvm-project `llvmorg-23.1.5`）：文本格式、各方言及其汇编格式都对照
`mlir-opt` 23.1.5 核对。

```sh
cargo add mlirformat        # 库（--no-default-features 时为 no_std + alloc）
```

## 强类型：不声明就报错

mlirformat 是一个**强类型**解析器。它接受的每个 op 都必须事先声明为 Rust 结构体（`#[mlir::op]`，
或手写 `Print` / `Parse`），并通过所属方言注册进 `MlirOpt`（`opt.load(...)`、`MlirOpt::upstream()`）。
声明就是契约：op 的名字、操作数、结果、region、后继、属性以及它们的类型。文本与声明对不上就报错，
绝不猜测。

- **未声明的 op → 报错。** 名字没有注册 template 的 op 一律报 ``unregistered op `x.y` ``，自定义形式
  和通用形式 `"x.y"(...)` 都一样。没有 `allow-unregistered-dialect` 模式，也没有把未知文本原样留存的兜底。
- **类型或形状对不上 → 报错。** 文本与声明的 op 不符（操作数缺了或多了、结果个数不对、类型不满足
  其类型变量、属性种类不对），op 的 `parse` 就会失败，错误指向出问题的文本。
- **自定义形式必须按声明解析。** op 自己的 `parse` 拒绝了文本，报的就是这个错误；解析器不会改为把
  op 存成原始文本。
- **要接受新 op，就先声明它。** 写一个 `#[mlir::op]` 结构体，
  放进 `#[mlir::dialect]`，再 `load` 这个方言。

```rust
let opt = MlirOpt::upstream();
assert!(opt.parse(r#"%0 = "demo.max"(%a, %b) : (i32, i32) -> i32"#).is_err()); // 没有加载 demo
```

## 架构

mlirformat 由五个部分组成，每部分只负责一件事：

| 部分 | 职责 | 位置 |
|---|---|---|
| **NameTable** | 承载重内容：字符串 | `src/names.rs`、`src/text.rs` |
| **Ir** | 用轻量索引 `XxxId` 承载结构 | `src/ids.rs`、`src/ir.rs` |
| **`print` / `parse`** | **op** 的核心：每个 op 掌管自己的语法 | `src/common.rs` 的 `Print` / `Parse` |
| **Printer / Parser** | **序列化**的核心：遍历整个模块 | `src/printer.rs`、`src/parser.rs` |
| **`execute`** | 原生并行：IR 按段构建，各段交给执行器运行 | `moremath::Executor` |

```text
 text ──► Parser ──(Parse::parse, per op)──► Module ──(Print::print, per op)──► Printer ──► text
                                               │
                 ┌─────────────────────────────┼──────────────────────────────┐
                 │ Operation   results / operands: ValueId                    │
                 │             successors: BlockId    regions: RegionId       │
                 │ Ir          RegionId → [BlockId]   BlockId → { args, ops } │
                 │ NameTable   ValueId → "%arg0" / "%3"   BlockId → "^bb1"    │
                 └────────────────────────────────────────────────────────────┘
              each segment is built apart and runs on moremath::Executor::execute
```

### NameTable：字符串

名字的文本是 IR 里最重的部分，只存放在 `NameTable<'a, V, B>`（`V` = `ValueId`，`B` = `BlockId`）
这一个地方。`Operation` 和 `Ir` 都不存名字。

- **读入**（名字 → id）：遵循 MLIR 的作用域规则。每个 region 开一层作用域（`push` / `pop`）。在
  region 内，使用可以出现在定义之前（CFG 跨块），所以一层作用域要等其中的名字全部定义后才 `seal`，
  `value` / `block` 查找都在 seal 之后进行。重定义、或内层名字遮蔽外层可见的名字，都会报错。
  `%x:2` 定义一包两个值，用 `%x#0`、`%x#1` 引用（`packs` / `packs_of`）。
- **写出**（id → 名字）：一个值要么用编号（`Head::Num`，由 `spell` 为整张表统一拼成字符串），要么
  保留读入时的字符串（`Head::Str`，按其 id 的段存放）。`spelling` / `write` / `label_of` 给出最终
  文本：`%3`、`%arg0#1`、`^bb2`。
- **字符串**类型是 `Str<'a>`：一个指针加一个长度，长度的最高位表示是否拥有所有权。默认借用源文本，
  所以读入时不会复制名字。

### Ir：id

`OpId`、`ValueId`、`BlockId`、`RegionId` 都是一个 `NonZeroU64`：高 32 位是**段**（segment），
低 32 位是段内**下标**（`Id::seg`、`Id::index`、`XxxId::at(seg, index)`）。一个 id 占 8 字节，
可 `Copy`，`Option<XxxId>` 仍是 8 字节。

- `Operation` 的 SSA 结构只存 id：`results` / `operands` 是 `ValueId`，`successors` 是 `BlockId`，
  `regions` 是 `RegionId`。属性、类型、位置则直接存值。
- `Ir` 存放 id 指向的内容：`IdVec<RegionId, Vec<BlockId>>` 存每个 region 的块，
  `IdVec<BlockId, BlockNode>` 存每个块的参数和 op；`names` 是 `NameTable`，`problems` 按 MLIR
  报错的顺序列出名字错误。
- `IdVec<K, T>` 每段存一行。分开构建的段用 `take_seg` / `absorb` 合并：整行搬过来，id 不变。
- `Module` 是 `{ items, ir }`：顶层 item，加上它们的 op 所指向的那一个 `Ir`。
- 打印器通过 `Source` trait（`names`、`blocks`、`args`、`len`、`ops`）读取 IR。`Ir` 实现了它，
  其他 crate 的 IR（例如 mlirpass 的 body）也可以实现它，从而复用同一个打印器。

解析时，常常先读到某个名字的使用，后读到它的定义。此时这个使用先成为一个占位 id（下标最高位置 1：
`value_ref` / `block_ref`），最后由 `Ir::resolve` 按作用域替换。如果没有任何作用域定义这个名字，
错误记入 `problems`，同时仍给它分配一个独立的值，保证文本能原样写回。

`mlirformat::index::Index::new(&ir, &op)` 是另一套只读编号，覆盖一个 op 及其内部的全部内容。它的
id 是稠密的（`0..count`，与 `Ir` 的 id 互不相干），供按位置编码的写出器使用：字节码的值编号、
SPIR-V 每个值一个 id。

### `print` / `parse`：op 的核心

每个 op 都是一个实现了 `Print` 和 `Parse` 的 Rust 结构体，这两个 trait 合起来就是这个 op 的全部语法：

```rust
pub trait Print { fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result; }
pub trait Parse: Sized { fn parse(p: &mut Parser<'_, '_>) -> R<Self>; }
pub trait Op: Print + Parse + Serialize + DeserializeOwned { const NAME: &str; const FORMAT: &str; … }
```

- `#[mlir::op(..., format = "...")]` 从 ODS 汇编格式生成这两者。
- `#[mlir::op(..., custom)]` 表示 `Print` / `Parse` 手写。
- 没有 `format` 的 op 没有自定义形式，始终打印成通用形式。

用 ODS 格式生成：

```rust
use mlirformat::{MlirOpt, Type, ValueId, mlir};

#[mlir::op("demo.max", format = "$lhs `,` $rhs attr-dict `:` type($result)", results(result))]
pub struct Max<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}

#[mlir::dialect("demo", ops = [Max])]
pub struct DemoDialect;

let mut opt = MlirOpt::upstream();
opt.load(DemoDialect);
let module = opt.parse(r#"%0 = "demo.max"(%a, %b) : (i32, i32) -> i32"#)?;
assert_eq!(opt.print(&module, None, &[], &moremath::ThreadSingle)?, "%0 = demo.max %a, %b : i32\n");
```

手写（`func.call_indirect`）：op 只和 id 打交道。由 `Parser` 把名字转成 id，再由 `Printer` 把 id
转回名字：

```rust
impl Print for CallIndirect<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::NAME)?;
        p.write_char(' ')?;
        p.value(self.callee)?;                      // ValueId → "%f"
        p.write_char('(')?;
        p.values(&self.callee_operands, ", ")?;
        p.write_char(')')?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}", self.callee_ty)?;
        p.loc(&self.loc)
    }
}

impl Parse for CallIndirect<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let callee = p.value()?;                    // "%f" → ValueId
        p.expect("(")?;
        let callee_operands = p.list(")", Parser::value)?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.fn_ty()?;
        /* … 组装结构体 … */
    }
}
```

`Op::template()` 把 op 的 `parse` / `print` 包装成 `Template`：一组作用于无类型 `Operation` 的函数
指针。`MlirOpt` 为每个 op 名存一个 template，因此序列化器不需要知道 op 的 Rust 类型。类型化 op 与
无类型 op 之间用 `Operation::to_op::<O>()` 和 `Operation::of_op(&op)` 互转，id 原样传递。

#### 字段标记

字段的 Rust 类型决定它在 MLIR 中的角色：`ValueId` 是操作数，`RegionId` 是 region，`BlockId` 是
后继块，`Type` 是类型变量，其余类型都是 property（`bool` 表示 unit 属性）。`Vec` 字段是变长的。
MLIR 名字默认就是字段名，可用 `name = "..."` 另行指定。

| 标记 | 字段是 |
|---|---|
| `#[slot(T)]` | 操作数（`ValueId`），类型由类型变量 `T` 决定 |
| `#[dtype]`、`#[dtype(i1)]`、`#[dtype(i1 = x)]`、`#[dtype(of = attr)]`、`#[dtype(eq = x)]`、`#[dtype(is = index)]`、`#[dtype(el = x)]`、`#[dtype(width = x)]` | 类型变量（结果在 `results(...)` 中列出），以及自定义形式中没写出该类型时如何推断 |
| `#[attr]`、`#[attr(int = "i32")]`、`#[attr(dialect = "arith.overflow", default = "<none>")]`、`dense = "i64"`、`symbol`、`bits = ...` | property。带 `default` 的 property 是 `Option`：解析时填入默认值，打印时省略 |
| `#[region]`、`#[successor]` | region（`RegionId`）、后继块（`BlockId`） |

宏会自动添加 `attrs`（可丢弃属性）和 `loc` 字段。整数枚举上的 `#[derive(mlir::Cases)]` 按 case
值生成 `TryFrom<i64>`。

### Printer / Parser：序列化的核心

`Parser<'a, 'd>` 和 `Printer<'p, 'd>` 负责模块级的工作，并为 op 提供原语；op 级的语法归各个 op 的
`parse` / `print`。

- **Parser** 读取别名（`#a = …`、`!t = …`）、`{-# … #-}` 元数据、通用形式
  `"x.y"(…) : (…) -> …`、region、块、块参数和位置，边读边构建 `Ir`。遇到自定义形式时，按 op 名
  （也会尝试加上默认方言和 `builtin` 前缀）查找 template 并调用其 `parse`。没有 template 的 op 报
  ``unregistered op `x.y` ``，template 的 `parse` 拒绝的文本同样报错。
  供 op 的 `parse` 使用的原语：`value` / `successor` / `region` / `block_arg`（文本 → id），以及
  `ty`、`attr`、`fn_ty`、`list`、`opt_dict`、`eat`、`expect` 等。
- **Printer** 写出 item、op 结果（连同成组写法 `%a, %b:2 = `）和通用形式。对每个 op 调用其
  template 的 `print`；若失败则回滚，改为打印通用形式（`attempt`：先打印到缓冲区）。名字和块从
  `Source` 读取（`with_source`；`module` 直接用模块自己的 `ir`）。供 op 的 `print` 使用的原语：
  `value` / `values` / `successor` / `block_arg` / `region`（id → 文本），`ids()`（在 `write!` 里
  写名字），以及 `op_name`、`attr_dict`、`nl`、`nested`、`loc` 等。

读和写都带一个执行器（任意 `moremath::Executor`；`ThreadSingle` 按顺序执行）：

```rust
let (opt, x) = (MlirOpt::upstream(), moremath::ThreadSingle);
let module = opt.parse(src, &x)?;                          // 文本 → Module { items, ir }
let module = opt.parse_file(src, "a.mlir", &x)?;           // 同上，并给 op 加 loc("a.mlir":行:列)
let op     = opt.parse_op(&aliases, "%0 = arith.addi %a, %b : i32", &x)?; // 单个 op
let text   = opt.print(&module, None, &[], &x)?;           // Module → 文本
let text   = opt.print(&op, Some(&ir), &aliases, &x)?;     // 单个 op，id 由 `ir` 命名
```

### `execute`：原生并行

并行是数据模型的一部分，而不是额外加的一层。每一段工作拿到自己的**段**，因此创建 id 时不需要加锁；
合并段只是搬行，不会重新编号。所有并行路径都通过 `moremath::Executor::execute`（`std` 下为
`ThreadMulti`；换成单线程执行器，同一套代码就串行运行）。

- **读入**：当一个块的 op 总量不少于 `MlirOpt::PARALLEL_BYTES` 时，`parse` 在 op 起始处把它切成
  若干段（约 `线程数 × 4`）。每段从一个 `AtomicU32` 领取新段号（0 号段属于顶层 parser），拥有自己的
  `Parser` 和 `Ir`。比一段还大的 op 会在自己的 region 内再切分。各段返回后，用 `Ir::absorb` 按顺序
  合并，再由 `Ir::resolve` 解析名字。
- **命名**：`NameTable::spell` 在同一个执行器上并行地把编号 `0..max` 拼成字符串。
- **写出**：`print` 把模块 body 的 op 分段打印，每段写入自己的 `String`，再按顺序拼接。

输出与单线程执行器的结果逐字节一致。

```rust
let exec = moremath::ThreadMulti::default();
let module = opt.parse(src, &exec)?;
let text   = opt.print(&module, Some(&module.ir), &[], &exec)?;
```

## MlirOpt：上下文

`MlirOpt` 是 `Parser` 和 `Printer` 查询的注册表：

- `load(dialect)` / `unregister(ns)`：注册或移除一个方言的 op template。
- `inject(template)` / `eject(name)`：替换或移除单个 op 的语法。手写形式就是这样覆盖生成形式的，
  因此生成的形式保持原样。
- `format(name)`：op 解析后的 ODS 格式，只构建一次。
- `spec(name)` / `traits(name)` / `knows_dialect(ns)`：某个名字注册的 op 结构体所声明的内容（字段、
  固有属性、trait、effect、ODS 约束）。
- `verify(&module)`：一段 IR 是否合法（ODS 约束、trait、各方言的规则）。
- `plugin(&dyn Plugin)`：外部 crate 通过 `Plugin` 加入自己的方言。每个上层 crate（mlirbytecode →
  mlirpass → mlirllvm → mlirtarget）的注册表都持有这一层的注册表。

## 方言

`MlirOpt::upstream()` 注册 MLIR 23.1.5 的全部方言：`affine`、`arith`、`async`、`bufferization`、
`builtin`、`cf`、`complex`、`emitc`、`func`、`gpu`、`index`、`linalg`、`llvm`、`math`、`memref`、
`pdl`、`scf`、`shape`、`tensor`、`tosa`、`ub`、`vector`、`x86`、`arm_neon`、`arm_sve`、`arm_sme`、
`nvgpu`、`nvvm`、`amdgpu`、`rocdl`、`xegpu`、`xevm`、`spirv`、`acc`、`irdl`、`ml_program`、`mpi`、
`omp`、`pdl_interp`、`ptr`、`quant`、`shard`、`smt`、`sparse_tensor`、`transform`、`vcix`、`wasmssa`。

- **手写**：`arith`、`builtin`、`cf`、`complex`、`func`、`index`、`math`、`ub`。
- **由 ODS 声明**（`*.gen.rs`）：其余方言。
- **手写覆盖**，用于 ODS 交给 C++ 实现的语法：`affine_ops`、`scf_hand`、`vector_hand`、`gpu_hand`、
  `llvm_hand`、`linalg_hand`、`bufferization_hand`。
- **类型读取器**：`llvm_types`、`emitc_types`、`spirv_types`。

格式引擎表达不了的 op 保留通用形式，那仍然是合法的 MLIR。`tests/dialects.rs` 把每个自定义形式与
`mlir-opt` 23.1.5 逐一核对。

### 自定义指令

上游把 ODS `custom<X>(...)` 指令的语法留给 C++ 实现；`src/syntax.rs` 改为在这里为每个指令声明一次：

```rust
syntax! {
    /// `[%a, 7, 42]`
    DynamicIndexList($values, $integers) = "[" zip($integers, $values) "]";
}
```

## 值层

属性和类型保留源文本（`Attribute::Builtin { name, body }`、方言类型的 `Extended`），所以往返是精确的。
`src/values/` 为需要在 IR 上做计算的代码，把这些文本解释成值：

| 什么 | 表示为 | MLIR |
|---|---|---|
| 数 | `ApInt`、`ApFloat` | `APInt`、`APFloat` |
| 常量 | `Const` ⇄ `Attribute` | `IntegerAttr`、`FloatAttr`、`DenseElementsAttr` |
| memref 布局 | `StridedLayout` ⇄ `Attribute` | `StridedLayoutAttr` |
| 仿射映射与集合 | `AffineMap`、`IntegerSet`、`AffineExpr` | 同名 |
| 量化类型 | `UniformQuantized` ⇄ `Type` | `quant::UniformQuantizedType` |
| 位置 | `Loc`、`Loc::fuse` | `FusedLoc` |

`IntoStatic::into_static` 让值拥有自己的全部文本，`Reborrow::reborrow` 返回重新借用这些文本的视图。
id 是 `Copy` 的，两种情况下都保持不变。

## op 的声明

一个 op 的全部信息都在它自己的 `#[mlir::op(..)]` 上，不按名字查表：

| 参数 | 声明什么 |
|---|---|
| `format = ".."`、`custom`、`results(..)`、`segments = ".."` | 语法 |
| `traits(IsTerminator, SingleBlockImplicitTerminator = Yield, HasParent = [A, B], NVVMRequiresSM = [90])` | trait（`OpTraits`；参数指向 op 结构体，编译时检查） |
| `effects(read(operand = 0), alloc(result = 0, resource = ".."))`、`effects(custom)` | 内存效应 |
| `ods("attr" = C::Int { .. }, ..)`、`kinds(operands = [K::Index], results = [K::Integer])` | 校验器检查的 ODS 约束 |
| `asm_name = ".."`、`asm_names = f`、`asm_arg_names = f` | 结果和块参数打印时的名字 |

声明和结构体矛盾时 `#[mlir::op]` 拒绝编译（例如 `SameOperandsAndResultType` 却让操作数和结果用不同的
类型变量）。op 的固有属性就是它的 `#[attr]` 字段。

## 布局

`src/` 由 `lib.rs`、`ir.rs`（IR 的数据及其校验）、`op.rs`（op 的声明：`Op`、spec、trait、interface、
`MlirOpt`、插件、共用的指令）、`parse.rs`、`print.rs`、`values/`、`dialects/` 组成。一个方言是一个
目录，一个 op 一个文件：`dialects/<d>/<op>.rs`（结构体、parse 和 print、单元用例），`_types.rs` /
`_syntax.rs`（方言内各 op 共用的东西），`mod.rs`（方言的声明和方言级用例）。

## 单元用例

op 文件和方言的 `mod.rs` 末尾是 `mlir_cases! { .. }`：`accept`（输入、期望的默认形式和泛型形式）、
`reject_parse`、`reject_verify`，每个用例是一个 `#[test]`。期望值来自 `mlir-opt` 23.1.5 的输出，而不是
本 crate 的输出（由 `scripts/accept/op_cases.py`、`synth_cases.py`、`make_cases.py` 写入，
`scripts/accept/unit_ref.py` 拿 `mlir-opt` 核对）。

## Features

| feature | 缺省 | 是什么 |
|---|---|---|
| `std` | 是 | 标准库和 moremath 的线程。不开时库是 `no_std` + `alloc` |
| `all-dialects` | 是 | 下面所有的 `dialect.*` |
| `dialect.<name>` | 是 | 一个 MLIR 23.1.5 方言的 op（共 46 个：`dialect.acc` … `dialect.xevm`）；`builtin` 始终在。用到别的方言的会打开它：`linalg`、`memref`、`vector` → `affine`；`math` → `arith`；`transform` → `emitc`、`ml_program`、`pdl_interp`、`async` |

没打开的方言不注册：读到它的 op 报 `unregistered op`，与任何没有方言声明的 op 一样。

## 许可

MIT
