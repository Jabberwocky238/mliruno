# mliruno SPEC

本文件规定 mliruno 每个阶段的**目标**和**验收方法**。一个阶段只有在验收脚本全部通过后才算完成；
没有写进验收的东西不算承诺，写进了验收的东西不能靠"大致通过"交差。

当前只写第一阶段。后续阶段在第一阶段验收通过后再写。

---

## 总则（所有阶段适用）

### 参照物

- 行为参照是 **MLIR 23.1.5**（llvm-project `llvmorg-23.1.5`）的 `mlir-opt`。
- 参照输出是 `mlir-opt` 生成后提交进仓库的文件（`tests/corpus/`、各 crate 的 `tests/fixtures/`），
  由各自的 `scripts/fixtures.py` 用真实的 `mlir-opt` 生成。**参照文件不许手改**；要变只能重新跑
  `mlir-opt` 生成，并在提交说明里写明原因。

### 验收的写法

1. **期望输出只来自参照文件，原样比较。** 不许先用本项目自己的 parser/printer 把期望输出读一遍、
   再打印一遍，然后拿去比较——那样两边的错误会互相抵消。
2. **不许在运行时按错误信息跳过用例。** 必须排除的用例写进一个显式的排除清单（文件路径 + chunk 序号 +
   原因），清单本身纳入版本管理、在验收报告中给出条数。
3. **不许用"底线数字"代替通过。** 每个验收项要么全部通过，要么列出的每一个例外都在排除清单里。
4. **全量跑。** 不许默认只抽样（例如每 10 个文件取 1 个）。
5. 每个阶段有一个验收脚本 `scripts/accept/p<N>.sh`，输出每一项 `ok` / `FAIL` 和数字，退出码为 0 当且仅当
   全部通过。

### 一直有效的工程规则

- 不创建 git worktree，也不把仓库复制到别的目录；所有修改都在当前工作目录里进行。
- 不用全局变量（`static` 项），尽量不用 `'static`。
- 不接受未注册的 op：没有 `allowUnknownOperations` / `allow-unregistered-dialect` 模式，也没有把未知文本
  原样保留的兜底。
- 一个 crate 不用 `pub use` 重新导出别的 crate 的东西。
- 构造 op 用 `X { 必需字段, ..Default::default() }` 或者先 default 再赋值，不写超长的位置参数 `new`。

---

## 第一阶段：mlirformat 是序列化与合法性校验包

### 目标

`crates/mlirformat` 负责三件事：**读文本（parse）、写文本（print）、判断 IR 是否合法（verify）**。
它是整个序列化的合法性校验包：一段 IR 是否读得进、写得出、是否合法，都由它回答。核心是两个 trait 和一个校验入口：

```rust
pub trait Print { fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result; }
pub trait Parse: Sized { fn parse(p: &mut Parser<'_, '_>) -> R<Self>; }
impl MlirOpt { pub fn verify(&self, m: &Module<'_>) -> Result<(), Invalid>; }
```

以及实现它们所必需的 IR、值层、op 的声明（字段、trait、interface 的声明、memory effect）、`MlirOpt`（注册方言的上下文）
和插件入口。pass、改写、fold、canonicalize、降级不在 mlirformat 里，在 mlirpass。

为什么删 td：td 文件只声明了一部分内容（op 的名字、操作数/结果/region/successor 的结构、`assemblyFormat`）。其余的——
类型约束的谓词、`hasVerifier`、`hasFolder`、`hasCanonicalizer`、`custom<X>`、`hasCustomAssemblyFormat`、interface 的
方法——要么是存在 td 里的 C++ 代码字符串，要么只是一个指向 C++ 的开关。从 td 生成 Rust 的那条路只能可靠地拿到语法，
其余的只能靠字符串匹配去猜，接不进来。所以 td 不再是源头：**现有的 Rust 方言代码本身就是源头**，直接手工维护。

### 职责：parse、print、verify

| 职责 | 内容 | 现在的位置 |
|---|---|---|
| op 的声明 | `Op`、`OpSpec`、`#[mlir::op]` / `#[mlir::dialect]` 宏、各方言的 op 结构体 | `src/common.rs`、`macros/`、`src/dialects/` |
| parse / print | `Parser` / `Printer`、`custom<X>` 指令、property 的读写 | `src/parser.rs`、`src/printer.rs`、`src/directives.rs`、`src/props.rs` |
| verify | 校验入口与各项规则、ODS 约束 | `src/verifier.rs`、`src/verifier/` |
| op 的 trait、interface、memory effect | trait 总表、interface 的声明 | `src/traits.rs`、`src/traits.gen.rs`、`src/interfaces/` |
| IR | id、名字表、`Str`、编号 | `src/ir.rs`、`src/ids.rs`、`src/names.rs`、`src/text.rs`、`src/numbering.rs` |
| 值层 | 类型、属性、affine、位置、数值 | `src/values/`、`src/affine_expr.rs` |
| 上下文与插件 | `MlirOpt`、`Plugin` | `src/mliropt.rs`、`src/plugin.rs` |

合并之后的位置见下文“src 直属文件：合并成 4 个”。

### op 的 trait：分四类处理

td 里 op 的 `traits` 列表混着四类东西，处理方式各不相同。四类都留在 mlirformat，因为 verify 要用到全部四类。

| 类别 | 例子 | 由谁负责 |
|---|---|---|
| ① 不带参数的 trait | `IsTerminator`、`Pure`、`IsolatedFromAbove`、`NoTerminator`、`AttrSizedOperandSegments` | **过程宏**声明，生成 `OpTraits` |
| ② 带参数的 trait | `SingleBlockImplicitTerminator<T>`、`HasParent<A, B>`、`NVVMRequiresSM<900>` | **过程宏**声明，参数一起声明 |
| ③ `PredOpTrait` 等谓词、ODS 类型约束 | `AllTypesMatch`、`TypesMatchWith`、各种 C++ 谓词 | **Rust 结构体本身** + **verifier** |
| ④ interface | `MemoryEffectOpInterface`、`SymbolOpInterface` | interface 声明为 Rust trait，由 op 实现 |

MLIR 校验一个 op 的顺序是：ODS 约束（③）→ 每个 trait 的检查（①②，每种 trait 一段对所有 op 通用的规则，读 `OpTraits`）→
interface 自带的校验（④，规则来自各 op 自己的实现）→ op 自己的 `verify()`（③ 中结构体表达不了的部分）→ region 相关的校验。

**①② 由过程宏声明**

- 写在 op 自己的声明里：
  `#[mlir::op("scf.for", format = "...", traits(RecursiveMemoryEffects, SingleBlockImplicitTerminator = Yield))]`。
- 过程宏生成 `impl OpTraits for X`，全部用关联常量、关联类型，`#[inline]`，不生成全局表：

  ```rust
  pub trait OpTraits {
      const IS_TERMINATOR: bool = false;
      const ISOLATED_FROM_ABOVE: bool = false;
      // ……每个 ① 类 trait 一个常量，默认 false
      type ImplicitTerminator: OpTraitArg = NoOp;   // SingleBlockImplicitTerminator<T>
      type Parent: ParentSet = AnyParent;            // HasParent<A, B, ...>
      // ……每个 ② 类 trait 一个关联类型或常量，参数是 Rust 类型或数字，不是字符串
  }
  ```

- `Box<dyn Op>` 读不到关联常量，所以过程宏再在 `Op` 上生成可以动态分派的 `#[inline]` 方法，返回按值传递的
  `Copy` 位集合（`fn traits(&self) -> TraitSet`），以及各个带参数 trait 的查询方法
  （`fn implicit_terminator(&self) -> Option<TypeId>` 等）。
- 参数用 Rust 类型表达：`SingleBlockImplicitTerminator = Yield` 写错了，编译就报错，不再按名字去猜
  （现在的 `implicit_terminator()` 是猜 `"{ns}.yield"`，再给 `acc.atomic.capture` 写特判）。
- inherent 属性的列表由过程宏从 `#[attr]` 字段直接生成，不再单独维护一张按 op 名字查的表。
- 每种 ①② 类 trait 的校验规则和它的声明写在一起（`OpTraits` 旁边），对所有挂了它的 op 通用。
- 上游 op 原来挂着的 ①② 类 trait 全部迁过来，一个不漏：用脚本把 `traits.gen.rs` 里每个 op 的 ①② 项写进它自己的
  `traits(...)`，之后删掉 `traits.gen.rs`、`enum Trait`、`OpInfo`、`OpInfos`。

**③ 由 Rust 结构体本身和 verifier 负责**

- 能用结构体表达的，就用结构体表达，读文本时自然拒绝不合规的输入：
  - 操作数、结果共用一个类型变量（`#[slot(T)]`），表达 `AllTypesMatch` / `SameOperandsAndResultType`；
  - `#[dtype(el = x)]`、`#[dtype(width = x)]` 等推导规则表达 `TypesMatchWith`；
  - 属性字段的类型（`#[attr(int = "i32")]`、方言 enum）表达属性约束；
  - 操作数和结果的类型种类（现在 `ods.gen.rs` 中的 `K::Integer` 等）写成字段上的标记。
- 现在按 op 名字查的约束表 `src/verifier/ods.gen.rs`，用脚本迁到各 op 的字段标记上，然后删除这张表。
- 结构体表达不了的，写成 op 自己的校验函数，放在该方言的文件里，用 Rust 写，不从 td 抄 C++ 字符串。
  现在 `src/verifier/` 下按方言分的文件（`acc.rs`、`llvm.rs`、`spirv.rs`……）并入对应方言的文件。
- 过程宏检查声明与结构体是否一致：例如声明了 `SameOperandsAndResultType`，但字段没有共用一个类型变量，就编译报错。

**④ interface 与 memory effect**

- interface 的声明（Rust trait）留在 mlirformat；mlirpass 继续使用它们，并实现 pass 需要的方法。
  原来由 tblgen 生成的 `src/interfaces/*.gen.rs` 改为手工维护的普通源码。
- memory effect 在 td 里是声明式的（操作数上的 `MemRead` / `MemWrite`，结果上的 `MemAlloc`），所以也由过程宏声明：
  `#[mlir::op(..., effects(...))]`。由脚本从 `traits.gen.rs` 的 `effects` 迁过来，不再有按 op 名字查的 effect 表。

### 不是 MLIR 方言的：隔离出去

`glsl`（GLSL 源码方言）和 `nir`（Mesa 的 NIR 操作码）不是 MLIR 23.1.5 的方言，从 mlirformat 中移除：

- 各自成为一个独立的插件 crate（例如 `crates/mlirglsl`、`crates/mlirnir`，名字可以再定），只通过 mlirformat 的
  `Plugin` 和公开接口注册方言，与 `tests/test_dialect` 的做法相同。
- `MlirOpt::upstream()` 不再包含它们。现在用到它们的下游（mlirbytecode 6 个文件、mlirpass 11 个、mlirtarget 3 个，
  以及 `dialect.glsl` / `dialect.nir` feature）改为依赖这两个插件 crate 并显式注册。
- 没有任何下游使用的部分直接删除。

### 删除

- 命令行：`src/cli/`（`tblgen` 子命令、td 解析器 `td.rs` / `records.rs` / `interfaces.rs`）、
  `Cargo.toml` 里的 `[[bin]] mlirformat`、`tblgen` feature，以及只为它存在的依赖（`clap`、`serde_json`、
  `tikv-jemallocator`）。
- `td/`（裁剪过的 `mlir/include`）、`tblgen/`（空目录）。
- 依赖 td 或往 `src/` 里生成代码的脚本：`scripts/regen-dialects.sh`、`regen-interfaces.sh`、`traits.py`、
  `merge_dialect.py`、`directive_common.py`、`linalg_named.py`、`spirv_enums.py`、`nir_opcodes.py`。
  保留 `scripts/fixtures.py`（它调用 `mlir-opt` 生成参照文件，不读 td）。
- 按 op 名字查的表：`traits.gen.rs`（`enum Trait`、`OpInfo`、`OpInfos`、effect）、`verifier/ods.gen.rs`，
  由过程宏的声明取代。mlirbytecode 里用 `OpInfos` 查 inherent 属性的地方，改为通过 `MlirOpt` 查到已注册 op
  的过程宏生成的方法。
- 由 tblgen 生成的测试：`tests/generated/` 及 `gen-tests` feature。`tests/op_trait.rs` 改为测试过程宏生成的
  `OpTraits`。
- `examples/`（`bench.rs`）和 `sampleplugin/`：它们看起来像测试，却不在任何验收里，会误导人以为相关功能已被验证。
  插件机制由 `tests/test_dialect`（经 `Plugin` 注册的 test 方言）来验证。随之删除：根 `Cargo.toml` 中
  `exclude` 里的 `crates/mlirformat/sampleplugin`、mlirformat `Cargo.toml` 中 `exclude` 里的 `examples`、
  `CONTRIBUTING.md` 中构建 sampleplugin 的步骤；`BENCHMARK.md` 的数字都是用 `examples/bench.rs` 测的，
  删掉之后无法复现，一并删除（整体性能对比由 `scripts/bench/` 负责）。
- 其他 crate 里调用 `mlirformat tblgen` 的地方：`crates/mlirpass/scripts/spirv_tables.py` 改用
  `llvm-tblgen --dump-json`（输出逐字节相同）。

### 用脚本搬代码，不手工拼接

本阶段所有搬动现有代码的工作——合并 `src` 直属文件、把方言按 op 拆成文件、拆分 `directives.rs` / `props.rs`、把 `traits.gen.rs` 和 `ods.gen.rs`
迁到各 op 的声明上——**一律由脚本完成，不手工拼接或复制粘贴**：

- 脚本放在 `scripts/restructure/`，与它的输出在同一个提交里。
- 搬代码的提交只包含脚本的输出；之后的手工修改（修编译错误、调整 `use`）放在单独的提交里，便于审查。
- 脚本要支持 `--check <提交>`：通过 `git show <提交>:<路径>` 读取搬动之前的源码（不复制仓库，不建 worktree），在临时目录
  生成结果，与搬代码提交中的文件逐字节比较。
- 合并出来的 `src` 直属文件会很大，拆出来的 op 文件会很多（约 2700 个），这些都是正常的。

### 目录结构

```text
crates/mlirformat/
  Cargo.toml          # 无 [[bin]]，无 tblgen / gen-tests feature；每个方言一个 dialect.<name> feature
  README.md  README.zh-CN.md  CONTRIBUTING.md  LICENSE
  macros/
  scripts/fixtures.py
  src/
    lib.rs            # 只有 crate 属性、mod 声明、pub use 列表
    ir.rs             # IR 的数据，以及整个 IR 的校验
    op.rs             # op 的声明：Op、OpTraits、interface、effect，以及它们的校验规则；上下文
    parse.rs          # 读：Parser
    print.rs          # 写：Printer
    values/           # 类型、属性、affine、位置、数值
    dialects/
      mod.rs          # 按 feature 聚合各方言
      <方言>/
        mod.rs        # 聚合导出、方言声明、方言级单元测试
        <op>.rs       # 一个 op 一个文件，末尾是它的单元测试
        _types.rs  _syntax.rs   # 方言内不是 op 的东西（可选）
  tests/              # 集成测试：跨方言、上游语料、插件、feature 关闭
```

### src 直属文件：合并成 4 个

现在 `src/` 下有 17 个直属文件，零散到已经出现误用：

- `affine_expr.rs` 和 `values/affine.rs` 是两套 affine 表示，后者再从前者转换；
- `numbering.rs` 导出了自己的 `OpId` / `BlockId` / `ValueId`，与 `ids.rs` 的同名却不是同一个 id 空间，
  mlirtarget 中有 6 个文件用的是 `numbering::OpId`；
- `syntax.rs` 只有 14 行，其中 `native()` 只被要删掉的 tblgen 调用；
- `props.rs` 一半是读、一半是写。

合并后，除 `lib.rs` 外只有 4 个直属文件，按职责划分。校验不单独成文件，**每条规则跟着它约束的东西走**：

| 文件 | 内容 | 来自 |
|---|---|---|
| `ir.rs` | id、`Str`、名字表、`Ir`、`Module` / `Operation` / `Item` 等数据结构，供按位置编码的 writer 使用的稠密编号；遍历整个 IR 的校验（SSA 定义和使用、作用域、region 与 block 结构）与 `Invalid` | `ids.rs`、`text.rs`、`names.rs`、`ir.rs`、`numbering.rs`、`common.rs` 的数据部分、`verifier.rs`、`verifier/builtin.rs` |
| `op.rs` | `Print` / `Parse` / `Op` / `OpSpec` / `OpTraits`，每种 trait 的校验规则，interface 的声明与它自带的校验，effect，`MlirOpt`、`Plugin`，手写语法共用的工具函数，多个方言共用的 `custom<X>` 指令 | `common.rs` 的 trait 部分、`traits.rs`、`interfaces/`、`mliropt.rs`、`plugin.rs`、`hand.rs`、`directives.rs` 中共用的部分 |
| `parse.rs` | `Parser`，以及 property 的读取 | `parser.rs`、`props.rs` 的读一半 |
| `print.rs` | `Printer`，以及 property 的打印 | `printer.rs`、`props.rs` 的写一半 |

另外：

- 某个方言专用的东西放进该方言的目录：只被一个 op 使用的 `custom<X>` 指令（parse 和 print 成对）和 op 的校验函数
  进该 op 的文件，方言内多个 op 共用的进 `_syntax.rs`（见“方言目录的规则”）。
- `affine_expr.rs` 并入 `values/affine.rs`，只保留一套 affine 表示。
- 稠密编号的 id 改用不会与 `ids` 混淆的名字（如 `DenseOpId`），或做成 `Index` 的方法参数，不再是同名类型。
- `syntax.rs` 删除；其中的 `DynamicIndexList` 归入共用指令。
- 所有模块都是私有的（不再有 `pub mod affine_expr` / `numbering` / `syntax` / `interfaces`）。对外接口只有
  `lib.rs` 的 `pub use` 列表，下游 crate 不能绕过它去用模块里的东西。
- `ast!` / `keywords!` 这类 `macro_rules!` 从 `lib.rs` 移到使用它们的文件里。

### 方言目录的规则

每个方言一个目录，**每个 op 一个文件**：

```text
src/dialects/
  mod.rs                  # 按 feature 聚合各方言：#[cfg(feature = "dialect.scf")] mod scf; 与 pub use
  scf/
    mod.rs                # 聚合导出（mod / pub use）、方言声明（#[mlir::dialect]）、方言级单元测试
    for.rs                # scf.for：结构体、手写的 parse/print、只有它用的 custom<X>、它的校验函数
    if.rs
    yield.rs
    ...
    _types.rs             # 该方言的自定义类型、属性、enum（没有就不建）
    _syntax.rs            # 该方言内多个 op 共用的 custom<X> 指令和工具函数（没有就不建）
```

1. **op 文件**：`src/dialects/<方言>/<op>.rs`。文件名由 op 名去掉方言前缀得到：`.` 换成 `_`，驼峰换成小写下划线
   （`acc.atomic.read` → `atomic_read.rs`，`spirv.GL.FAbs` → `gl_f_abs.rs`）。是 Rust 关键字的照常用 `r#for` 作模块名，
   文件仍叫 `for.rs`。一个 op 文件里恰好有一个 `#[mlir::op]`：该 op 的结构体、`traits(...)` / `effects(...)` 声明、
   手写的 parse/print、只有它用的 `custom<X>` 指令、它的校验函数。
2. **`mod.rs` 是方言的声明处**：聚合导出（`mod` / `pub use`）、方言声明（`#[mlir::dialect]` 的那个结构体），以及
   方言级单元测试（`#[cfg(test)] mod tests`，见“测试的组织”）。测试之外不放 op、类型、函数、`impl`。
3. **不是 op 的东西**（自定义类型、属性、enum、方言内共用的指令）放在以 `_` 开头的文件里（`_types.rs`、`_syntax.rs`）。
   用 `_` 开头是因为它们不能和 op 文件撞名：上游确有叫 `pdl.types`、`irdl.attributes`、`irdl.dialect` 的 op。
4. **没有 `.gen` 后缀**，也没有"生成部分"和"手写部分"之分。不再出现 `#[path = "...gen.rs"]`。
5. **用宏批量定义的 op 也拆开**：现在有些手写方言用一个 `macro_rules!` 一次定义一族 op（例如 arith 的二元运算）。
   拆分后宏本身放在该方言的 `_syntax.rs`，每个 op 仍有自己的文件，文件里调用一次这个宏，定义这一个 op。
6. **拆分**（用脚本）：现在的 `<x>.gen.rs`、`<x>_ops.rs`、`<x>_types.rs`、`verifier/<x>.rs`、`llvm_more_ops.rs`、
   `linalg_named.gen.rs` 按 op 拆进 `dialects/<x>/`。按上面的命名规则，对 td 生成的 2497 个 op 检查过，没有两个 op
   落到同一个文件名；手写方言（arith、func、cf 等）由拆分脚本检查，撞名就报错停下。
7. `hand.rs` 不是方言，是手写 parse/print 共用的工具函数，移到 `src/op.rs`。
8. 方言共 47 个，都是 MLIR 23.1.5 的方言：acc、affine、amdgpu、arith、arm_neon、arm_sme、arm_sve、
   async、bufferization、builtin、cf、complex、emitc、func、gpu、index、irdl、linalg、llvm、math、memref、
   ml_program、mpi、nvgpu、nvvm、omp、pdl、pdl_interp、ptr、quant、rocdl、scf、shape、shard、smt、
   sparse_tensor、spirv、tensor、tosa、transform、ub、vcix、vector、wasmssa、x86、xegpu、xevm。
9. 方言的 `mod.rs` 顶部注释写清楚它对应 MLIR 23.1.5 的哪个方言；op 文件顶部注释写清楚它是否用了手写语法、为什么。
   "Generated by … do not edit" 一类的头注释删掉。

### 按方言 feature 化

学习 mlirpass 的做法（`Cargo.toml` 中的 `all-dialects` 与 `"dialect.<name>"`，`src/dialects/mod.rs` 中的
`#[cfg(feature = "dialect.<name>")]`），但两个库保持独立：

- mlirformat 每个方言一个 feature：`"dialect.<name>"`；`all-dialects` 打开全部 47 个；`default = ["std", "all-dialects"]`。
- `builtin` 不设 feature，总是编译（`builtin.module` 是每个模块的根）。
- 一个方言的代码用到另一个方言（例如 nvvm、rocdl、xevm 用到 llvm 的类型），它的 feature 就打开那个方言的 feature，
  与 mlirpass 的 `"dialect.nvgpu" = ["dialect.nvvm", ...]` 写法相同。依赖关系由实际的代码引用决定。
- 没打开的方言，其 op 不注册：读到它的 op 就报 `unregistered op`，与读到任何未知 op 一样。`MlirOpt::upstream()`
  只注册打开了的方言。
- **两个库的 feature 不互相转发**：mlirpass 的 `dialect.*` 不打开 mlirformat 的 `dialect.*`，反之亦然。下游 crate
  （mlirbytecode、mlirpass、mlirllvm、mlirtarget、根包）在依赖声明里显式写 `mlirformat` 的 `all-dialects`
  （或自己需要的方言），因为 workspace 的 `mlirformat` 依赖是 `default-features = false`。
- mlirformat 的 README 中给出 feature 表（每个 feature、默认是否打开、它打开了哪些别的方言），格式与 mlirpass README 的
  feature 表相同。

### 并行：parse 和 print 兼容 moremath 的 `Execute` / `Executor`

为了后续的并行化，读和写都要能把工作拆成 moremath 的任务交给执行器：`Execute<'t>`（一个任务，`Send + 't`，消费自身产出
`Output`）、`Executor`（运行一批任务，按任务顺序交回结果；`threads()` 报告能同时运行几个）。

- **签名**：对外的读写入口直接带执行器参数 `x: &X`（`X: moremath::Executor + Sync`），改原来的签名，不新增 `_in` 版本，
  也不保留“无执行器版 + `_in` 版”的成对 API。现在成对存在的 `parse` / `parse_in`、`parse_file` / `parse_file_in`、
  `show` / `show_in` / `print_in` 合并成各一个带执行器的版本。
- **不自带执行器**：mlirformat 的库代码中不出现 `ThreadSingle` / `ThreadMulti`（测试可以用），不建线程，不用
  `thread_local`、全局变量。要单线程时由调用方传入单线程执行器。
- **拆分成任务**：
  - 读：模块按顶层 op 切成段，每段是一个 `Execute` 任务，在各自的 IR 段里建 id（`IdVec` 按段存放，`take_seg` / `absorb`
    合并时不改 id）；跨段的名字（符号、别名）在合并后统一解析。
  - 写：每个顶层 op 的文本是一个任务，结果按顺序拼接。
  - 小于阈值（现在的 `MlirOpt::PARALLEL_BYTES` 等）的输入可以只交一个任务，但仍然经过执行器。
- **任务里用到的东西是 `Send` / `Sync`**：`MlirOpt`、方言注册表、每个 op 的 `Parse` / `Print` 实现都不依赖全局状态，
  可以在任意线程上对一个段单独运行。
- **结果与执行器无关**：无论用哪个执行器、几个线程，读出的模块打印结果逐字节相同；拒绝的输入报出的第一个错误相同
  （与 `mlir-opt` 报告的顺序一致）。
- no_std 下同样成立：`Execute` / `Executor` 在 moremath 的 `alloc` 下可用，no_std 的调用方传入单线程执行器。
- `verify` 本阶段不要求接执行器。

### 测试的组织

三层，各在各的位置：

| 层级 | 位置 | 测什么 |
|---|---|---|
| op 级单元测试 | 每个 op 文件末尾的 `#[cfg(test)] mod tests`，1 到 N 个 | 这一个 op 的所有情况 |
| 方言级单元测试 | 方言的 `mod.rs` 末尾的 `#[cfg(test)] mod tests` | 方言内的 op、类型、属性组合在一起的情况 |
| 集成测试 | `crates/mlirformat/tests/` | 跨方言、上游语料（P1-4 到 P1-7）、插件（`tests/test_dialect`）、feature 关闭 |

**用例的写法统一**，以便脚本提取：所有单元测试都用 mlirformat 提供的同一个测试宏（例如 `mlir_cases!`）书写，
每个用例是以下两种之一：

- 接受：`input`（文本），`custom`（期望的自定义形式输出），`generic`（期望的泛型形式输出）；
- 拒绝：`input`，`error`（期望的错误；与 `mlir-opt` 报错的第一行对应），并标明是 parse 阶段还是 verify 阶段拒绝。

**期望输出来自 `mlir-opt`**（总则第 1 条）：期望文本不许由本项目的代码生成后抄进去。`scripts/accept/unit_ref.py`
提取全部用例，交给 `mlir-opt` 23.1.5 运行，确认接受的用例输出与 `custom` / `generic` 逐字节相同，拒绝的用例 `mlir-opt`
也拒绝、阶段相同。

**op 级：覆盖单个 op 的所有情况**。“所有情况”由 op 的声明决定，逐项都要有用例覆盖：

- 声明里的每个可变部分：可选操作数、可选结果、可选属性各自出现和不出现；variadic 组取 0 个、1 个、多个；
  `VariadicOfVariadic` 的内层组也一样；unit 属性有和没有；有默认值的属性取默认值（打印时省略）和取非默认值；
  enum 属性的每一个取值；可选 region、可选 successor 出现和不出现。
- 格式里的每个分支：`assemblyFormat` 的每个可选组（`(...)?`）走和不走；每个 `custom<X>` 指令的每个分支；
  类型推导规则（`#[dtype(...)]`）被用到的每一种写法。
- 自定义形式和泛型形式都要有。
- 拒绝：结构体能拒绝的（操作数个数、类型种类、共用类型变量不一致、属性类型错误）每种至少一个；op 的校验函数中
  每一个返回错误的分支至少一个；①② 类 trait 规则中适用于这个 op 的（例如 `HasParent`、隐式 terminator）每条至少一个。
- 只有一种形式、没有任何可变部分的 op，至少有一个接受用例和一个拒绝用例。

**方言级：足够复杂**。`mod.rs` 中的用例要把方言的东西组合起来，至少覆盖：

- 方言的每个 op 至少出现一次，并且出现在组合里（作为别的 op 的操作数来源或使用者，而不只是孤立的一行）；
- `_types.rs` 中每个类型、属性、enum 的每种写法，包括它们作为别名（`!alias` / `#alias`）出现；
- 嵌套：方言里有 region 的 op 嵌套使用（region 里再有 region），多个 block 与 block 参数，有 successor 的 op 跳转；
- 名字和作用域：同名值在不同 region 中，`IsolatedFromAbove` 的 op 内引用外部值被拒绝；
- 方言级的 trait 规则：terminator 缺失或位置不对、`HasParent` 不满足、隐式 terminator 的省略与补回；
- 自定义形式和泛型形式都要有，并且读自己打印出来的文本得到相同结果。

**集成测试**放在 `crates/mlirformat/tests/`：多个方言混合的模块、上游语料（P1-4 到 P1-7）、经 `Plugin` 注册的
`tests/test_dialect`、关掉某个方言 feature 后的行为。test 方言只在 `tests/` 里，不进 `src`。

### 验收

验收脚本：`scripts/accept/p1.sh`（本阶段要写出来）。下面每一项对应脚本里的一步。

**P1-1 结构**（文件系统检查）

- `crates/mlirformat/` 下不存在 `td/`、`tblgen/`、`src/cli/`、`src/interfaces/`、`src/verifier/`、
  `tests/generated/`、`examples/`、`sampleplugin/`、`BENCHMARK.md`；仓库中不再有指向它们的引用。
- `crates/mlirformat/` 下没有任何 `*.gen.rs`；`src/dialects/` 下没有 `<方言>_ops.rs`、`<方言>_types.rs` 这类旧文件
  （方言目录内以 `_` 开头的 `_types.rs` 不算）。
- `src/dialects/` 下恰好是 `mod.rs` 加上面列出的 47 个方言目录，不多也不少；mlirformat 中不出现 `glsl`、`nir` 方言。
- 每个方言目录中，op 与文件一一对应：方言注册的每个 op（`MlirOpt` 列出的 op 名），按命名规则恰好对应一个文件；
  除 `mod.rs` 和 `_` 开头的文件外，每个文件恰好定义一个 op（直接写 `#[mlir::op]`，或调用一次 `_syntax.rs` 中的宏）。
- 方言的 `mod.rs` 中，`#[cfg(test)] mod tests` 之外只有 `mod`、`pub use` 和 `#[mlir::dialect]` 的声明，没有 `fn`、`impl`、`#[mlir::op]`；
  `_` 开头的文件中，`#[mlir::op]` 只能出现在 `macro_rules!` 的宏体里。
- `src/` 下的直属 `.rs` 文件恰好是 `lib.rs`、`ir.rs`、`op.rs`、`parse.rs`、`print.rs`；直属目录恰好是
  `values/`、`dialects/`。
- `lib.rs` 中没有 `pub mod`，也没有 `macro_rules!`；下游 crate 和测试中不出现 `mlirformat::<模块名>::` 形式的路径。
- crate 的公开类型中没有重名（例如不能同时有 `ids` 的 `OpId` 和 `numbering` 的 `OpId`）；affine 只有一套类型。
- 整个 crate 的源码和脚本里不出现 `tblgen`、`dump-json`、`#[path =`。
- `crates/mlirformat/Cargo.toml` 中没有 `[[bin]]`，也没有 `clap`、`serde_json`、`tikv-jemallocator`
  这几个依赖。

**P1-2 声明都在 op 上，没有按名字查的表**

- 不再有 `enum Trait`、`OpInfo`、`OpInfos`，也没有按 op 名字查 trait、inherent 属性、effect、ODS 约束的表
  （`ods::C::of_op`、`ods::K::of_op` 之类）；`implicit_terminator` 之类的代码中不出现按 op 名字或命名空间拼字符串的特判。
- 每个 op 的 ①② 类 trait 由 `traits(...)` 声明、effect 由 `effects(...)` 声明，经过程宏生成；inherent 属性由过程宏
  从 `#[attr]` 字段生成。
- 迁移前后逐项对照：迁移前 `traits.gen.rs` 中每个 op 的 ①② 项与 effect、`ods.gen.rs` 中每个 op 的约束，与迁移后
  该 op 生成的结果逐项相同。由迁移脚本一次性比对，结果写进"第一阶段记录"。
- 过程宏的一致性检查有对应的编译失败测试（例如声明了 `SameOperandsAndResultType` 但字段没有共用类型变量）。

**P1-3 搬代码可复现**

- `scripts/restructure/` 中每个脚本的 `--check <搬动之前的提交>` 通过：重新生成的结果与搬代码提交中的文件逐字节相同。

**P1-4 泛型形式逐字节一致**（全量）

对 `tests/corpus/generic/` 的每个文件的每个 chunk（按 `// -----` 切分）：mlirformat 读进来，再以泛型形式打印，
**结果必须与该 chunk 的原文逐字节相同**（原文就是 `mlir-opt --mlir-print-op-generic` 的输出）。

**P1-5 自定义形式逐字节一致**（全量）

对 `tests/corpus/upstream/` 的每个文件中、未出现在 `tests/fixtures/rejected/` 里的每个 chunk：

- 读进来，以默认（自定义）形式打印，结果与 `tests/fixtures/custom/` 中对应的 chunk 逐字节相同；
- 读进来，以泛型形式打印，结果与 `tests/corpus/generic/` 中对应的 chunk 逐字节相同；
- 把自己打印的自定义形式再读一遍、再打印一遍，结果不变（不动点）；
- `MlirOpt::verify` 接受它（`mlir-opt` 接受的，这里也必须接受）。

**P1-6 拒绝该拒绝的**

- `tests/fixtures/rejected/` 中标为 `parse` 的每一个 chunk（`mlir-opt` 加上
  `--mlir-very-unsafe-disable-verifier-on-parsing` 仍然读不进去的），mlirformat 的 `parse` 必须返回错误。
- 标为 `verify` 的 chunk：parse 或 `verify` 至少一个返回错误的条数，不得低于本阶段开始时的基线（基线写进
  "第一阶段记录"）。本阶段只整理校验，不要求补全；但整理不许让已经拒绝的变成接受。

**P1-7 未注册 op 的显式清单**

参照文件是用 `--allow-unregistered-dialect` 生成的，其中有些 chunk 含有不属于任何上游方言的 op
（`"foo.bar"`、test 方言的 op）。这些 chunk 列在 `crates/mlirformat/tests/fixtures/excluded.txt`
（文件、chunk 序号、op 名），P1-4 到 P1-6 跳过的只能是清单里的条目。测试中不许再出现"报错信息是
`unregistered op` 就算通过"这类分支。验收报告给出清单条数。

**P1-8 构建、feature 与 no_std**

- `cargo check -p mlirformat --all-targets` 与 `cargo clippy -p mlirformat --all-targets` 零警告。
- 每个方言单独打开都能构建且零警告：对 47 个方言逐个运行
  `cargo check -p mlirformat --no-default-features --features std,dialect.<name>`；只开 `std`（只有 builtin）也能构建。
- 关掉某个方言后，读到它的 op 报 `unregistered op`（每个方言一个测试用例）。
- mlirformat 的 `Cargo.toml` 中不出现 `mlirpass`；mlirpass 的 feature 中不出现 `mlirformat/dialect.`。
- `cargo build -p mlirformat --no-default-features`（`tests/nostd`）通过。
- glsl、nir 两个插件 crate 各自构建通过，并有测试证明经 `Plugin` 注册后能读写它们的方言。

**P1-9 下游不回退**

- `cargo check --workspace --all-targets` 零错误、零警告。
- 记录本阶段开始时的基线：`cargo test --release -p mlirtarget --test passes` 的分组统计，以及
  `cargo test -p mlirllvm --features all-targets --test machine_code` 的结果。阶段结束时 exact 数不低于基线，
  machine_code 全部通过。基线数字写进"第一阶段记录"。

**P1-10 op 级单元测试**

- 每个 op 文件都有 `#[cfg(test)] mod tests`，至少一个用例。
- 声明覆盖检查：一个测试程序从每个 op 的 `OpSpec`（字段、可选组、variadic 组、enum、`custom<X>`）列出该 op 的情况清单，
  把这个 op 文件里的每个接受用例读进来，看它命中了清单的哪些项（哪些字段有值、variadic 组的长度、enum 取值、走了哪个可选组）；
  清单的每一项都必须被命中。拒绝用例按上文要求逐项核对。未命中的项逐个列出，条数为 0 才算通过。
- 行覆盖：op 文件中手写的代码（parse/print、指令、校验函数）被测试执行到的行达到 100%（`cargo llvm-cov`，按文件统计）。

**P1-11 方言级单元测试**

- 每个方言的 `mod.rs` 有 `#[cfg(test)] mod tests`，满足上文“方言级”的每一条：脚本检查方言的每个 op、`_types.rs` 中的每个
  类型和属性都在 `mod.rs` 的用例中出现，且至少有一个用例包含嵌套 region、多个 block 和别名。
- `_types.rs`、`_syntax.rs` 中的代码行覆盖达到 100%。

**P1-12 单元测试的期望来自 mlir-opt**

- `scripts/accept/unit_ref.py` 对全部单元测试用例通过：接受的用例 `mlir-opt` 23.1.5 的输出与期望逐字节相同，
  拒绝的用例 `mlir-opt` 也在同一阶段拒绝。
- 需要可用的 `mlir-opt` 23.1.5（本机目前没有；需在 docker 镜像中或本机构建）。

**P1-13 兼容 `Execute` / `Executor`**

- 接口检查：mlirformat 的公开函数中没有 `_in` 结尾的读写变体；对外的读写入口都有 `X: moremath::Executor + Sync` 参数；
  `src/` 中不出现 `ThreadSingle`、`ThreadMulti`、`thread_local`、`std::thread`。
- 结果与执行器无关：对 P1-4、P1-5 的全部语料，分别用 `ThreadSingle` 和 `ThreadMulti`（1、2、4、16 个线程）读写，输出逐字节相同；
  P1-6 中被拒绝的 chunk，报出的第一个错误相同。
- 确实拆成了任务：测试用一个记录调用的执行器，读、写一个含多个顶层 op 且超过阈值的模块时，`execute` 收到的任务数大于 1。
- no_std：`tests/nostd` 中用单线程执行器读写一个模块。
- 下游（mlirbytecode、mlirpass、mlirllvm、mlirtarget）改为新签名后，P1-9 仍然通过。

### 不在本阶段范围

- 补全校验（让所有 `mlir-opt` 校验拒绝的 chunk 都被拒绝）：本阶段只把校验整理到 op 上，不补全。
- 把校验接到 mlirpass 的读取和 pass 之后：实测目前 `Body::parse` 和 CLI 都不调用 `MlirOpt::verify`，
  这留给后续阶段。
- fold、canonicalize、pass、降级：属于 mlirpass。
- 解析和打印的性能（本阶段只要求结构上能并行并且确实拆成任务，见 P1-13；不比较快慢）。

### 第一阶段记录

（基线数字、迁移对照结果、验收结果、排除清单条数，在本阶段过程中填写。）

---

## 第二阶段及以后

待第一阶段验收通过后再写。
