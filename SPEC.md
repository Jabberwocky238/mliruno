# mliruno SPEC

本文件规定 mliruno 每个阶段的**目标**和**验收方法**。一个阶段只有在验收脚本全部通过后才算完成；
没有写进验收的东西不算承诺，写进了验收的东西不能靠"大致通过"交差。

当前写了四个阶段：第一阶段 mlirformat（解析、打印、校验）；第二阶段 mlirpass（变换）；第三阶段 mlirllvm（LLVM IR 到机器码）与
mlirtarget（导出），两条线互相独立，并删除 mlirbytecode；第四阶段新增 mlircontext（`SSA` 与 op 集合），把分散在 mlirformat、
mlirpass 中的 IR 表示和注册表收成一份，并去掉动态派发。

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

### crate 之间的依赖：用版本号，不用 workspace

为了让各 crate 能各自迭代、互不打断，crate 之间的依赖一律写**发布的版本号**，从 crates.io 取：

```toml
# crates/mlirpass/Cargo.toml
mlirformat = { version = "=0.13.0", default-features = false, features = ["std", "all-dialects"] }
```

- 版本号写成精确版本（`=0.13.0`）：下游用的是哪个版本，由下游自己决定，上游发布新版本不会自动改变下游。
- 不写 `xxx.workspace = true`，也不写 `path = "../xxx"`。根 `Cargo.toml` 的 `[workspace.dependencies]` 中不再列出本仓库的 crate；
  各 crate 的 `version`、`edition`、`license` 写在自己的 `Cargo.toml` 中，不用 `*.workspace = true`。
- 例外 1：一个 crate 和它自己的过程宏子 crate（`mlirformat` ↔ `mlirformat-macros`、`mlirpass` ↔ `mlirpass-macros`、
  `moremath` ↔ `moremath-macros`）一起发布，用 `path` 加精确版本（`version = "=0.13.0"`），
  由主包重导出（用户 2026-12-04：每个 crate 有自己的宏子 crate，不把全部宏聚到一个包里；曾经建过的 `crates/macros`
  （`mliruno-macros`）已删除）。
  - **引用宏只经主包**（用户 2026-12-04）：使用方的 `Cargo.toml`（含 dev-dependencies）只依赖主包，不写 `*-macros`；代码里
    只写 `mlirformat::mlir::op`、`mlirformat::mlir::dialect`、`moremath::bit!` 这样的主包路径，不出现 `*_macros::` 路径或
    `use *_macros`，唯一例外是主包自己 `lib.rs` 里重导出它的那一行 `pub use`；宏生成的代码里的路径也写主包的
    （`::mlircontext::...`）。
  - 验收脚本检查：除各主包 `lib.rs` 的那一行重导出和主包对自己宏子 crate 的依赖外，任何 `Cargo.toml` 与 `.rs` 文件都不引用
    `*-macros` / `*_macros`。
- 例外 2：不发布的 crate 只有根目录的 `fuzz/`（模糊测试），它依赖哪个版本由它自己决定，可以用 `path` 指向本地的 crate。
- 一个 crate 改了对外接口，先发布新版本；下游 crate 升级依赖的版本号是一次单独的修改，在那次修改里适配。
- 因此各阶段的“下游不回退”指：下游 crate **升级到本阶段发布的新版本之后**，它的验收仍然通过；本阶段进行中，下游继续用旧版本，
  不受影响。
- 验收脚本检查：除上述例外，所有 `Cargo.toml` 中不出现指向本仓库 crate 的 `path =` 和 `workspace = true`。

**版本号只前进小版本**：本 SPEC 涉及的全部修改（各个阶段），每个 crate 只允许前进第三位（`x.y.Z`），第一、二位不变。
起点（写 SPEC 时各 crate 的版本）：

| crate | 起点版本 | 允许的范围 |
|---|---|---|
| mliruno（根包） | 0.1.0 | 0.1.x |
| moremath / moremath-macros | 0.2.3 | 0.2.x |
| mlirformat / mlirformat-macros | 0.13.0 | 0.13.x |
| mlirpass | 0.16.0 | 0.16.x |
| mlirpass-macros | 0.6.0 | 0.6.x |
| mlirllvm | 0.1.0 | 0.1.x |
| mlirtarget | 0.1.0 | 0.1.x |
| mlircontext（第四阶段新增，没有宏子 crate） | 0.1.0（首次发布） | 0.1.x |

对 `0.y.z` 的 crate，按 Cargo 的语义第三位的前进本应是兼容修改，而这里的修改大多不兼容；正因如此，下游必须用精确版本（`=0.13.1`），
升级由下游显式完成。验收脚本检查每个 crate 的版本与上表的起点相比只有第三位变大。

### 一直有效的工程规则

- 不创建 git worktree，也不把仓库复制到别的目录；所有修改都在当前工作目录里进行。
- 不用全局变量（`static` 项），尽量不用 `'static`。
- 不接受未注册的 op：没有 `allowUnknownOperations` / `allow-unregistered-dialect` 模式，也没有把未知文本
  原样保留的兜底。
- 一个 crate 不用 `pub use` 重新导出别的 crate 的东西。
- **不增加新的 crate**：各阶段只在现有 crate（moremath、mlirformat、mlirpass、mlirllvm、mlirtarget、根包 `mliruno`，以及根目录的
  `fuzz/`）之内移动、合并、删除代码。唯一的例外是第四阶段新增的 **mlircontext**（用户 2026-12-04 同意）。
- **`tests/` 里没有 crate**：根目录和各 crate 的 `tests/` 下只有测试文件（`*.rs` 及其子模块目录）和数据（语料、fixture），
  不出现 `Cargo.toml`，也不作为 workspace 成员。测试要用的方言、插件、工具代码写成测试文件的模块（`mod test_dialect;`），
  放在用它的那个 crate 的 `tests/` 下。现有的 `tests/test_dialect`、`tests/test_passes`、`crates/mlirformat/tests/nostd`
  三个 crate 按此改写，见下文“测试目录”。
- **根目录的分工**：`tests/` 是集成测试（根包 `mliruno` 的 `[[test]]`，用到多个 crate 的测试）；`fuzz/` 是模糊测试
  （随机生成合法 IR 与 `mlir-opt` 对拍，现在的 `crates/mlirpass/fuzz/` 搬来）；`benches/` 是性能测量。各 crate 中不再有
  `fuzz/`、`benches/`。
- 构造 op 用 `X { 必需字段, ..Default::default() }` 或者先 default 再赋值，不写超长的位置参数 `new`。
- **不用动态派发和反射**（用户 2026-12-04；不含 mlirllvm，它不依赖 MLIR，不在此列）：不用 `dyn Op` 这类 trait object 来存放或分派 op，不用 `TypeId`、`Any`、downcast，
  也不用按类型查的注册表。op 集合是 enum，interface 在 enum 这一层用生成的 `match` 派发（见第四阶段）。按名字运行时选择的
  只有 pass 管线（`--pass-pipeline`），用函数指针表。
- **插件只做静态组合**：不支持在运行时加载插件库（dlopen）。外部方言由使用方写自己的 op 集合 enum 包住上游的，编译进去。

### 测试目录

| 位置 | 内容 |
|---|---|
| `crates/<crate>/tests/` | 这个 crate 自己的集成测试，只用这个 crate 的公开接口 |
| `mliruno/tests/` | 跨 crate 的集成测试（根包的 `[[test]]`） |
| `mliruno/fuzz/` | 模糊测试；唯一一个不发布的 crate，独立 workspace |

现有 crate 的改写：

- `tests/test_dialect`（test 方言的 op、类型、属性与 `mlirformat::Plugin`）→ `crates/mlirformat/tests/test_dialect/`，作为
  mlirformat 集成测试的模块；它自己的测试（`main.rs`）成为 `crates/mlirformat/tests/test_dialect.rs`。插件机制仍然在进程内
  经 `Plugin` 注册来验证，只用 mlirformat 的公开接口。
- `tests/test_passes`（test 方言在 mlirpass 一侧的 interface、ConvertToEmitC 类型与 `mlirpass::Plugin`）→
  `crates/mlirpass/tests/test_dialect/`，作为 mlirpass 集成测试的模块。mlirpass 依赖的是发布版的 mlirformat，不能用
  `crates/mlirformat/tests/` 里的那份，所以它需要的 test 方言 mlirformat 一侧也放在这里（见第二阶段“待确认”）。
- 用到 test 方言的 pass 参照用例（现在 mlirtarget 的 `tests/passes.rs`）只用 mlirpass 的 pass，放在 `crates/mlirpass/tests/`。
- `crates/mlirformat/tests/nostd`（no_std 构建）→ 不再是 crate：no_std 构建用
  `cargo build -p mlirformat --no-default-features --target <无 std 的目标>` 检查；用单线程执行器读写一个模块的测试写成
  `crates/mlirformat/tests/nostd.rs`，以 `--no-default-features` 运行。
- 根 `Cargo.toml` 的 workspace 成员、`exclude` 和 dev-dependencies 中去掉这三个 crate；`crates/mlirpass/fuzz` 的 `exclude`
  随 fuzz 搬走改为 `fuzz`。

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
  op 自己的校验函数以 `impl VerifyOp` 写在该 op 的文件里，见下文“校验的分层”。
- 过程宏检查声明与结构体是否一致：例如声明了 `SameOperandsAndResultType`，但字段没有共用一个类型变量，就编译报错。

**④ interface 与 memory effect**

> **第四阶段取代说明（2026-12-04）**：下文的 `as_interface`、`Option<&dyn 该 interface>`、`cast::<dyn ..>`、以 `OpInterface` 为超
> trait，以及“校验的分层”中 `&dyn Op` 再 downcast 的写法，都属于动态派发，第四阶段改为 op 集合 enum 加生成的 `match`。
> 本阶段已经完成的部分不必返工，迁移在第四阶段第 2 步统一做；本阶段尚未开始的部分，直接按第四阶段的写法做。
> “实现放在哪里”的分工（op“是什么”在 mlirformat）不变。

- **目录**：`src/interfaces/`，原来由 tblgen 生成的 `*.gen.rs` 改为手工维护的普通源码。
  - `mod.rs`：基类 trait `OpInterface` 与它的核心方法 `as_interface`，以及各 interface 共用的东西（interface 的类型键、
    按类型取 interface 的泛型包装）。不放任何具体的 interface。
  - 其余每个文件恰好一个 interface：trait 声明、默认方法、它自带的校验（td 中的 `let verify`）。文件名是 interface 名的
    蛇形（`BranchOpInterface` → `branch_op_interface.rs`）。
- **`OpInterface` 是基类 trait**：每个 interface 都以它为超 trait（`trait BranchOpInterface<'a>: OpInterface<'a>`）。
  - 核心方法 `as_interface`：把一个 op 看成某个 interface，返回 `Option<&dyn 该 interface>`。它可以在 `&dyn Op` 上动态分派，
    按 interface 的类型选择，不按名字字符串，不经过全局表，也不经过按 `(op, interface)` 查的注册表。签名由实现决定，
    对外再提供 `cast::<dyn BranchOpInterface>(op)` 一类的泛型包装。
  - **默认返回 `None`**：每个 op 都实现 `OpInterface`（过程宏自动生成；手写的 op 也可以手写），不覆盖 `as_interface` 时
    对任何 interface 都是 `None`。新增一个 interface（包括下游 crate、插件以 `OpInterface` 为超 trait 定义的）时，
    没有实现它的 op 自动得到 `None`，不需要逐个 op 修改。因此不能再有 `impl<T: Op> OpInterface for T` 这样的
    blanket impl（它让 op 无法覆盖 `as_interface`）。
  - **op 实现 interface 有两种方式，等价，任选**：在 `#[mlir::op(..., interfaces(BranchOpInterface, ...))]` 中声明，
    由过程宏生成 `as_interface` 的对应分支（方法本身仍手写在 op 文件里，声明了却没写 `impl` 就编译报错）；或者在 op
    文件里手写 `OpInterface` 的 `impl`，自己覆盖 `as_interface`。
- **实现放在哪里：op“是什么”在 mlirformat，对 op“做什么”在 mlirpass**
  - 描述这个 op 自身的方法——只读 op 自己的数据、回答一个事实，例如 `getSuccessorOperands`、`getSuccessorRegions`、
    `inferReturnTypes`、`getLoopRegions`、`getCallableForCallee`、符号名与可见性、memory effect——全部在 mlirformat
    实现，写在该 op 的文件里。mlirformat 自己的 verify 很可能就要用到它们：interface 自带的校验调用的正是这些方法。
  - 一旦涉及 pass 过程——改写 IR、需要 builder / rewriter、fold、canonicalization、bufferize、inline 的改写、
    tiling、降级——尽可能不在 mlirformat 实现，放在 mlirpass。只有跨 crate 做不到时才放进 mlirformat，并在该方法上
    注释说明是哪一个跨 crate 的问题。
- memory effect 在 td 里是声明式的（操作数上的 `MemRead` / `MemWrite`，结果上的 `MemAlloc`），所以也由过程宏声明：
  `#[mlir::op(..., effects(...))]`。由脚本从 `traits.gen.rs` 的 `effects` 迁过来，不再有按 op 名字查的 effect 表。

### 校验的分层：谁负责什么

原则仍是“每条规则跟着它约束的东西走”：mlirformat 回答 IR 合法与否，规则分散在被约束的东西身上，
`MlirOpt::verify` 只是入口，按 MLIR 的顺序把它们串起来（ODS 约束 → trait → interface → op 自己 → region）。
校验不单独成目录。

| 层 | 负责方 | 位置 | 校验什么 |
|---|---|---|---|
| IR | IR 本身 | `ir.rs` | 遍历整个 IR；SSA 定义和使用、作用域、`IsolatedFromAbove`、region 与 block 结构、终止符位置 |
| ③ ODS 约束 | op 结构体 | 字段标记，由过程宏生成到 `OpSpec` | 类型共用、dtype、属性类型、类型种类；能在 parse 时拒绝的就在 parse 时拒绝 |
| ①② trait | 每种 trait | `op.rs`，`OpTraits` 旁边 | 一段对所有挂了它的 op 通用的规则 |
| ④ interface | 每个 interface | `interfaces/<x>.rs` | interface 自带的校验，调用各 op 自己的 interface 实现 |
| op 自己 | 类型化 op 结构体 | `dialects/<d>/<op>.rs`，`impl VerifyOp` | 结构体和 trait 都表达不了的、这个 op 独有的规则 |
| 方言 | 方言 | 方言结构体的 `impl VerifyDialect`，方言目录内 | 本方言的类型、属性；`dense<..>` 的元素能否属于本方言的元素类型 |
| 跨方言 | `VerifyGroup` | 被约束一方的方言目录，`_groups.rs` | 点名了另一个方言的规则；依赖的方言都注册了才生效 |

**校验 trait：按被校验的东西分开，`VerifyOp`、`VerifyDialect`**

- 属于校验的东西都进校验 trait，不按“现在在哪里实现”决定位置。不同的东西校验的内容不同，所以分成几个 trait，
  各自只有自己用得到的方法，没有给别人准备的空默认方法：

  ```rust
  /// op 自己的校验（MLIR 的 hasVerifier / hasRegionVerifier）
  pub trait VerifyOp {
      /// 进 region 之前（MLIR 的 verify()）
      fn verify(&self, cx: &VerifyCx<'_, '_>) -> Result<(), Invalid> { Ok(()) }
      /// 子 op 都校验完之后（MLIR 的 verifyRegions()）
      fn verify_regions(&self, cx: &VerifyCx<'_, '_>) -> Result<(), Invalid> { Ok(()) }
  }

  /// 方言的校验：本方言的类型和属性
  pub trait VerifyDialect {
      fn verify_type(&self, cx: &VerifyCx<'_, '_>, t: &Type<'_>) -> Result<(), Invalid> { Ok(()) }
      fn verify_attr(&self, cx: &VerifyCx<'_, '_>, a: &Attribute<'_>) -> Result<(), Invalid> { Ok(()) }
      /// `a` 能否是本方言元素类型 `elem` 的 `dense<..>` 元素（`None`：不知道）
      fn dense_element(&self, elem: &Type<'_>, a: &Attribute<'_>) -> Option<bool> { None }
  }
  ```

- 命名统一为 `Verify` + 被校验的东西（`VerifyOp`、`VerifyDialect`），以后再有别的被校验对象照此命名。
  现在 `ir.rs` 中遍历 IR 节点用的 `pub trait Verify<'x>` 改为私有并改名，不与这一族混淆。
- trait（①②）和 interface（④）的规则不需要新 trait：前者是写在 `OpTraits` 旁边的通用函数，后者是各 interface
  trait 自己的方法。
- **`VerifyOp`**：声明方式与 interface 相同，`#[mlir::op(..., verifier)]`，过程宏在 `Op` 上生成可以动态分派的方法，
  转发到 `VerifyOp`；声明了 `verifier` 却没写 `impl VerifyOp` 就编译报错。没有声明的 op，宏生成的方法直接返回
  `Ok(())`。（`Op` 是由宏写出 impl 的 `unsafe trait`，手写代码无法覆盖它的方法，所以 op 的校验必须是单独的 trait。）
  `impl VerifyOp` 的 `self` 是类型化 op（`func::Call`），直接读字段，不经过 `prop(op, "callee")` 之类按名字取属性。
- **`VerifyDialect`**：是 `Dialect` 的超 trait，`MlirOpt::load` 注册方言时一并注册它的校验，不再有第二次注册。
  删除 `DialectRules`、`MlirOpt::rules`、`MlirOpt::dialect_rules`；`DialectRules::namespace` 由 `Dialect::namespace` 代替；
  builtin 的校验（现在的 `Builtin`）同样实现 `VerifyDialect`。
- 校验上下文 `VerifyCx` 提供：外层 op 链、值的定义 op、最近符号表中的符号查找、IR 的 region 与 block。
  这些就是现在 `Verifier` 上 `parents()`、`producer()`、`nearest_symbol()`、`ir()` 提供的东西。
- 校验入口拿到的是 `Operation`，要经过 `build` 得到 `Box<dyn Op>` 再分派。`build` 现在会取走 `Operation` 的所有权：
  实现时在“每次校验克隆一份”和“给 `Op` 加借用版的构造”之间二选一，结论写进“第一阶段记录”。

**`DialectRules` 中各项的去向**

| 现在 | 去向 |
|---|---|
| `namespace` | `Dialect::namespace` |
| `ty`、`attr`、`dense_element` | 方言的 `impl VerifyDialect`（`verify_type`、`verify_attr`、`dense_element`） |
| `op`（各方言 `_verify.rs` 中按 op 名字字符串分派的大 match，`"func.call" => …`） | 逐个分支用脚本迁到对应 op 文件的 `impl VerifyOp`；方言内多个 op 共用的校验辅助函数放 `_syntax.rs` 或 `_types.rs`，不再保留 `_verify.rs` |
| `attr_constraints`、`value_kinds` | 删除。它们只为 test 方言的 `infos.gen.rs`（按 op 名字查的 `static` 表 `infos::OPS`、`infos::KINDS`）服务，与 `OpSpec` 的 `ods`、`operand_kinds` / `result_kinds` 重复。test 方言的 op 本来就由 `#[mlir::op]` 声明，改为在各自的 `#[mlir::op(.., ods(..), kinds(..))]` 中声明，然后删除 `infos.gen.rs` |

**只有 test 方言在用的接口是错误的架构**

test 方言是用来检验插件体系的：插件能做的事，上游方言用什么机制，它就用什么机制。mlirformat 的公开接口如果只有
test 方言在调用，说明它是给 test 方言开的后门，后门会掩盖插件体系的缺口。遇到这种接口一律删除，并让 test 方言改走
正式的路径；正式路径做不到的，补正式路径，而不是保留后门。

**跨方言：`VerifyGroup` 结构体**

`VerifyOp` 只看一个 op，`VerifyDialect` 只看一个方言自己的类型和属性；规则一旦要同时认识两个方言（`gpu.module`
上的 `#nvvm.target` 决定其中 nvvm op 能否使用，`NVVMRequiresSM`），就不属于其中任何一方，由 `VerifyGroup` 负责。

- `VerifyGroup` 是一个结构体，不是 trait：一组跨方言的规则，加上它的依赖。

  ```rust
  pub struct VerifyGroup {
      /// 诊断里用的名字（"nvvm-target"）
      name: String,
      /// 依赖的方言，按方言类型记录（`TypeId`）
      dependencies: Vec<TypeId>,
      /// 依赖方言的每个 op 校验完自己（`VerifyOp::verify`）之后调用
      verify_op: fn(&VerifyCx<'_, '_>, &dyn Op<'_>) -> Result<(), Invalid>,
      /// 同上，在 `VerifyOp::verify_regions` 之后调用
      verify_regions: fn(&VerifyCx<'_, '_>, &dyn Op<'_>) -> Result<(), Invalid>,
  }

  // 依赖按方言类型声明，不写方言名字符串
  VerifyGroup::new("nvvm-target")
      .depends::<GpuDialect>()
      .depends::<NvvmDialect>()
      .verify_op(nvvm_target)
  ```

  字段的具体形态由实现确定，但必须有“依赖”和“规则”两部分；规则拿到的是类型化 op（`&dyn Op`，再 downcast），不是 `Operation`。
- **依赖按方言类型声明**：`depends::<D: Dialect>()`，不用方言名字符串，也不用 `&'static` 的名字表。写错方言类型编译就报错；
  方言的 feature 没打开时它的类型不存在，组不加 `cfg` 就编译不过，编译条件因此不会漏写。
  `MlirOpt::load` 注册方言时记下它的类型（`load` 本来就是泛型，拿得到 `TypeId::of::<D>()`），用来判断依赖是否齐全。
- **生效条件就是依赖**：`MlirOpt` 中依赖的方言没有全部注册，这一组整个不执行；全部注册了才执行。
  所以跨方言规则不会因为少开一个方言而误报，插件方言也能和上游方言组成一组。
- **编译条件同样来自依赖**：上游的组只在依赖方言的 feature 全部打开时编译
  （`#[cfg(all(feature = "dialect.gpu", feature = "dialect.nvvm"))]`），与降级 pass 按源、目标两个方言的 feature 编译的规则一致。
- **注册**：`MlirOpt` 持有已注册的组（`MlirOpt::verify_group(g)`），不用全局表。上游的组在 `MlirOpt::upstream()` 中注册；
  插件在 `Plugin::register` 中注册自己的组。
- **位置**：组跟着被约束的一方走，写在被约束的 op 所在方言的目录里，文件名 `_groups.rs`（nvvm op 受 `gpu.module` 约束，
  就写在 `dialects/nvvm/_groups.rs`）。
- **哪些不需要组**：经过 interface 的跨方言关系（`func.call` 引用 `llvm.func`，由 CallOpInterface / FunctionOpInterface /
  SymbolUserOpInterface 自带的校验负责）不点名具体方言，归 ④；只读本方言属性的规则（`spirv.GroupNonUniformBroadcast`
  在外层 op 上找 `spirv.target_env`）归该 op 的 `VerifyOp`。规则里点名了另一个方言的 op、类型或属性，才放进组。
- **本阶段的范围**：本阶段实现 `VerifyGroup` 机制本身，并用 test 方言经插件注册一个组来检验（依赖不全时不执行、
  依赖齐全时执行、能拒绝违规的输入）。上游具体的组（如 `NVVMRequiresSM`）属于补全校验，不在本阶段。

现在已经声明、但没有规则的 trait（`HasAncestor`、`AtMostOneChildOf`、`NVVMRequiresSM`）属于补全校验，不在本阶段。

### 不是 MLIR 方言的：直接删除

`glsl`（GLSL 源码方言）和 `nir`（Mesa 的 NIR 操作码）不是 MLIR 23.1.5 的方言，**直接删除，不保留，也不隔离成别的 crate**：

- mlirformat 中的 `glsl`、`nir` 方言（`src/dialects/glsl.rs`、`nir.gen.rs`）及生成它们的 `scripts/nir_opcodes.py`。
- 下游所有用到它们的代码一起删除：mlirbytecode（6 个文件，含 `types/glsl/`）、mlirpass（11 个文件：`convert-glsl-to-spirv`、
  `glsl-link`、`glsl-default-block` 等 pass，NIR 的代数规则 `NirRules` 与 `scripts/nir_algebraic.py`，`tests/glsl*`）、
  mlirtarget（3 个文件，含 `GlslReader`），以及 `dialect.glsl`、`dialect.nir`、`target.glsl` feature。
- GLSL 作为**输出**仍然存在：第三阶段 mlirtarget 的 glsl target 从 spirv 方言写出 GLSL 源码；它不需要 glsl 方言。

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
  插件机制由 `crates/mlirformat/tests/test_dialect/`（经 `Plugin` 注册的 test 方言）来验证。随之删除：根 `Cargo.toml` 中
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
    op.rs             # op 的声明：Op、OpTraits、effect，以及它们的校验规则；上下文
    interfaces/       # mod.rs：基类 OpInterface 与 as_interface；其余一个文件一个 interface（声明 + 自带的校验）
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
| `op.rs` | `Print` / `Parse` / `Op` / `OpSpec` / `OpTraits`，每种 trait 的校验规则，effect，`MlirOpt`、`Plugin`，手写语法共用的工具函数，多个方言共用的 `custom<X>` 指令 | `common.rs` 的 trait 部分、`traits.rs`、`mliropt.rs`、`plugin.rs`、`hand.rs`、`directives.rs` 中共用的部分 |
| `parse.rs` | `Parser`，以及 property 的读取 | `parser.rs`、`props.rs` 的读一半 |
| `print.rs` | `Printer`，以及 property 的打印 | `printer.rs`、`props.rs` 的写一半 |

除直属文件外，`src/` 下有三个目录：`values/`、`dialects/`，以及 `interfaces/`（见“④ interface 与 memory effect”；来自现在的
`src/interfaces/`，一个文件一个 interface）。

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
5. **不用声明宏包装过程宏**（用户决定）：现在有些方言用一个 `macro_rules!` 一次定义一族 op（例如 arith 的二元运算）。
   过程宏 `#[mlir::op]` 用上之后，每个 op 就在自己的文件里手写 `#[mlir::op]` 定义，不再用 `macro_rules!` 批量生成或包装
   过程宏的调用。拆分脚本把这类族宏展开成每个 op 文件里直接写的定义，族宏随之删除。
6. **拆分**（用脚本）：现在的 `<x>.gen.rs`、`<x>_ops.rs`、`<x>_types.rs`、`verifier/<x>.rs`、`llvm_more_ops.rs`、
   `linalg_named.gen.rs` 按 op 拆进 `dialects/<x>/`。按上面的命名规则，对 td 生成的 2497 个 op 检查过，没有两个 op
   落到同一个文件名；手写方言（arith、func、cf 等）由拆分脚本检查，撞名就报错停下。
7. `hand.rs` 不是方言，是手写 parse/print 共用的工具函数，移到 `src/op.rs`。
8. 方言共 47 个，都是 MLIR 23.1.5 的方言：acc、affine、amdgpu、arith、arm_neon、arm_sme、arm_sve、
   async、bufferization、builtin、cf、complex、emitc、func、gpu、index、irdl、linalg、llvm、math、memref、
   ml_program、mpi、nvgpu、nvvm、omp、pdl、pdl_interp、ptr、quant、rocdl、scf、shape、shard、smt、
   sparse_tensor、spirv、tensor、tosa、transform、ub、vcix、vector、wasmssa、x86、xegpu、xevm。
9. 方言的 `mod.rs` 顶部注释写清楚它对应 MLIR 23.1.5 的哪个方言；op 文件顶部注释写清楚它是否用了手写语法、为什么。
10. **`#[mlir::op(..)]`、`#[mlir::dialect(..)]` 的参数排版由宏强制检查**（用户 2026-12-04）：每个逗号之后换行；有逗号的列表
   （包括嵌套的 `traits(..)`、`ods(..)`、`types(..)`、`Tp::Or(&[..])`、`C::DenseArray { .. }`）其开括号之后换行，各项上下对齐，
   比开括号所在行多缩进一级（一个 tab 或 4 个空格），闭括号单独一行、与开括号所在行同缩进；没有逗号的列表留在原行
   （`traits(Pure)`、`C::Unit`）。宏按 token 的行列检查（`mlirformat-macros` 的 `layout.rs`），不合规就编译报错。
   现有声明由 `scripts/restructure/attr_layout.py` 一次性重排。例：

   ```rust
   #[mlir::op(
       "scf.for",
       custom,
       results(results),
       traits(
           AutomaticAllocationScope,
           SingleBlockImplicitTerminator = crate::dialects::scf::YieldOp
       ),
       ods("unsignedCmp" = C::Unit)
   )]
   ```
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
| 集成测试 | `crates/mlirformat/tests/` | 跨方言、上游语料（P1-4 到 P1-7）、插件（`tests/test_dialect/`）、feature 关闭 |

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
`tests/test_dialect/`（测试文件的模块，不是 crate）、关掉某个方言 feature 后的行为。test 方言只在 `tests/` 里，不进 `src`。

### 验收

验收脚本：`scripts/accept/p1.sh`（本阶段要写出来）。下面每一项对应脚本里的一步。

**P1-1 结构**（文件系统检查）

- `crates/mlirformat/` 下不存在 `td/`、`tblgen/`、`src/cli/`、`src/verifier/`、
  `tests/generated/`、`examples/`、`sampleplugin/`、`BENCHMARK.md`；仓库中不再有指向它们的引用。
- `crates/mlirformat/` 下没有任何 `*.gen.rs`；`src/dialects/` 下没有 `<方言>_ops.rs`、`<方言>_types.rs` 这类旧文件
  （方言目录内以 `_` 开头的 `_types.rs` 不算）。
- `src/dialects/` 下恰好是 `mod.rs` 加上面列出的 47 个方言目录，不多也不少；mlirformat 中不出现 `glsl`、`nir` 方言。
- 每个方言目录中，op 与文件一一对应：方言注册的每个 op（`MlirOpt` 列出的 op 名），按命名规则恰好对应一个文件；
  除 `mod.rs` 和 `_` 开头的文件外，每个文件恰好定义一个 op（直接写 `#[mlir::op]`）。
- 方言的 `mod.rs` 中，`#[cfg(test)] mod tests` 之外只有 `mod`、`pub use` 和 `#[mlir::dialect]` 的声明，没有 `fn`、`impl`、`#[mlir::op]`；
  `src/` 中没有任何 `macro_rules!` 的宏体里出现 `#[mlir::op]`，`_` 开头的文件中不出现 `#[mlir::op]`。
- `src/` 下的直属 `.rs` 文件恰好是 `lib.rs`、`ir.rs`、`op.rs`、`parse.rs`、`print.rs`；直属目录恰好是
  `values/`、`dialects/`、`interfaces/`。
- `src/interfaces/mod.rs` 定义 `OpInterface`（含 `as_interface`），不定义具体的 interface；其余每个文件恰好定义一个以
  `OpInterface` 为超 trait 的 interface，文件名符合命名规则。
- `lib.rs` 中没有 `pub mod`，也没有 `macro_rules!`；下游 crate 和测试中不出现 `mlirformat::<模块名>::` 形式的路径。
- crate 的公开类型中没有重名（例如不能同时有 `ids` 的 `OpId` 和 `numbering` 的 `OpId`）；affine 只有一套类型。
- 整个 crate 的源码和脚本里不出现 `tblgen`、`dump-json`、`#[path =`。
- `crates/mlirformat/Cargo.toml` 中没有 `[[bin]]`，也没有 `clap`、`serde_json`、`tikv-jemallocator`
  这几个依赖。
- `crates/mlirformat/tests/` 下没有 `Cargo.toml`（`nostd` 不再是 crate）；test 方言在 `crates/mlirformat/tests/test_dialect/`，
  根目录的 `tests/test_dialect`、`tests/test_passes` 不存在。

**P1-2 声明都在 op 上，没有按名字查的表**

- 不再有 `enum Trait`、`OpInfo`、`OpInfos`，也没有按 op 名字查 trait、inherent 属性、effect、ODS 约束的表
  （`ods::C::of_op`、`ods::K::of_op` 之类）；`implicit_terminator` 之类的代码中不出现按 op 名字或命名空间拼字符串的特判。
- 每个 op 的 ①② 类 trait 由 `traits(...)` 声明、effect 由 `effects(...)` 声明，经过程宏生成；inherent 属性由过程宏
  从 `#[attr]` 字段生成。
- 迁移前后逐项对照：迁移前 `traits.gen.rs` 中每个 op 的 ①② 项与 effect、`ods.gen.rs` 中每个 op 的约束，与迁移后
  该 op 生成的结果逐项相同。由迁移脚本一次性比对，结果写进"第一阶段记录"。
- 过程宏的一致性检查有对应的编译失败测试（例如声明了 `SameOperandsAndResultType` 但字段没有共用类型变量；声明了
  `interfaces(X)` 却没有 `impl X`；声明了 `verifier` 却没有 `impl VerifyOp`）。
- 校验只经过 `VerifyOp` / `VerifyDialect`：不存在 `DialectRules`、`MlirOpt::rules`、`MlirOpt::dialect_rules`，方言目录下没有 `_verify.rs`；
  没有以 op 名字字符串为分支的校验分派（op 的校验在该 op 的 `impl VerifyOp` 里）。
- `VerifyGroup` 按依赖生效：测试中用 test 方言经插件注册的组，覆盖依赖缺一个时不执行、依赖齐全时执行并拒绝违规输入；
  组只经 `MlirOpt` 注册，没有全局表。
- 没有只给 test 方言用的接口：脚本列出 mlirformat 的公开项中，在整个仓库里只被 test 方言引用的那些，条数为 0。
- mlirformat 中没有按 `(op, interface)` 查的注册表（现在的 `Implementations`、`implement!`）；取 interface 只经过
  `as_interface`，没有实现的 op 返回 `None`（测试覆盖：一个没有实现某 interface 的 op，以及测试中新定义的一个 interface）。
- interface 自带的校验用到的方法，凡是上游 op 声明了该 interface 的，都在 mlirformat 有实现（对照 P2-2 的参照清单）。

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
- `cargo build -p mlirformat --no-default-features --target <无 std 的目标>` 通过。
- 整个仓库中不再有 glsl 方言、nir 方言及依赖它们的 pass、feature、测试和脚本。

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
- 使用 `mlir-opt` 23.1.5：本机为 `~/llvm-project/build-mlir/bin/mlir-opt`（脚本通过 `MLIR_OPT` 环境变量指定）。

**P1-13 兼容 `Execute` / `Executor`**

- 接口检查：mlirformat 的公开函数中没有 `_in` 结尾的读写变体；对外的读写入口都有 `X: moremath::Executor + Sync` 参数；
  `src/` 中不出现 `ThreadSingle`、`ThreadMulti`、`thread_local`、`std::thread`。
- 结果与执行器无关：对 P1-4、P1-5 的全部语料，分别用 `ThreadSingle` 和 `ThreadMulti`（1、2、4、16 个线程）读写，输出逐字节相同；
  P1-6 中被拒绝的 chunk，报出的第一个错误相同。
- 确实拆成了任务：测试用一个记录调用的执行器，读、写一个含多个顶层 op 且超过阈值的模块时，`execute` 收到的任务数大于 1。
- no_std：`tests/nostd.rs` 以 `--no-default-features` 运行，用单线程执行器读写一个模块。
- 下游（mlirbytecode、mlirpass、mlirllvm、mlirtarget）改为新签名后，P1-9 仍然通过。

### 不在本阶段范围

- 补全校验（让所有 `mlir-opt` 校验拒绝的 chunk 都被拒绝）：本阶段只把校验整理到 op 上，不补全。
- 把校验接到 mlirpass 的读取和 pass 之后：实测目前 `Body::parse` 和 CLI 都不调用 `MlirOpt::verify`，
  这留给后续阶段。
- fold、canonicalize、pass、降级：属于 mlirpass。
- 解析和打印的性能（本阶段只要求结构上能并行并且确实拆成任务，见 P1-13；不比较快慢）。

### 第一阶段记录

（基线数字、迁移对照结果、验收结果、排除清单条数，在本阶段过程中填写。）

**基线**（提交 `7e44efe`，即本阶段开始时把其他会话留下的未提交改动原样提交之后；`scripts/accept/p1.sh` 按下面带“基线：”的行取数）

- P1-4 基线：12597/13194 个 chunk 泛型形式逐字节一致（`crates/mlirformat/tests/corpus.rs`）。
- P1-5 基线：138/12090 个 chunk 通过（打印器还不产出 mlir-opt 的规范形式：隐式 `module {`、SSA 重命名、别名生成）。
- P1-6 parse 基线：158/418 个 parse 阶段拒绝的 chunk 在这里也被拒绝。
- P1-6 verify 基线：18 个（共 1048 个 verify 阶段拒绝的 chunk，parse 或 verify 拒绝了其中 18 个）。
- P1-7 排除清单：2858 条（generic 1461、upstream 1397，由 `scripts/accept/excluded.py` 只读参照文本生成，每条写明是哪个非上游 op / 属性 / 类型）。
- P1-9 passes exact 基线：7780（`cargo test --release -p mlirtarget --test passes -- --nocapture` 的 total 行：exact 7780、mismatch 0、error 0、unsupported 507）。
- P1-9 machine_code 基线：9/9 通过。
- P1-9 工作区：基线时 `cargo check --workspace --all-targets` 有错误：`crates/mlirformat/tests/interfaces.rs`（E0046，已修），以及 mlirtarget 的 5 个测试目标（gl、plugin、spirv_binary、spirv_glsl、vulkan，还在用旧 API）。
- 本机有 mlir-opt 23.1.5：`~/llvm-project/build-mlir/bin/mlir-opt`。

**进展**（2026-12-04，提交 `7d1fae37`；P1-4 到 P1-7 由 `cargo test --release -p mlirformat --test corpus` 得出）

- P1-4：12914/12914，全部通过。分母比基线小：排除清单补上了不属于任何方言的 op（`"foo"()`、`"slicing-test-op"()`）和上游方言里没有定义的 op（`shape.unknown_shape`）所在的 chunk。
- P1-5：11833/11834。剩下的 `SPIRV__IR__control-flow-ops.mlir#60` 与 mlir-opt 的输出逐字节相同，但不是不动点：没有 `literals` 的 `spirv.Switch` 只打印 default，重读后少一个后继（mlir-opt 自己也如此）。打印器已产出规范形式：隐式 `module`、SSA 重命名（含 `getAsmResultNames` 与 ODS 多结果名）、别名重排（含 LLVM 的 `genMnemonicAlias` 属性）、数值 / 字符串 / affine map / sparse encoding / shaped 类型 / quant 类型的规范写法、方言属性写成一行、属性字典按名字排序、LLVM 嵌套类型省略前缀、dl_spec 条目、linalg 命名 op 的 `linalg.memoized_indexing_maps`、generic op 补默认值 properties、dlti map / target spec 条目、strided 布局、spirv 类型重打印、函数体用 op 自己的默认方言、规范形式不写位置、小浮点格式（FNUZ / f4 / f6 / E8M0）、位置与 distinct 别名、LLVM 调试信息属性（零值省略、参数按声明顺序）、struct 形参数写成 `k = v`、fast-math 标志、spirv 位枚举顺序、数组里省略 `f64`、带引号的符号名 / 属性名去引号、字符串按 `printEscapedString` 转义、`IntegerAttr` 参数写 `i64`、方言属性里的十六进制整数写成十进制、方言符号的 pretty 形式、generic op 的固有属性并入 properties、类型不符的固有属性丢弃（同 `setInherentAttr`）、`{-# #-}` 元数据重排（缩进、十六进制大写、资源按使用顺序）、超过 100 个元素的 dense 写成十六进制、十六进制 dense 读成元素、dense / sparse 里的注释、sparse 的复数与 i1 值、带 symbol 的 affine.load/store、`x floordiv x` 等化简、含非 LLVM 类型的嵌套 LLVM 类型保留前缀、方言类型参数里的 builtin 类型与类型列表、各 struct 属性的参数顺序与默认值（nvvm / rocdl target、gpu.loop_dim_map、xegpu.mem_layout）、`!xegpu.tensor_desc` 参数顺序、位枚举按 `stringify` 顺序（组优先）、ROCDL `$value` 格式枚举的非 pretty 形式、WasmSSA limit、`vscale_range`、`ppc_fp128` 前缀、generic 字典里的段长度并入 properties、单词别名不在更长的属性内匹配、storage specifier 的 encoding 单独起别名、`transform.smt.constrain_params` 的隐式 `smt.yield`。
- P1-6：parse 162/417；verify 651/1047（不低于基线 18；排除清单变化使分母少 1）。校验器补上：ODS 的操作数 / 结果类型约束（`scripts/restructure/op_types.py` 从 MLIR 的 td 生成各 op 的 `types(..)` 与 `matches(..)`，含 OpenMP 指针类接口、`Arg<>` 解包与 arm_sme 的切片类 `TypesMatchWith`）、MLIR 结构 trait（SameOperands*、ResultsAreFloatLike、IsTerminator 位置、HasParent）、omp / tosa / spirv（含矩阵、image、composite、指针、cooperative matrix）/ nvvm / affine / scf / xegpu / amdgpu / acc / vector / memref / nvgpu / arm_sme / llvm / transform / shape / pdl / func / irdl / sparse_tensor / gpu / smt / tensor / x86 / ml_program / arm_neon / builtin.module 方言规则（校验器可查最近符号表里的符号）（校验器可查值的定义 op 与外层 op）、块以终止符结尾（`verifyBlock`）、linalg 结构化 op 与 `linalg.yield` / map / reduce 的检查、通用形式字典里固有属性的解析期约束（`verifyInherentAttrs`）。
- P1-7 排除清单：3396 条。
- 单元测试（`cargo test -p mlirformat --lib`，各 op 文件的 `mlir_cases!`）：8249/8343 通过，P1-12 尚未达标。

---

## 第二阶段：mlirpass 是变换包

> **顺序（用户 2026-12-04）**：第四阶段（mlircontext）先做，本阶段在它完成后进行。本阶段中关于 `Body`、`Ctx`、interface 注册的
> 内容由第四阶段取代；其余内容不变，在 `SSA<O>` 上实现。

### 目标

`crates/mlirpass` 负责**在 IR 上做变换**：可修改的 IR、pass 管理、模式改写、方言转换、分析，以及上游 MLIR 中
不涉及 LLVM 的那部分变换和降级。它建立在 mlirformat 之上（读、写、校验都用 mlirformat 的），自己不读写文本格式。

interface 的**声明**，以及描述 op“是什么”的实现，在 mlirformat（第一阶段“④ interface 与 memory effect”）；涉及 pass
过程的实现（对 op“做什么”）在 mlirpass。

### mlirpass 需要的功能

按上游 MLIR 的目录对照，mlirpass 负责的是下表左边这些；右边列出不归它的。

| mlirpass 负责 | 对应上游 | 不归 mlirpass |
|---|---|---|
| 可修改的 IR：`Body`、use-def、克隆（`Mapping`）、`Module` ⇄ `Body` | `mlir/IR` 的可变部分 | 文本读写、校验（mlirformat） |
| pass 管理：`PassManager`、`--pass-pipeline` 语法、注册表、`mlir-opt` 式的调用（`Invocation`）、每个 pass 之后的校验、按执行器并行 | `mlir/Pass`、`MlirOptMain` | 命令行程序本身（第三阶段从 mlirtarget 搬到根包） |
| 模式改写：pattern、rewriter、greedy / walk 驱动 | `PatternMatch`、`GreedyPatternRewriteDriver` | |
| 方言转换：conversion target、type converter、dialect conversion | `DialectConversion` | |
| 分析：支配树、整数范围、memory effect 查询、符号表、数据布局 | `mlir/Analysis`、`DataLayoutInterfaces` | |
| interface 中涉及 pass 过程的实现（改写、fold、bufferize、inline 的改写等） | `Dialect/*/IR/*.cpp`、`Dialect/*/Transforms` 中的 interface 方法与 external model | interface 的声明、描述 op“是什么”的实现（mlirformat） |
| 每个 op 的 fold、canonicalization pattern、常量物化 | `Dialect/*/IR/*.cpp` | |
| 方言自己的 pass | `Dialect/*/Transforms` | |
| 与方言无关的 pass：canonicalize、cse、inline、sccp、licm、mem2reg、sroa、symbol-dce、remove-dead-values 等 | `mlir/Transforms` | |
| 方言之间的降级：scf→cf、arith→spirv、func→emitc 等；`*-to-llvm`（到 llvm / nvvm / rocdl / xevm 方言）在第三阶段从 mlirllvm 迁入 | `mlir/Conversion` | MLIR → LLVM IR、SPIR-V 二进制、MLIR bytecode、GLSL 源码等导出（mlirtarget）；LLVM IR 及机器码（mlirllvm） |

不是 MLIR 方言的 glsl、nir 在第一阶段连同它们在 mlirpass 中的 pass、pattern、测试、脚本一起删除。

### 现在的结构有什么问题

- **fuzz 和 bench 在 crate 里面**：`crates/mlirpass/fuzz/` 是一个独立 workspace 的 crate，同时依赖 mlirpass、mlirformat、
  mlirllvm；它的 `bench` 子命令和 `BENCHMARK.md` 测的是整条链路。它们不属于 mlirpass。
- **`src/` 下有 25 个零散的直属文件**（`aliases.rs`、`casts.rs`、`subsets.rs`、`view_like.rs`、`typed.rs`……），与第一阶段
  mlirformat 的问题相同。
- **interface 的实现按主题散落**：`casts.rs`、`subsets.rs`、`view_like.rs`、`memory_space_casts.rs`、`calls.rs`、
  `control_flow.rs` 各自给“td 里声明了它的那些 op”实现某个 interface，另外 `dialects/*.rs` 里有 232 处 `implement!`。
  要查某个 op 实现了什么，得翻遍这些文件。
- **同一件事分在两处**：`patterns/<方言>/` 放规则、`passes/<方言>/` 放 pass；降级到 spirv / emitc 又另有一套
  `convert/patterns/`、`convert/passes/`。
- **还在按名字分派**：124 处 `Trait::` 查询（第一阶段删掉 `enum Trait` 后要改），约 50 处按 op 名字字符串 `match`，
  21 处使用 `Operation`。
- **注册表是生成文件**：`registry.gen.rs` 由 `scripts/registry.py` 扫描 `#[pass]` 生成，`cfg` 条件写成
  `all(all(..., any(...)), ...)` 的样子，难以核对。
- **最终产物混在里面**：`emit.rs` 的 `Target` trait（“backend 的 pipeline 和如何输出”）、写 SPIR-V 二进制
  （`SpirvBinary`，依赖 mlirbytecode）属于产物输出，不是变换；`scripts/apple9_*`（Metal）、`vulkan_fixtures.py` 属于 mlirtarget。
- **pass 的验收测试不在这里**：fixture 放在 `crates/mlirpass/tests/fixtures/`，跑它们的 `passes.rs` 却在 mlirtarget；而且它
  把 `mlir-opt` 的期望输出先用自己的代码重印一遍再比较，预期报错的用例任何错误都算通过，只看总数不低于底线
  （违反总则第 1 到 3 条）。
- **校验没接上**：读入（`Body::parse`）和每个 pass 之后都不调用 mlirformat 的校验，pass 之后只查分支和 affine。

### 搬到 mliruno 根目录：fuzz 和 benches

- `crates/mlirpass/fuzz/` → `mliruno/fuzz/`：随机生成合法 IR，与 `mlir-opt` 对拍。它是现有的 crate，只是换位置，不发布，
  是仓库中唯一不发布的 crate（见总则）。
- 所有性能测量集中到 `mliruno/benches/`，作为根包 `mliruno` 的 `[[bench]]` 和脚本目录，不新建 crate：
  - fuzz 的 `bench` 子命令（`fuzz/src/bench.rs`）拆出来，放进 `benches/`；fuzz 只负责对拍。
  - `crates/mlirpass/BENCHMARK.md` 移到 `benches/`，并写明每组数字用哪条命令、在哪个提交上测得，能重测。
  - 根目录现有的 `scripts/bench/`（黑盒对比 `mlir-opt` / clang 的 `bench.py` 和 `programs/`）也并入 `benches/`。
- 各 crate 中不再有 `fuzz/`、`benches/`、`BENCHMARK.md`、`examples/`。

### 目录结构

照第一阶段的做法，并对照上游 MLIR 的布局：

```text
crates/mlirpass/
  Cargo.toml  README.md  README.zh-CN.md  CONTRIBUTING.md  LICENSE
  macros/                  # #[pass]、#[patterns]、ops!、blocks!
  scripts/fixtures.py      # 用 mlir-opt 生成 pass 的参照输出
  src/
    lib.rs                 # 只有 crate 属性、mod 声明、pub use 列表
    ir.rs                  # Body、Ctx、use-def、克隆、Module ⇄ Body、诊断
    pass.rs                # PassManager、pipeline 语法、Invocation、注册、Exec、Plugin / Registry
    rewrite.rs             # pattern、rewriter、驱动、dialect conversion、type converter
    analysis.rs            # 支配树、整数范围、effect 查询、符号表、数据布局、控制流查询
    dialects/
      mod.rs               # 按 feature 聚合
      <方言>/
        mod.rs             # 方言的 Dialect（inliner、常量物化、注册它的 op 的 interface 和它的 pass）、方言级单元测试
        <op>.rs            # 这个 op 涉及 pass 过程的 interface 实现、fold、canonicalization pattern，以及单元测试
        transforms/<pass>.rs   # 这个方言自己的 pass 和它用的 pattern
        _<名字>.rs         # 方言内多个 op 共用的东西（可选）
    conversion/
      mod.rs               # 按 feature 聚合并注册
      <源>_to_<目标>.rs     # 一个降级 pass 和它的 pattern（scf_to_cf.rs、arith_to_spirv.rs ……）
    transforms/
      mod.rs
      <pass>.rs            # 与方言无关的 pass（cse.rs、sccp.rs、inline.rs ……）
  tests/                   # mlirpass 自己的集成测试
```

规则：

1. **op 文件与 mlirformat 一一对应**：mlirformat 有 `dialects/<方言>/<op>.rs`，mlirpass 就在同名路径放这个 op 在变换方面的
   全部内容（涉及 pass 过程的 interface 实现、fold、canonicalization pattern）。没有这些内容的 op 不建文件。描述 op“是什么”的
   interface 实现不在这里，在 mlirformat 的同名文件。
2. **一个 interface 实现只出现在它的 op 文件里**。`casts.rs`、`subsets.rs`、`view_like.rs`、`memory_space_casts.rs`、`calls.rs`、
   `control_flow.rs` 中按主题写的实现拆到各 op 文件；这些文件里与具体 op 无关的算法（如 `areCastCompatible`、区域后继的计算）
   进 `analysis.rs`。
3. **pass 和它的 pattern 在同一个文件**：不再分 `patterns/` 和 `passes/`，也不再有单独的 `convert/`。
4. **注册不靠生成文件**：方言的 `mod.rs` 列出它的 pass，`conversion/mod.rs`、`transforms/mod.rs` 列出各自的 pass，都写在
   `#[cfg(feature = ...)]` 下；删除 `registry.gen.rs` 和 `scripts/registry.py`。一个测试检查每个 `#[pass]` 都被注册了恰好一次。
5. **不按名字分派**：不用 `Trait::`、`Operation`、op 名字字符串 `match`；用第一阶段的 `OpTraits`、interface 和类型化 op。
   建 op 用具体结构体（`X { 必需字段, ..Default::default() }`），不写 `fn f<T: Op>` 一类泛型构造。
6. **导出搬走**：写 SPIR-V 二进制的代码（`SpirvBinary`）移到 mlirtarget（导出包，见第三阶段 3B）。`emit.rs` 的 `Target` 拆开：
   其中“backend 的 pipeline”是 pass 的组合，留在 mlirpass（或删除）；“如何输出”归 mlirtarget。mlirpass 对 `mlirbytecode` 的
   可选依赖随之去掉（mlirbytecode 在第三阶段删除）。
7. **用脚本搬代码**，规则同第一阶段（`scripts/restructure/`、`--check`、搬代码的提交只含脚本输出）。

### feature

- 每个方言一个 `"dialect.<name>"`，与 mlirformat 的方言一一对应，写法与第一阶段相同；两个库的 feature 互不转发，mlirpass
  依赖 mlirformat 时显式写 `all-dialects`。
- 降级 pass 由源方言和目标方言两个 feature 同时打开时编译（`arith_to_spirv` 需要 `dialect.arith` 和 `dialect.spirv`）。
  `target.spirv`、`target.emitc` 不再需要，删除；`target.glsl` 已在第一阶段删除。
- 与方言无关的 pass 总是编译。

### 校验接上

- `Body` 从文本或 `Module` 建立时，调用 mlirformat 的校验；`--verify-each`（默认开）时每个 pass 之后对改动的部分调用同一个校验。
  `mlir-opt` 校验拒绝的输入，mlirpass 也必须拒绝。
- pass 之后的校验与读入时是同一套规则，不再另写一套（现在 pass 之后只查分支和 affine）。

### 测试

- **op 级、方言级单元测试**：规则同第一阶段“测试的组织”。op 文件里测这个 op 的每个 fold 分支、每个 canonicalization pattern
  的命中与不命中、每个 interface 方法的每种返回；方言 `mod.rs` 里测方言级的组合（inliner、常量物化、多个 pattern 连锁）。
  期望来自 `mlir-opt` 运行对应 pass（`--canonicalize`、`--sccp`、`--inline` 等）的输出，由 `scripts/accept/unit_ref.py` 核对。
- **pass 的参照测试**：`mlir-opt` 23.1.5 对上游 `mlir/test` 的 RUN 行的输出（现在的 `tests/fixtures/`）。跑法改为：
  - 我们的输出直接与 `mlir-opt` 的输出比较，期望一侧不经过本项目的代码；
  - `-verify-diagnostics` 的用例逐条比较诊断：每个 `expected-error` / `expected-warning` / `expected-remark` 都要在同一行
    报出同样的信息，没有多余的诊断；
  - 不设底线数字；暂不支持的 pass 列在排除清单里（pass 名、原因），清单条数写进验收报告；
  - 跨 crate 的部分（流水线里有 mlirllvm 的 pass）放到 mliruno 根的 `tests/`；只用 mlirpass 自己的 pass 的用例在
    `crates/mlirpass/tests/`。
- **对拍**：`mliruno/fuzz` 对默认的一组 pipeline 跑足够多的种子，结果全部为 exact。

### 验收

验收脚本：`scripts/accept/p2.sh`。

**P2-1 结构**

- `crates/mlirpass/` 下不存在 `fuzz/`、`BENCHMARK.md`、`src/registry.gen.rs`、`src/patterns/`、`src/passes/`、`src/convert/`；
  `mliruno/fuzz/`、`mliruno/benches/` 存在，`scripts/bench/` 已并入 `benches/`。
- 整个仓库的 `tests/` 目录下（根目录和各 crate）没有 `Cargo.toml`；workspace 成员中没有 `tests/` 下的路径。
- `src/` 下的直属 `.rs` 文件恰好是 `lib.rs`、`ir.rs`、`pass.rs`、`rewrite.rs`、`analysis.rs`；直属目录恰好是 `dialects/`、
  `conversion/`、`transforms/`。`lib.rs` 中没有 `pub mod`。
- `src/dialects/<方言>/<op>.rs` 的每个文件都对应 mlirformat 中同名的 op 文件。
- mlirpass 中没有 glsl、nir 的代码、feature、测试和脚本；没有 `target.*` feature；`Cargo.toml` 不依赖 mlirbytecode。
- `scripts/` 中只剩生成参照输出的脚本。

**P2-2 interface 全部实现，且只在 op 文件里**

- 参照清单：用 `llvm-tblgen --dump-json` 从 llvm-project 23.1.5 的原始 td 导出“每个 op 声明了哪些 interface”，存为参照文件
  （与语料一样，只能用工具重新生成，不能手改）。
- 清单中的每一对（op，interface）都有实现（“是什么”的方法在 mlirformat，涉及 pass 过程的方法在 mlirpass），或者列在排除清单里
  （附原因）；排除清单条数写进验收报告。
- 每个 interface 实现都在它的 op 文件里（`impl X for Y` 的 `Y` 是该文件定义的那个 op，mlirformat 与 mlirpass 各自如此）。
- mlirformat 中涉及 pass 过程的 interface 实现，每一处都注释了它是因为哪一个跨 crate 的问题放在 mlirformat。

**P2-3 不按名字分派**

- `src/` 中不出现 `Trait::`、`Operation`（mlirformat 的通用 op；`ir.rs` 中 `Module` ⇄ `Body` 的转换除外）、以 op 名字字符串为分支的 `match` 或 `==` 比较、
  `fn f<T: Op>` 形式的泛型构造。
- 不出现 `ThreadSingle`、`ThreadMulti`、全局变量。

**P2-4 注册**

- 每个 `#[pass]` 恰好注册一次；每个方言单独打开（`--no-default-features --features std,dialect.<name>`）都能构建且零警告，
  注册的 pass 就是这个方言（及与方言无关）的那些。

**P2-5 校验接上**

- `tests/fixtures/rejected/`（第一阶段语料）中 `mlir-opt` 校验拒绝的 chunk，经 `Body` 读入时被拒绝的条数不低于 mlirformat
  `verify` 拒绝的条数（同一套规则）。
- 每个 pass 之后都运行这套校验：一个测试用故意产出非法 IR 的 pass 确认 `--verify-each` 报错，`--verify-each=false` 不报。

**P2-6 pass 的参照测试**

- 只用 mlirpass 的 pass 的全部用例：输出与 `mlir-opt` 逐字节相同（期望不经过本项目的代码）；`-verify-diagnostics` 用例的诊断逐条一致；
  除排除清单外没有失败。
- 排除清单中每个 pass 都写明原因；清单条数和阶段开始时的数字一起写进“第二阶段记录”。

**P2-7 单元测试**

- 每个 op 文件、每个方言 `mod.rs`、每个 `conversion/`、`transforms/` 下的 pass 文件都有单元测试；手写代码行覆盖 100%（`cargo llvm-cov`）。
- `scripts/accept/unit_ref.py` 对全部用例通过（需要 `mlir-opt` 23.1.5）。

**P2-8 并行与对拍**

- 每个 pass 在 `ThreadSingle` 和 `ThreadMulti`（1、2、4、16 个线程）下输出逐字节相同。
- `mliruno/fuzz` 的 `diff` 对默认 pipeline、至少 1000 个种子全部 exact；已知上游不确定的（`remove-dead-values` 的输出顺序）
  在排除清单里写明。

**P2-9 下游不回退**

- `cargo check --workspace --all-targets` 零错误、零警告；mlirllvm 的 `machine_code` 测试通过；mliruno 根 `tests/` 中跨 crate 的
  pass 参照测试的 exact 数不低于阶段开始时的基线。

### 不在本阶段范围

- `*-to-llvm` 降级和机器码（mlirllvm）、最终产物（mlirtarget）的重构。
- 性能：只搬家，不优化；`benches/` 里的数字照常测，但不作为验收条件。

### 待确认

1. ~~interface 里校验用的方法放在哪~~：已定，见第一阶段“④ interface 与 memory effect”——op“是什么”的实现在 mlirformat，
   涉及 pass 过程的在 mlirpass。mlirpass 为 mlirformat 的 op 实现的 interface 如何分派
   （`as_interface` 在 mlirformat 一侧看不到它们）：由第四阶段定：涉及 pass 过程的 interface 由 mlirpass 自己定义 trait 并实现，enum 层用生成的 `match` 派发（见第四阶段“interface”）。
   本阶段中 `ir.rs` 的 `Body`、`Ctx`，`Interfaces`、mlirpass 自己的 `Dialect`、`Registry` 在第四阶段由 mlircontext 取代。
2. `scripts/bench/` 目前由另一个会话负责（整体 bench），并入 `benches/` 时需要与它协调。
3. **test 方言的 mlirformat 一侧有两份**：`crates/mlirformat/tests/test_dialect/` 对着本地 mlirformat，`crates/mlirpass/tests/test_dialect/`
   对着 mlirpass 依赖的发布版。两份如何保持一致（例如由脚本从前者同步、`--check` 比对），待定。

### 第二阶段记录

（基线数字、排除清单条数、验收结果，在本阶段过程中填写。）

---

## 第三阶段：mlirllvm 与 mlirtarget；删除 mlirbytecode

本阶段有两条互相独立的线，可以分别启动、分别验收：

- **3A mlirllvm**：LLVM 部分，输入是 LLVM IR（`.ll`），输出是机器码和目标文件。只依赖 moremath。
- **3B mlirtarget**：导出包，输入是 mlirformat 的 IR，输出字节和文本（LLVM IR、SPIR-V 二进制、GLSL、GPU 机器码）。
  只依赖 mlirformat（和 moremath），所以第一阶段完成后即可开始，不必等第二阶段。

两条线之间的接口是 **`.ll` 文本**：mlirtarget 把 llvm 方言写成 `.ll`，mlirllvm 读 `.ll`。两者互不依赖。
mlirbytecode 在两条线都完成后删除。

依赖方向：mlirpass → mlirformat ← mlirtarget；mlirllvm 独立。把它们串起来（读 MLIR → 跑 pass → 导出 `.ll` → 编成目标文件）
是命令行程序的事，命令行程序依赖全部 crate。

### 现在接入的是什么（不对）

现在 `mlirpass x.ll --emit=obj` 的路径是：

1. mlirbytecode 的 `LlvmIrFormat` 解析 `.ll`，**输出一段 llvm 方言的 MLIR 文本**（`to_mlir`）；
2. mlirformat 再把这段文本读回来，mlirpass 建成 `Body`；
3. `-O1` 以上的优化是 mlirpass 的 pass（`optimize.rs` 的 `OptLevel::pipeline`：sroa、mem2reg、sccp、canonicalize、cse、
   licm、inline）在 llvm 方言上跑；
4. mlirllvm 的 codegen 读的是 mlirpass 的 `Body` 里的 llvm 方言 op（`n.typed::<llvm::ICmpOp>()` 等）。

也就是说 mlirllvm 实际吃的是 MLIR，`.ll` 只是先被翻译成 MLIR 文本再绕一圈。intrinsic 只有一种表示：
`llvm.call_intrinsic` 加一个名字字符串，codegen 在 `codegen/legal/lower.rs` 的 `intrinsic()` 里按名字前缀 `match`
（`"memcpy" | "memmove" | "memset"`、`"sadd" | ... if base.contains("with.overflow")` ……），不认识的到运行时才报
“the intrinsic … is not supported”。

此外 mlirllvm 里有 17597 行 `src/patterns/` 和 1278 行 `src/passes/`：它们是 MLIR 的 `*-to-llvm` 降级（arith、func、memref、gpu、
nvvm …… 到 llvm 方言），属于 MLIR 一侧。mlirtarget 则带着命令行程序、跑 pass、依赖 mlirpass，还定义了约 6.2 万行不属于上游的
GPU 指令集方言。

### 3A mlirllvm：入口是 LLVM IR

#### 边界

| 内容 | 位置 |
|---|---|
| LLVM IR 的内存表示：module、function、basic block、instruction、type、constant | `src/ir/` |
| 读写 `.ll` | `src/ir/`（来自 mlirbytecode 的 `llvmir/lex.rs`、`parse.rs` 与 `export.rs` 中打印文本的部分），直接建成 LLVM IR，不经过 MLIR 文本 |
| intrinsic 的定义与扩展 | `src/intrinsics/` |
| `-O0` 到 `-O3` 的优化 | `src/opt/`：mlirllvm 在 LLVM IR 上自己实现一套 opt |
| 指令选择、寄存器分配、编码、stencil | `src/codegen/`，输入改为 `src/ir/` |
| 目标文件（ELF、Mach-O、COFF）、按 triple 注册后端（现在 mlirtarget 的 `object/`、`Backend`） | `src/object/`（对应 LLVM 的 MC / Object） |
| `*-to-llvm` 降级（MLIR 方言 → llvm 方言）：`src/passes/`、`src/patterns/`、`src/targets/llvm/`（类型转换、memref 描述符、签名、libcall）、`src/transform.rs`、`src/registry.gen.rs` | 迁出到 mlirpass 的 `conversion/`（按第二阶段的结构） |

mlirllvm 不依赖 mlirformat、mlirpass；`target.*` feature 只留 CPU 目标（`target.x86_64` 等）。

```text
crates/mlirllvm/
  src/
    lib.rs          # crate 属性、mod 声明、pub use
    ir/             # LLVM IR：类型、常量、指令、函数、模块；读写 .ll
    intrinsics/     # intrinsic 的定义与扩展
    opt/            # -O0 .. -O3：LLVM IR 上的优化 pass 与各级 pipeline
    codegen/        # 指令选择、寄存器分配、编码、stencil
    object/         # 目标文件格式、按 triple 注册后端
    main.rs         # llc 式的二进制：读 .ll，-O0..-O3、--mtriple，输出目标文件
  scripts/isel.py  isel_dag.py     # 从 LLVM 的 td 生成指令选择表（保留）
  tests/
```

#### 优化：`src/opt/`

`-O0` 到 `-O3` 是 LLVM 的功能，在 mlirllvm 里对 LLVM IR 自己实现，对应 LLVM 的 `opt` 与 `PassBuilder` 的各级 pipeline：

- 每个优化 pass 一个文件（`mem2reg.rs`、`sroa.rs`、`instcombine.rs`、`simplifycfg.rs`、`sccp.rs`、`gvn.rs`、`licm.rs`、`inline.rs` ……），
  文件里有单元测试；`opt/mod.rs` 定义各级 pipeline（顺序参照 LLVM 23.1.5 的默认 pipeline）。
- 现在用的 mlirpass 的 pass（`optimize.rs` 的 `OptLevel::pipeline`）不再用于 LLVM IR；`OptLevel` 搬到 mlirllvm。
- 单元测试的期望来自 LLVM 23.1.5 的 `opt -passes=<pass>` 输出（同一个构建目录中的 `opt`）。
- pass 也接 moremath 的执行器：按函数拆成任务，结果与执行器无关。

#### intrinsic：`src/intrinsics/`

```text
crates/mlirllvm/src/intrinsics/
  mod.rs              # intrinsic 的扩展机制：Intrinsic trait、Intrinsics 注册表
  memcpy.rs           # 一个 intrinsic 一个文件
  memmove.rs
  sadd_with_overflow.rs
  ...
  <目标>/             # 只属于某个目标的 intrinsic，在 feature target.<目标> 下（如 aarch64/neon_saddv.rs）
```

**`mod.rs`：整个 intrinsic 的扩展**

- `Intrinsic` trait：
  - 名字，以及重载时名字后缀的规则（`llvm.memcpy.p0.p0.i64` 中 `.p0.p0.i64` 由参数类型决定）；
  - 签名：参数和返回值的类型（含重载类型），读入时据此检查调用是否合法；
  - 属性：内存效果、是否会返回、是否可以投机执行（对应 `Intrinsics.td` 中的 `IntrNoMem`、`IntrWillReturn` 等），`src/opt/` 据此做优化；
  - 降级：codegen 的合法化阶段怎么处理它——变成 libcall（`memcpy`、libm）、展开成普通指令、或者在目标有对应硬件指令时保留给指令选择。
- `Intrinsics` 注册表：名字 → `Intrinsic`。不是全局变量；由 mlirllvm 的 `Registry` 持有，读 `.ll`、opt、codegen 都从它查。
- 扩展：目标（`codegen/<目标>`）和外部插件通过 mlirllvm 的 `Plugin` 注册自己的 intrinsic。
- 读 `.ll` 时遇到注册表里没有的 intrinsic（`declare` 一个以 `llvm.` 开头的函数而不认识）直接报错，与 MLIR 一侧“未注册的 op 就是错误”一致。

**每个 intrinsic 一个文件**

- “一个 intrinsic”按 LLVM 的 intrinsic ID 算（`Intrinsics.td` 中的一个 `def`）：`llvm.memcpy` 是一个（类型重载不另算），
  `llvm.sadd.with.overflow`、`llvm.uadd.with.overflow` 是两个。文件名是去掉 `llvm.` 后把 `.` 换成 `_`。
- 文件里放这个 intrinsic 的 `Intrinsic` 实现和单元测试（覆盖所有情况：每种重载类型、每个降级分支、签名不合法时的报错）。
- **已有的 intrinsic 全部迁过来**：现在 `codegen/legal/lower.rs` 的 `intrinsic()`、`hw_math`、`libm` 表里处理的每一个都要有自己的文件，
  包括：`memcpy`、`memmove`、`memset`、`lifetime.start` / `lifetime.end`、`assume`、`expect`、`is.constant`、`objectsize`、
  `prefetch`、`sideeffect`、`donothing`、`invariant.*`、`experimental.noalias.scope.decl`、`dbg.*`、`va_start`、`va_copy`、`va_end`、
  `stacksave`、`stackrestore`、`threadlocal.address`、`trap`、`debugtrap`、`ubsantrap`、`fmuladd`、`fma`、`abs`、`smin`、`smax`、
  `umin`、`umax`、`ctpop`、`ctlz`、`cttz`、`bswap`、`fshl`、`fshr`、六个 `*.with.overflow`、四个 `*.sat`、`vector.reduce.*`、
  浮点数学（`sqrt`、`fabs`、`floor`、`ceil`、`trunc`、`round`、`roundeven`、`rint`、`nearbyint`、`minnum`、`maxnum`、`minimum`、
  `maximum`、`minimumnum`、`maximumnum`、`copysign`、`sin`、`cos`、`tan`、`asin`、`acos`、`atan`、`atan2`、`sinh`、`cosh`、`tanh`、
  `exp`、`exp2`、`exp10`、`log`、`log2`、`log10`、`pow`），以及目标专属的 `aarch64.neon.saddv` / `uaddv`。确切清单由迁移脚本
  从现有代码中列出，写进“第三阶段记录”。
- 现在明确不支持的（`eh.*` 异常处理）也建文件，降级返回“不支持”的错误，而不是落到兜底分支。
- 签名和属性的参照：用 `llvm-tblgen --dump-json` 从 llvm-project 23.1.5 的 `llvm/include/llvm/IR/Intrinsics*.td` 导出参照文件
  （只能用工具重新生成）。每个 intrinsic 文件中的签名和属性与参照一致。参照只用来核对，不用来生成代码。

### 3B mlirtarget：导出包

#### 职责

`crates/mlirtarget` 是**核心的导出包**：把 mlirformat 的 IR 转成字节和输出值。

- **不跑 pass**：没有 `#[pass]`、`PassManager`、pattern、降级；需要先降级的，由调用方先用 mlirpass 降好。
- **只依赖 mlirformat**（和 moremath、serde 等基础库）：输入是 mlirformat 的 IR（`Module` 和类型化 op），不是 mlirpass 的 `Body`；
  不依赖 mlirpass，也不依赖 mlirllvm——LLVM IR 以 `.ll` 文本输出。

| 输出 | 输入 | 参照 |
|---|---|---|
| LLVM IR（`.ll` 文本） | llvm 方言（及 nvvm / rocdl 等能翻成 LLVM IR 的方言） | `mlir-translate --mlir-to-llvmir` 23.1.5 |
| SPIR-V 二进制 | `spirv.module` | `mlir-translate --serialize-spirv` 23.1.5 |
| GLSL 源码（glsl target） | spirv 方言（`spirv.module`） | 用 Vulkan / OpenGL 实际运行结果核对 |
| GPU 机器码（agx、apple9、rdna2 …） | 上游方言的 IR（见下） | 用实际硬件或驱动运行结果核对（现有 `tests/agx`、`tests/rdna2` 等的做法） |

**target 只从 MLIR 方言出发**：每个 target 的输入是上游方言的 IR。target 之间的转换（例如 SPIR-V 二进制 → GLSL、GLSL → SPIR-V）
和反向读取（把某种 target 的产物读回 IR）暂时不在设计范围内。现在的 `SpirvGlsl` 作为“SPIR-V 转 GLSL”的组件删除，
GLSL 输出改为 `src/targets/glsl/`：spirv 方言 → GLSL 源码。

每种输出一个目录；每个方言的 op 怎么导出，放在 `<输出>/<方言>/` 下，一个 op 一个文件（与 mlirformat、mlirpass 一致），文件里有单元测试，
期望来自上表的参照。

#### GPU 指令集：上游有方言的就是方言，没有的就是 target

- 上游 MLIR 23.1.5 有对应方言的（`amdgpu`、`rocdl`、`nvvm`、`nvgpu`、`xegpu`、`xevm`、`spirv`、`gpu`），它们是方言，在 mlirformat。
- 上游没有的（现在 mlirtarget `src/dialects/` 中的 `agx`、`apple9`、`rdna2`、`image`、`isa`）**不再是方言**：不定义 `#[mlir::op]` /
  `#[mlir::dialect]`，改为 mlirtarget 的 **target**（`src/targets/<gpu>/`）。一个 target 读上游方言的 IR，自己完成指令选择和编码，
  输出机器码、命令流或镜像；内部用自己的数据结构表示指令，不是 MLIR op。
- 现在 `src/binary/` 的写出代码、`tools/agxgen`、`tools/rdna2gen` 与 `data/`（由 Mesa 数据生成指令表）随各自的 target 走。
- target 可以经 mlirtarget 的 `Plugin` 从外部注册（与 mlirllvm 的 CPU 后端类似）。

#### 要搬走的

| 内容 | 现在 | 去处 |
|---|---|---|
| 命令行程序 `mlirpass`（`src/main.rs`，跑 pass） | mlirtarget | mliruno 根包的 `src/main.rs`（见下一节） |
| 动态加载插件（`plugin::load`、`--load-plugin`、`build.rs` 的 `PLUGIN_ABI`、`HostAlloc`） | mlirtarget | **删除**（用户 2026-12-04：只保留静态组合，见第四阶段） |
| `Backend` / `Backends`、`object/`（ELF、Mach-O、COFF） | mlirtarget | mlirllvm 的 `src/object/`（3A） |
| `passes()`、`interfaces()`、`registry.gen.rs` | mlirtarget | 删除 |
| `GlslReader`（读 GLSL 源码成 IR） | mlirtarget | 删除（反向读取不在设计范围内） |
| 要跑 pass 的测试：`tests/passes.rs`、`tests/vulkan.rs`、`tests/gl.rs`、`tests/spirv_glsl.rs` | mlirtarget | mliruno 根的 `tests/` |

### 命令行程序：根包的 `main`

现在的命令行程序是 mlirtarget 的 `src/main.rs`（二进制名 `mlirpass`），身兼 `mlir-opt`、`mlir-translate`、`llc` 三职，
还认 `.ll`、`.bc`、`.mlirbc` 输入。按新边界改为：

- **位置**：mliruno 根包的 `src/main.rs`（`[[bin]]`）。根包本来就依赖全部 crate；jemalloc 随它搬来。动态加载插件
  （`--load-plugin`、`--load-pass-plugin`、`--load-dialect-plugin`、`PLUGIN_ABI`）删除，不搬。
- **只做两件事**，分别对应上游的两个工具（用子命令或程序名区分）：
  - `mlir-opt`：读 MLIR 文本，跑 pass（mlirpass 的 `Invocation`），输出 MLIR 文本。参数与 `mlir-opt` 23.1.5 一致
    （`--pass-pipeline`、`--split-input-file`、`-verify-diagnostics`、`--mlir-print-op-generic` 等）。
  - `mlir-translate`：读 MLIR 文本，用 mlirtarget 导出：`--mlir-to-llvmir`（`.ll`）、`--serialize-spirv`，以及 glsl target、
    GPU target。参数与 `mlir-translate` 23.1.5 一致。
- **不再做**：读 `.ll` / `.bc` / `.mlirbc`；`--emit=obj|llvm|bc|mlirbc`、`--target`、`-O0..-O3`。`.mlirbc` 和 `.bc` 已删除；
  `.ll` → 目标文件（`llc` 的功能）归 mlirllvm，由 mlirllvm 自己的二进制提供（它只依赖 moremath）。
- 用到它的验收脚本（`scripts/accept` 的 M1–M4）、`benches/`、`fuzz/` 相应改为：MLIR 的路径是“根包 `opt` → 根包 `translate --mlir-to-llvmir`
  → mlirllvm 的二进制”，`.ll` 的路径直接用 mlirllvm 的二进制。

### 删除 mlirbytecode

`crates/mlirbytecode` 整个删除。它现在的内容去向：

| 内容 | 去处 |
|---|---|
| `types/llvmir/` 中读写 `.ll` 文本 | mlirllvm 的 `src/ir/`（3A） |
| `types/llvmir/export.rs` 中 llvm 方言 → LLVM IR | mlirtarget（3B），输出 `.ll` 文本 |
| `types/spirv/` 中写 SPIR-V 二进制 | mlirtarget（3B） |
| `types/glsl/`：GLSL 源码读写 | 删除；GLSL 输出由 mlirtarget 的 glsl target 负责（从 spirv 方言） |
| `Binaries`、`Read`、`Write`、`Plugin`、`Registry` | 删除；导出格式的注册用 mlirtarget 的 `Registry` |
| LLVM IR → llvm 方言（`import.rs`）、bitcode（`.bc`）、MLIR bytecode（`.mlirbc`，读和写）、读 SPIR-V 二进制 | 本阶段不迁移，随 mlirbytecode 删除；以后需要时另行加入。删掉的功能列进“第三阶段记录” |

随之：根 `Cargo.toml` 的 workspace 成员和 `[workspace.dependencies]`；mlirpass、mlirllvm、mlirtarget 中对它的依赖和
`target.spirv` 的 `dep:mlirbytecode`；根 `tests/bytecode/`、`scripts/mlirbc_fixtures.py`；命令行程序的 bytecode 输入识别、`--emit=bc`。
原来读回比较的 SPIR-V 测试改为与 `mlir-translate --serialize-spirv` 的字节比较。

### 验收

验收脚本：`scripts/accept/p3a.sh`（mlirllvm）、`scripts/accept/p3b.sh`（mlirtarget）、`scripts/accept/p3.sh`（两者加删除 mlirbytecode 后的整体）。

**P3A-1 结构与依赖**

- mlirllvm 的 `Cargo.toml` 不依赖 mlirformat、mlirpass、mlirbytecode；`src/` 中不出现 `mlirformat::`、`mlirpass::`、`Body`、llvm 方言 op 的类型。
- `src/passes/`、`src/patterns/`、`src/targets/`、`registry.gen.rs` 不存在；`src/ir/`、`src/intrinsics/mod.rs`、`src/opt/`、`src/object/` 存在。
- mlirllvm 的二进制读 `.ll` 输出目标文件，M1、M3、M4 的 `.ll` 路径直接用它。

**P3A-2 intrinsic**

- 迁移清单中的每个 intrinsic 在 `src/intrinsics/` 下恰好有一个文件，文件名符合规则；每个文件有单元测试。
- codegen 中不再按 intrinsic 名字的字符串分支（没有 `intrinsic()` 那样的 `match head`）；处理 intrinsic 只通过 `Intrinsics` 注册表。
- 每个 intrinsic 的签名、属性与 `Intrinsics.td` 的参照文件一致。
- 读 `.ll` 时未注册的 intrinsic 报错；测试覆盖这一点。
- 扩展：mlirllvm 的测试中经 `Plugin` 注册一个新 intrinsic（不新建 crate），含它的 `.ll` 能编译成目标文件并运行出正确结果。

**P3A-3 入口是 LLVM IR**

- 读 `.ll` 的代码路径上没有 MLIR：不出现 `MlirOpt`、`to_mlir`。
- 写 `.ll` 再读回，得到相同的 IR（打印结果逐字节相同）。
- `tests/e2e` 语料（clang 对每个程序 `-O0`、`-O2` 产生的 `.ll`）全部能读入。

**P3A-4 优化**

- 每个 opt pass 有单元测试，期望与 LLVM 23.1.5 `opt -passes=<pass>` 的输出一致（脚本核对）。
- `-O0` 到 `-O3` 都不经过 mlirpass；`benches/` 中 pipeline 一组（clang `-O0` 的 IR 经我们的 `-O2`）的结果不比本阶段开始时的基线慢。
- 每个 pass 在 `ThreadSingle` 和 `ThreadMulti` 下输出相同。

**P3A-5 机器码不回退**

- M1（目标文件、llvm-objdump 能解码、与 C 参照链接运行一致）、M3（全部语料在各目标、`-O0` 到 `-O3` 下运行结果与参照逐字节相同）、
  M4（ABI 一致性）的数字不低于本阶段开始时的基线；`cargo test -p mlirllvm --test machine_code` 通过。
- mlirllvm 零警告；每个 `target.<cpu>` feature 单独打开能构建。

**P3B-1 依赖与职责**

- mlirtarget 的 `Cargo.toml`（含 dev-dependencies）只依赖 mlirformat、moremath 和基础库，不依赖 mlirpass、mlirllvm、mlirbytecode。
- `src/` 中不出现 `#[pass]`、`PassManager`、`Body`、`Rewriter`、`mlirpass::`；没有 `registry.gen.rs`、`main.rs`、`[[bin]]`。
- 没有任何 `#[mlir::op]` / `#[mlir::dialect]`；`agx`、`apple9`、`rdna2`、`image` 在 `src/targets/` 下作为 target 存在。

**P3B-2 导出与参照逐字节一致**

- LLVM IR：上游 `mlir/test/Target/LLVMIR` 中 `mlir-translate --mlir-to-llvmir` 的用例，输出与 `mlir-translate` 23.1.5 逐字节相同；
  不支持的列进排除清单（附原因），条数写进“第三阶段记录”。
- SPIR-V 二进制：`tests/corpus/spirv/` 的每个 chunk，字节与 `mlir-translate --serialize-spirv` 相同。
- 参照工具：本机目前只有 `~/llvm-project/build-mlir/bin/mlir-opt`，需要在同一构建目录补构建 `mlir-translate`（`MLIR_TRANSLATE` 环境变量指定）。

**P3B-3 GPU target**

- 每个 GPU target 现有的测试（`tests/agx`、`tests/apple9`、`tests/rdna2` 等）在改为 target 后仍然通过。

**P3B-4 单元测试与并行**

- 每个导出 op 的文件都有单元测试，覆盖这个 op 导出的所有情况（规则同第一阶段），期望由 `scripts/accept/unit_ref.py` 交给参照工具核对。
- 导出入口带执行器参数（`X: moremath::Executor + Sync`，不加 `_in` 变体）；按顶层 op 拆成任务；用 `ThreadSingle` 和 `ThreadMulti`
  （1、2、4、16 个线程）导出的字节完全相同。

**P3-1 整体**

- `crates/mlirbytecode/` 不存在，仓库中没有对它的引用。
- 命令行程序在根包 `src/main.rs`，只有 `mlir-opt` 与 `mlir-translate` 两部分，不认 `.ll` / `.bc` / `.mlirbc`，没有 `--emit`、`--target`、`-O`；
  mlirllvm 有自己的二进制完成 `.ll` → 目标文件。
- 从 MLIR 来的路径（根包 `opt` 降级 → 根包 `translate --mlir-to-llvmir` → mlirllvm 的二进制编译）通过 M1、M3、M4；
  `scripts/accept` 的各个门不低于本阶段开始时的基线；`tests/` 中搬过来的集成测试通过。

### 待确认

（暂无。）

### 第三阶段记录

（迁移的 intrinsic 清单、删除的功能、基线数字、排除清单条数、验收结果，在本阶段过程中填写。）

**合并删除（jw238-47，2026-12-04）**

- 搬代码（脚本，`--check <提交>` 逐字节核对）：
  - `scripts/restructure/p3_merge_bytecode.py`（`603cd4b3`）：mlirbytecode 的 llvm 方言 → `.ll`（`llvmir/export.rs`）进
    mlirtarget 的 `src/targets/llvmir/`；SPIR-V 写出（`spirv/{mod,write,tables.gen}.rs`）进 `src/targets/spirv/`；`Pool` / `Write`
    进 `src/format.rs`；`spirv_tables.py` 进 `crates/mlirtarget/scripts/`；SPIR-V 写出测试与 250 个 `mlir-translate --serialize-spirv`
    参照 `.spv` 进 `tests/spirv_serialize/`。其余整个删除。
  - `scripts/restructure/p3_mlirtarget_split.py`（`ebd95188`）：命令行 `src/main.rs` 进根包；要跑 pass 的测试（`passes.rs`、
    `vulkan.rs`、`spirv_glsl.rs`、`common/`、`support/`）进根 `tests/`；删 `build.rs`（`PLUGIN_ABI`）、`sampleplugin/`、
    `tests/plugin.rs`、`scripts/plugin.sh`、`src/object/`（与 mlirllvm 的 `src/object/` 重复）、`src/registry.gen.rs`。
- 手工修改（`923fae72`）：mlirtarget 只依赖 mlirformat、moremath 和基础库；`Binaries` 改为只写的 `Writers`（`builtin()`：
  `llvm-ir`、`spirv`、`glsl`、三个 GPU 的写出）；`SpirvGlsl` 从 mlirpass 的 `Emit` 改为 `Write`；`Plugin` / `Registry` 只加写出格式，
  静态组合；没有 `Host`、`Backend` / `Backends`。根包 `src/main.rs`：`mliruno opt`（mlir-opt）与 `mliruno translate`
  （`--mlir-to-llvmir`、`--serialize-spirv`，另加 `--spirv-to-glsl`），在 `cli` feature 后面。
- **删除的功能**（以后需要时另行加入）：MLIR bytecode（`.mlirbc`）读和写；LLVM bitcode（`.bc`）读和写；`.ll` → llvm 方言
  （`import.rs`、`to_mlir`，mlirllvm 自己读 `.ll`）；读 SPIR-V 二进制（`SpirvReader`）及读回比较的测试（`*.rt.spv`、`*.read.mlir`、
  `fixtures/unstructured`）；`Binaries` 的读取一侧；根 `tests/bytecode/` 与 `scripts/mlirbc_fixtures.py`；`examples/ll2mlir.rs`；
  命令行的 `.ll` / `.bc` / `.mlirbc` 输入、`--emit=obj|llvm|bc|mlirbc`、`--target`、`-O0..-O3`、`--load-plugin` /
  `--load-pass-plugin` / `--load-dialect-plugin`；运行时加载插件（`plugin::load`、`plugin!`、`HostAlloc`、`PLUGIN_ABI`）。
- 未完成（不在本次范围）：mlirtarget 的 `src/dialects/`（agx、apple9、rdna2、image、isa 仍是 `#[mlir::op]` 方言）改为 target；
  导出入口改为读 `SSA`（mlirtarget 仍写在 mlirformat 0.13.1 的 `Ir` / `Operation` 上）；根 `opt` 等 mlirpass 的 pass 运行入口
  （`Invocation`）移植好后才能构建；mlirpass `legacy/` 中
  SPIR-V pass 用到的 `EnumSpec` / `OpSpec` 与 `SpirvBinary`（第二、四阶段移植时处理）。
- `scripts/accept/m2.sh` 的 `.ll` 路径改用 mlirllvm 的二进制（`-S`，LLVM 23 的 `opt` 校验）、去掉 bitcode，mlirbytecode 的 llvmir
  测试换成 mlirllvm 的 `ll_corpus`（jw238-59，`0e7fe3a5`）。

---

## 第四阶段：mlircontext 是 IR 核心（`SSA` 与 op 集合）

### 目标

新增 crate `crates/mlircontext`，对应上游的 `mlir/IR`（Operation / Value / Block / Region、op 的定义、方言的组织）。它提供两样东西：

- **`SSA`**：唯一的一份 IR，可读可改，带 use-def。解析直接建 `SSA`，打印、校验、变换、导出都直接用 `SSA`。
- **op 集合**：一个 enum，列出一个程序认识的全部 op。它就是“注册表”：认识哪些方言、每个 op 有哪些能力，都由这个类型在
  编译期决定。不同的 op 集合类型，就是 Context 的不同实现。

**不用动态派发和反射**（总则）：没有 `dyn Op`，没有 `TypeId` / `Any` / downcast，没有按类型或按名字查的运行时注册表，也没有
运行时加载的插件。

mlirformat、mlirpass、mlirtarget 都建在它上面；mlirllvm 不涉及（它不依赖 MLIR）。

### 现在的问题

**IR 有三份，只有一份带 use-def：**

| 表示 | 位置 | 定义（def） | 使用（use） | 可变 | 谁在用 |
|---|---|---|---|---|---|
| `Module` + `Ir` + `Operation` | mlirformat `ir.rs` | 只有 id | 无 | 否 | parser 产出，printer 读取 |
| `Index`（`DenseOp/Value/Block/Region`） | mlirformat `ir.rs` | 有 | 无 | 否 | mlirtarget 的导出器 |
| `Body` | mlirpass `ir.rs`（3111 行） | 有 | 有 | 是 | 所有 pass |

读一个文件要经过 文本 → `Module` → `Body::import` → `Body`，打印时再 `to_module` 转回去。

**`Body` 里 operand 存了两份**：一份在 op 结构体的字段里，一份在 `ValueData.uses` / `OpNode.slots` 里。每次修改都要靠
`relink`、`regrouped`、`remade`、`remade_with`、`reset_op`、`set_operand_groups` 来同步两边。另外，撤销日志（`Journal`）、
分段并行（`Seg` 的 `born/saved/outer`、`lend/unlend`、`Outside`）、符号表缓存、诊断、`Ctx`、方言专用的辅助函数
（`const_int`、`fold_memref_cast`）也都挂在 `Body` 上。

**op 的存放和分派全是动态的**（写本节时的统计）：

| 用法 | mlirformat | mlirpass |
|---|---|---|
| `Box<dyn Op>` / `dyn Op<` | 8 / 21 | 174 / 185 |
| 按类型 downcast（`typed::<T>`、`typed_mut::<T>`、`is::<T>`） | — | 665 |
| interface 查询（`iface::<>`、`with_iface::<>`、`implements::<>`） | — | 79 |
| 往 `(op TypeId, interface TypeId)` 表里注册（`implement!`） | — | 233 |
| `TypeId`、`type_key`、`static_key` | 32 | 82 |

此外 mlirtarget 有 dlopen 动态加载插件。

**注册表拆在四处**：

- mlirformat 的 `MlirOpt`：方言、op 模板（函数指针表）、format 缓存、`custom<>` 指令、`DialectRules`；
- mlirpass 的 `Interfaces`：mlirpass 自己的 `Dialect` 列表、`Implementations`、`Any` 扩展槽；
- mlirpass 的 `Ctx { opt, interfaces }`；
- mlirpass 的 `Registry { format, passes, interfaces }`。

最终由 mlirtarget 的 `Host` 拼起来。两个 `Dialect` trait 之间只靠 namespace 字符串对应。

**interface 接不上**：mlirformat 0.13.1 只剩 `as_interface`，它只能由定义 op 的 crate 生成；mlirpass 的 233 个实现靠
interface trait 上的 `C: Context` 参数加局部类型 `BodyCx` 才绕过孤儿规则。这个参数存在，只是因为 IR 在 mlirpass，
mlirformat 看不到它。

### 依赖方向

```text
moremath ← mlircontext ← mlirformat ← mlirpass
                      ↖──────────────── mlirtarget（读 SSA 导出）
mlirllvm：独立
```

- mlircontext 只依赖 moremath 和第三方 crate（smallvec 等），**不依赖 mlirformat**。
- mlirllvm 不在本阶段范围内（用户 2026-12-04：不管它），它内部的 trait object 照旧。
- mlirformat、mlirpass、mlirtarget 依赖 mlircontext 的发布版本（`=0.1.x`），规则同总则。

### mlircontext 里有什么

| 内容 | 来自 | 对应上游 |
|---|---|---|
| id（`OpId`、`ValueId`、`BlockId`、`RegionId`）、`Str`、`Type`、`Attribute`、`NamedAttr`、`FunctionType` 等 IR 数据 | mlirformat `ir.rs` | `mlir/IR` 的 Types / Attributes |
| **`SSA<O>`** | mlirpass `Body` 的核心部分，加上 mlirformat 的 `Ir` / `Index` | `Operation`、`Value`、`Block`、`Region` |
| `Op` trait（静态：关联常量和普通方法，不做 trait object）、`OpSpec`、`Traits`、`Effects` | mlirformat `op.rs` | `OpDefinition`、`OperationName` |
| **`Registry` trait 与 `Contains<T>`**：注册表（op 集合）要满足的接口，`SSA` 用到的只有这些 | 新增，取代 `MlirOpt`、`Interfaces`、`Ctx` | `MLIRContext`、`DialectRegistry` |
| （mlircontext 没有宏：op、方言、注册表三个宏都在 mlirformat，用户 2026-12-04） | — | — |

各个 interface trait 的声明不在 mlircontext，而是在定义它的 crate（见下文“interface”）。

### op 集合

**一个方言一个 enum，所有叶子变体统一用 `Box`**。方言只在一处声明：mlircontext 的 `#[dialect("ns", ops = [...])]`（用户
2026-12-04：只留一个 dialect 宏）。它生成的 enum 就是方言本身，命名为 `<名字>Dialect`，并带上命名空间（`Dialect::NAMESPACE`）；
列出的 op 名字不在该命名空间下时编译不过。mlirformat 的 `#[mlir::dialect]` 和方言结构体在第 2 步删除，方言级校验改为在
这个 enum 上 `impl VerifyDialect`：

```rust
#[mlir::dialect("cf", ops = [Br<'a>, CondBr<'a>, Switch<'a>, Assert<'a>])]   // mlirformat 的宏，声明方言的唯一地方
pub enum CfDialect {}
// 生成：enum CfDialect { Br(Box<Br>), CondBr(Box<CondBr>), Switch(Box<Switch>), Assert(Box<Assert>) }
```

**注册表是由方言 enum 组成的 enum，只有一层**（`#[mlir::registry]`；用户 2026-12-04：只有 op、方言、注册表三个概念，没有“方言集合”，trait 叫 `Registry`）。**没有 `UpstreamOp` 这个类型**
（用户 2026-12-04：“它只是一个便利宏”）：上游的方言由便利宏（`mlirformat::mlir::upstream`；哪些方言打开了，由 mlirformat 的 `dialect.<name>` feature 转发给 mlirformat-macros 的同名 feature 决定）逐个写成使用方 enum 的变体，每个变体只在
对应的 `dialect.<name>` feature 打开时写出；集合里只放方言 enum，不放另一个集合。

```rust
#[mlirformat::mlir::upstream]             // 便利宏：写出 Cf(CfDialect)、Arith(ArithDialect) …… 打开了的上游方言
#[mlir::registry]
enum Ops { Mine(MyDialect) }          // 没有自己的方言时就是空的
```

- 叶子统一 `Box`：方言 enum 是 tag 加一个 `Box`，两个机器字；op 集合再加一个 tag，三个机器字（用户 2026-12-04：保持叶子
  `Box`，放宽大小）。大小不随最大的 op 结构体变大；移动 op 不复制结构体。
- `Registry` 提供：op 名、`OpSpec`（含 traits、effects）、克隆、比较，以及集合中全部 op 的 `OpSpec` 列表（`specs()`）。
  按名字取 op 的地方（解析）由读的一方从 `specs()` 建自己的索引；构造对应变体由 mlirformat 的 `Ops` 派生按索引生成 `match`。
  （方言 enum 由 `ops = [...]` 的类型列表生成，宏看不到各 op 的名字，所以不能生成按名字字符串的 `match`。）
- `Contains<T>`：`O` 里有 op `T`。`ssa.get::<T>(op)`、`ssa.get_mut::<T>(op)`、`ssa.create(T { .. }, ..)` 都靠它，内部是
  `match`。方言 enum 直接实现它；注册表经 mlirformat 的 `Leaf`（op 所属的方言 enum）和 `Embed<D>`（注册表里有方言 `D`）由一个
  blanket 实现得到，不需要知道方言里有哪些 op。pattern 用到的 op 不在集合里时，**编译不过**；feature 的边界因此由类型系统检查。
- **方言依赖**（`dependents`，如 nvgpu → nvvm → llvm）由 Cargo feature 的依赖表达；`DialectTraits.dependents` 删除，
  改由一个测试检查 feature 依赖与上游 td 的 `dependentDialects` 一致。
- **外部方言只做静态组合**：使用方在自己的 op 集合里加上自己方言的变体（见上），派生宏生成各 trait 的委托；上游的
  parser、printer、verifier 和 pass 在这个集合上照常可用。
- 不再有 `MlirOpt`、`Template`（op 的函数指针表）、`Plugin`、`Registry`、`Host` 这一类运行时注册表。

### `SSA<O>`

**核心**：值有定义点和使用列表；op 有序地放在 block 里，block 在 region 里，region 属于 op。`O` 是 op 集合，op 按值存在
`SSA` 里（叶子已经是 `Box`）。

- **operand、result、successor、region 只存在 `SSA` 里。** op 结构体只保存属性和 property；`#[mlir::op]` 生成的带类型
  访问器从 `SSA` 读写 operand 等（例如 `CondBr` 的 `true_dest`），op 结构体不再有 `ValueId` / `BlockId` / `RegionId`
  字段。改 operand 不再需要重建 op 结构体。
- **建立和修改**：建 op、插入、移出、splice、删除、`set_operand`、替换所有使用（RAUW）、加 block 和参数、克隆（带映射）。
- **查询**：定义 op、使用列表、父 op/block/region、block 内的前后关系、遍历（前序、后序）。
- **并行**：
  - 可以把一个 isolated op 的子树拆成独立的 `SSA`，处理完再合并回来（现在的 `lend/unlend`）；
  - 并行解析出来的几块也用同样的办法合并；
  - 不论用哪个执行器，结果都相同。
- **撤销和增量校验不进 `SSA`**：所有修改经过 mlirpass 的 rewriter，由 rewriter 自己记录（与上游一致）。`SSA` 不提供回调
  接口，也就不需要 trait object。
- **不在 `SSA` 里的东西**：诊断（由调用方传入的收集器负责，类型在 mlircontext 中定义）、符号表缓存（在 mlirpass）、
  方言专用的辅助函数（放到对应的 interface 或方言）、alias 和文件级 metadata。
  - alias 只是语法：解析时展开，打印时按 `mlir-opt` 的规则重新生成；
  - dialect resource 由 `SSA` 自己保存（上游放在 context 里，这里没有运行时 context）。
- 没有“未注册 op”的兜底：名字不在 `O` 里就是解析错误。通用形式（`"x.y"(...)`）只是打印的一种写法，不是另一种 op 表示。

### interface

**interface 是普通 trait，谁定义 trait 谁实现**：

- **描述 op“是什么”的**（`BranchOpInterface` 的读方法、`RegionBranchOpInterface`、`InferTypeOpInterface`、memory effect、
  符号等）：trait 在 mlirformat 定义，也在 mlirformat 实现，写在 op 文件里（第一阶段的分工不变）。
- **涉及 pass 过程的**（fold、canonicalization pattern、常量物化、bufferize、inline 的改写、ConvertToLLVM / ConvertToEmitC
  等）：trait **由 mlirpass 定义**，在 mlirpass 给 mlirformat 的 op 实现。本地 trait 给外部类型实现，孤儿规则允许。

**enum 这一层的派发由宏生成 `match`**：

```rust
// op 这一层：普通的 trait 实现，写在 op 文件里
impl BranchOpInterface for CondBr { fn successor_operands<O: Registry>(&self, ssa: &SSA<O>, op: OpId, i: u32) -> SuccessorOperands { .. } }

// enum 这一层：生成的，返回 Option；没有实现的 op 走 `_ => None`
impl BranchOps for CfDialect { fn successor_operands<O: Registry>(&self, ssa: &SSA<O>, op: OpId, i: u32) -> Option<SuccessorOperands> { .. } }
```

- 每个方言在自己的 `mod.rs` 里列出“哪个 op 实现了哪个 interface”，由过程宏生成 enum 层的 `match`。mlirformat 的列表由
  mlirformat 的宏生成，mlirpass 的列表由 mlirpass 的宏生成。列了但没写 `impl` 就编译报错；写了 `impl` 但没列，由验收脚本查出。
  不用 `macro_rules!` 包这些过程宏（总则）。
- op 集合上的实现由派生宏委托给各个方言 enum。
- **只读的方法**取 `&self` 和 `&SSA<O>`；**修改 IR 的方法**是关联函数，取 `&mut SSA<O>`（或 rewriter）和 `OpId`，自己用
  `get::<Self>` 读 op。这样不会出现“借着 `SSA` 里的 op 又去改 `SSA`”的借用冲突，也不用现在 `with_iface` 那种先克隆 op 的做法。
- pass 需要哪些能力，写在泛型约束上：`fn run<O: Registry + BranchOps + Effects>(ssa: &mut SSA<O>, ..)`。
- 不再有 `OpInterface` 基类、`as_interface`、`Want`、`cast`、`Implementations`、`implement!`、`C: Context` 参数、`BodyCx`。

### pass 管线

> 用户 2026-12-04：interface 和 pass 都不用函数指针派发（函数指针也是动态派发）；mlirpass 不在 registry 上加派生宏。

- **pass 是类型**：`trait Pass<'a, O, X>`，常量 `NAME`、`ANCHOR`、`OPTIONS`，方法 `run(&mut SSA<'a, O>, OpId, &Options, &X)`。
- **pass 集合也是类型**：`()`、`(P, Rest)`、`BothPasses<A, B>`（`trait PassSet`）。上游与方言无关的 pass 是 `Transforms`，
  使用方的集合写成 `BothPasses<上游的, 自己的>`，不需要宏。
- **集合与顺序无关**：`--pass-pipeline` 是运行时的字符串，pass 按名字在集合里查找；集合里名字唯一（`check_unique`），
  所以集合怎么排列、怎么组合，结果都一样。这是唯一一处运行时按名字选择，查找是对静态类型列表逐个比较，编译期单态化，
  不存函数指针，也不需要反射。
- `PassManager<O, X, P, V>` 只记 pipeline 写的 pass 名和选项，运行时经 `P` 派发；每个 pass 之后的校验也是类型（`trait Verify`）。
- **pattern 同理**：`trait Pattern`（`NAME`、`BENEFIT`、`matches`、`apply`），集合 `()`、`(P, Rest)`、`BothPatterns<A, B>`；
  驱动尝试的顺序由 `Selection` 决定：按 benefit、再按名字，与集合的书写顺序无关。

### 各 crate 的变化

| crate | 删除 | 改为 |
|---|---|---|
| mlirformat | `MlirOpt`、`Template`、`Plugin`、mlirformat 自己的 `Dialect`、`Module`、`Ir`、`BlockNode`、`Index` 与 `Dense*`、`Operation`（作为 IR 表示）、`Op` 上为 trait object 准备的方法（`build`、`interfaces`、`type_key`、`clone_box`、`eq_dyn` 等）、`OpInterface` / `Want` / `cast` / `Interface`、`Context` trait 与 interface 的 `C` 参数 | parse 直接产出 `SSA<O>`，print 和 verify 读 `SSA<O>`；方言 enum 与写出上游方言变体的便利宏；语法和校验是 `O` 上的 trait（`Ops` 派生）；`#[mlir::op]` 生成的结构体不含 operand / successor / region 字段 |
| mlirpass | `Body`、`Ctx`、`BodyCx`、`Interfaces`、mlirpass 自己的 `Dialect`、`Plugin` / `Registry`、`import` / `to_module` / `Export`、`relink` 一类同步代码、`implement!`、`typed::<>` / `iface::<>` 等动态查询 | pass 是对 `O` 泛型的函数；涉及 pass 过程的 interface 由 mlirpass 定义 trait 并实现；撤销日志、符号表缓存在 rewriter 一侧 |
| mlirtarget | 对 `Index` 的使用、`Host`、`Plugin` / `Registry`、dlopen | 导出器直接读 `SSA<O>` |
| 根包 | `--load-plugin` 一类参数 | `mlir-opt` / `mlir-translate` 在根包自己的 op 集合上运行（便利宏写出全部上游方言） |

搬代码规则同前：665 处 `typed::<>`、79 处 interface 查询、233 个注册的替换，都用 `scripts/restructure/` 下的脚本完成，
提交只含脚本输出。

### 迁移顺序

每一步结束时发布新版本，下游显式升级（总则）：

1. **mlircontext 0.1.0**：`SSA<O>`、`Registry` / `Contains`、`Op`、IR 数据类型（宏后来移到 mlirformat）。附带单元测试，
   以及一个随机修改的不变式测试（用测试里定义的小 op 集合）。
2. **mlirformat**：改为基于 mlircontext，第一阶段的验收保持不变。
3. **mlirpass**：改为基于新的 mlirformat 和 mlircontext（同时补上从 0.13.0 到新版本欠下的迁移），第二阶段的验收保持不变。
4. **mlirtarget 与根包**：升级依赖，第三阶段的验收保持不变。

### 验收

验收脚本：`scripts/accept/p4.sh`。

**P4-1 结构与依赖**

- `crates/mlircontext` 存在，是 workspace 成员；`Cargo.toml` 中不依赖 mlirformat、mlirpass、mlirtarget、mlirllvm。
- mlirformat、mlirpass、mlirtarget 依赖 mlircontext 的精确发布版本，没有 `path` 或 `workspace = true`（总则）。
- 不存在以下类型：mlirformat 的 `MlirOpt`、`Template`、`Module`、`Ir`、`Index`、`DenseOp` / `DenseValue` / `DenseBlock` /
  `DenseRegion`、`OpInterface`、`Want`、`Implementations`；mlirpass 的 `Body`、`Ctx`、`BodyCx`、`Interfaces`；
  mlirtarget 的 `Host`。
- 没有 `pub mod`（mlirformat 方言层的已知例外除外）；没有全局变量；没有 `implement!`。
- mlircontext 没有宏子 crate；`#[mlir::op]`、`#[mlir::dialect]`、`#[mlir::registry]` 在 mlirformat-macros，每个宏一个文件，`lib.rs` 只有入口。

**P4-2 没有动态派发和反射**

- mlircontext、mlirformat、mlirpass、mlirtarget、根包的 `src/` 中不出现：`dyn Op`、以 interface trait 为对象的 `dyn`、
  `TypeId`、`core::any` / `std::any`、`downcast`、`dlopen`。
- 每个方言 enum 的叶子变体都是 `Box<..>`；方言 enum 不超过两个机器字，op 集合不超过三个机器字（一个测试）。
- 没有 `UpstreamOp` 这类由上游方言组成的类型；op 集合的变体只有方言 enum。

**P4-3 `SSA` 是唯一的 IR**

- `#[mlir::op]` 生成的结构体中没有 `ValueId`、`BlockId`、`RegionId` 类型的字段（一个测试遍历所有 `OpSpec` 检查）。
- 不变式测试：对随机生成的 IR 做随机修改序列（插入、删除、RAUW、splice、拆分与合并），每一步之后检查 use-def 的一致性；
  至少 10000 步，在 `ThreadSingle` 和 `ThreadMulti` 下都通过。
- 拆分与合并：把 isolated op 拆出去处理再合并回来，与原地处理结果逐字节相同。

**P4-4 op 集合**

- **只含部分方言的集合**：测试中定义一个只含 builtin、func、arith、cf 的 op 集合，parser、printer、verifier 和与方言无关的
  pass 在它上面运行；这些方言的用例结果与含全部上游方言的集合下相同，其他方言的 op 报“未注册”。
- **静态组合**：test 方言（`crates/mlirformat/tests/test_dialect/`、`crates/mlirpass/tests/test_dialect/`）改为用组合 enum
  接入，上游的 pass 在组合后的集合上照常运行（取代原来经 `Plugin` 注册的检验方式）。
- feature 依赖与上游 td 的 `dependentDialects` 一致（一个测试）。

**P4-5 interface**

- 每个 `impl <interface> for <op>` 都出现在对应方言的派发列表里，反之亦然（验收脚本检查）。
- 第二阶段 P2-2 的（op，interface）参照清单仍然全部覆盖（或在排除清单中）。
- 涉及 pass 过程的 interface trait 都定义在 mlirpass；mlirformat 中没有它们。

**P4-6 不回退**

- `scripts/accept/p1.sh`、`p2.sh`、`p3.sh` 的每一项结果不低于本阶段开始时的基线；基线和结束时的数字写进“第四阶段记录”。
- `cargo check --workspace --all-targets` 零错误、零警告；mlircontext 单独以 `--no-default-features`（no_std + alloc）能构建。

### 不在本阶段范围

- 类型和属性的唯一化（interning）：`Type` / `Attribute` 仍然是值语义。
- 性能优化：去掉 `import` / `to_module` 之后的速度变化、单态化带来的编译时间和体积变化，只记录，不作为验收条件。
- 调试工具（print-ir-after、bisect、reduce），由另一个会话负责。

### 待确认

1. ~~与第二阶段的先后~~：已定（用户 2026-12-04）——**先做本阶段，再做第二阶段**。第二阶段剩下的工作（目录结构、注册、测试等）
   在本阶段第 3 步完成后，直接在 `SSA<O>` 和新的 interface 写法上进行。
2. ~~带类型访问器的写法~~：已定（第 1 步原型）——`#[mlir::op]` 生成关联函数，按 `OpSpec` 的分组读 `SSA`：
   `CondBr::true_dest(&ssa, op) -> BlockId`、`CondBr::true_dest_operands(&ssa, op) -> &[ValueId]`，对 `O` 泛型；
   底层是 mlircontext 的 `ssa.operand_group(op, g)`、`successor_group`、`result_group`、`region_group`。
3. mlirformat 由第一阶段的会话负责，本阶段第 2 步需要和它协调。
4. ~~mlirllvm 的动态派发~~：不处理（用户 2026-12-04）。mlirllvm 不依赖 MLIR，它的 `Box<dyn Intrinsic>`、`Box<dyn FunctionPass>`
   不在本阶段和总则“不用动态派发”的检查范围内。

### 第四阶段记录

（基线数字、各步发布的版本、验收结果，在本阶段过程中填写。）

**第 1 步：mlircontext 0.1.0**（提交 `bbd59263`、`0a7b1754`、`27318579`；尚未发布到 crates.io）

- IR 数据（id、`Str`、`Type`、`Attribute` 等）与 trait / effect 声明由 `scripts/restructure/mlircontext_data.py` 从
  mlirformat `b3b8d62f` 复制（`--check b3b8d62f` 通过）；mlirformat 在第 2 步改用这里的、删掉自己的。
- `SSA<'a, O>`：多了一个生命周期 `'a`（值的类型、属性、位置借用读入的文本，与 mlirformat 的 `Type<'a>` 一致）。
- `OpSpec` 只放结构上的东西：名字、操作数 / 结果 / 后继 / region 的分组（`Group`：`One` / `Optional` / `Variadic`）、`Traits`。
  format、ODS 约束、asm 名字仍是 mlirformat 的，第 2 步在 mlirformat 一侧另放。
- 组合（0.1.5 起宏都在 mlirformat）：`#[mlir::dialect("ns", ops = [..])]` 生成方言 enum `<名字>Dialect`（叶子 `Box`）、`Registry`、`Contains<T>`、
  mlirformat 的 `Dialect`、`Leaf` 与派发；`#[mlir::registry]` 生成注册表的 `Registry`、`Embed<D>`、经 `Leaf` 的 blanket `Contains<T>` 与派发。只有一层。
- id 按段：`fork` / `absorb`（并行解析的各块合并）、`lend` / `unlend`（isolated op 拆出去处理再合并），合并时 id 不变；
  段号由一个共享的原子计数器分配（随 `Arc` 传给 fork 出的 `SSA`，不是全局变量）。
- 测试（`cargo test -p mlircontext`）：op 集合组合 5 项；随机修改 10000 步、每步检查 use-def，`ThreadSingle` 与 `ThreadMulti`
  结果相同；lend 后在 `ThreadMulti` 上修改再合并，与原地修改的结果相同；fork 后并行建立再 absorb，与原地建立相同。
- 尺寸（64 位）：方言 enum 16 字节，op 集合 24 字节。

**第 2 步（进行中）**：分 2a–2d 做，每一小步结束时 mlirformat 都能构建，P1 的数字不倒退。

- 2a：IR 的值层搬进 mlircontext 0.1.1（`scripts/restructure/mlircontext_values.py 6c28be43`，脚本提交 `1a06bafc`、
  手工修改 `9d87cc91`）：values/（quant 除外，它要用 Parser）、`Error`、值的 `Display`、`IntoStatic` / `Reborrow`、
  `owned` 与属性构造函数。mlirformat 删掉自己的那份，在 crate 根私有导入（`crate::Type` 照旧可用，不重导出）；从文本读
  类型、属性改为 mlirformat 的 trait（`Read::from_text`、`ParseExtended`、`ParseAttr`）。结果：P1-4 全部、P1-5 11833/11834、
  P1-6 parse 162/417 与 verify 694/1047、单元测试 8274/8343，与之前相同。mlircontext 0.1.1 尚未发布，根 `Cargo.toml` 暂以
  `[patch.crates-io]` 指向本地。
- 2b + 2c（一起做，用户 2026-12-04 选方案 A：结构体只留 property，不在读写时临时拼“胖”结构体）：
  - **声明不改写**：op 文件里 `#[mlir::op]` 结构体的写法保持原样；宏把 `#[slot(T)]`（操作数）、`#[successor]`、`#[region]`、
    `#[dtype(..)]`（类型变量与推导规则，`results(..)` 中的是结果）读成声明，不进生成的结构体。生成的结构体只有 property 字段
    （`#[attr]` 与普通字段），没有 `ValueId` / `BlockId` / `RegionId` / `Type` 字段，也没有 `attrs` / `loc`（它们在 `SSA` 节点上）。
  - 宏生成：`mlircontext::Op`（`SPEC`：名字、分组、`Traits`，用 mlircontext 的 `Traits`，删掉 mlirformat 的那份）；
    访问器 `X::<分组名>(&ssa, op)`（单个返回 `ValueId` / `BlockId` / `RegionId`，可变长返回切片；结果同理）；mlirformat 的
    静态 trait（`Syntax`：字段表 `Schema` 含全部声明、property 的读写、按名取设 property），不再有 `dyn Op`、`TypeId`、
    `build`、`clone_box`、`eq_dyn`、`parts`、`to_operation`。
  - **格式引擎**仍按名字工作：读一个 op 时得到“名字 → 内容”的临时表，按 `Schema` 的角色拆成 property（建结构体）、
    操作数 / 后继 / region 分组与结果类型（`OperationState`），交给 `SSA::create_op`；写一个 op 时反过来，从结构体的 property 和 `SSA`
    的分组、值的类型拼出这张临时表。临时表只活在读写一个 op 的过程中，不存。
  - **Parser 直接建 `SSA`**：名字作用域表只在 Parser 里（`NameTable` 不再属于 IR）；前向引用用 `SSA::forward` / `define`，
    先出现的后继用 `create_block`，op 之前读到的 region 用 `create_region`，读完 `splice_region` 到 op 上。并行读：每块读进
    `fork` 出来的 `SSA`，再 `absorb`。
  - **Printer 读 `SSA`**：名字（`%0`、`%arg0`、asm 名字、别名）由打印器按 `mlir-opt` 的规则生成。
  - **校验读 `SSA`**：`VerifyOp` 取 `&SSA` 与 `OpId`，经访问器读操作数，经 `ssa.value_type` 读类型。
  - 手写的 parse / print（170 个 op 文件）与 `impl VerifyOp`（113 个）逐个改为读写 `SSA`。
  - 删除：`Module`、`Ir`、`BlockNode`、`Index` 与 `Dense*`、`Operation`（通用形式只是打印的一种写法，由 `SSA` 直接打印）、
    `Template`、`MlirOpt`（由注册表取代；读写的入口对 `O: mlirformat::Registry` 泛型）。
  - 核心 API（草图，实现中可调整，定稿后改写本条）：

    ```rust
    // 旧 mlirformat::OpSpec 中格式相关的部分改名 FormatSpec（字段表、format、custom、segments、ODS 约束、asm 名字）
    pub trait Op<'a>: mlircontext::Op + Default + 'a {          // #[op] 写出
        const FORMAT: &'static FormatSpec;
        fn from_props(f: &mut Fields) -> Result<Self, Error>;       // property 的读
        fn props(&self) -> Result<Vec<(&'static str, Content)>, Error>;
        fn prop(&self, name: &str) -> Option<Attribute<'a>>;
        fn set_prop(&mut self, name: &str, a: Option<Attribute<'a>>) -> Result<bool, Error>;
        fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)>;   // 自定义形式，默认按 format
        fn print<O: Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, p: &mut Printer<'_, '_>) -> fmt::Result;
        fn verify<O: Registry<'a>>(cx: &VerifyCx<'_, 'a, O>, op: OpId) -> Result<(), Invalid>;  // `verifier` 时转到 VerifyOp
    }
    pub trait Registry<'a>: mlircontext::Registry { .. }   // 方言 enum 与注册表上的 match 派发（#[mlir::dialect] / #[mlir::registry] 写出），按名字读、打印、校验
    pub trait Dialect<'a>: Registry<'a> { const NAMESPACE: &'static str; }
    pub struct Parser<'a, 'd, O> { .., ssa: &'d mut SSA<'a, O> }   // 读文本直接建 SSA
    ```
- 2d：删掉 `MlirOpt`、`Template`、`dyn Op`、`as_interface` 等。
- **`#[mlir::op]` 是核心，手写代码不绕开它**（用户 2026-12-04）：op 的分组顺序、类型变量、property 只由宏掌握。
  - 宏为每个 op 写出 `<Op>Parts<'a>`（结构体不再持有的 operand / 结果类型 / successor / region / 类型变量字段）和
    `Op::state(parts, attrs, loc) -> OperationState`（按声明顺序排好分组；建 op 不要 Parser，pass 里同样用它，用户 2026-12-04）、`<Op>Parts::typed(self, p)`（读的一侧：按 `#[slot(T)]` 给前向引用的操作数补类型），
    以及 `Op::take_inherent(&mut self, dict)`（字典里属于本 op property 的经宏生成的 `set_prop` 设上，其余为可丢弃属性）。
  - 手写的 `Parse` 只写字段名：`let state = For::state(ForParts { lower_bound, .. }.typed(p), attrs, loc);`，不手写
    `.operand(..).operands(..)` 的顺序，也不走“拼出通用形式零件、再按名字建 op”的旁路。
  - 原来挂在 `Template` 上的手写语法（`by_hand(X::template(), parse_x, print_x)`）改为在 op 的声明里写 `custom`、在 op 文件里
    `impl Parse`（只被一个 op 用的语法放进该 op 文件）。
  - 自定义形式写在 region 之前的入口块参数（`scf.for %iv`、`func.func @f(%arg0: i32)`）用 `Parser::region_with_entry(args)` /
    `region_with_entry_in(ns, args)` 读：参数先进 region 的作用域，再读 region。

- 2c 之后的发布与验收（2026-12-04，jw238-bc；测试只由 jw238-bc 跑，用户 2026-12-04）：
  - 发布：mlircontext 0.1.7（`SSA::update_op`）；mlirformat 0.13.1 → 0.13.6，mlirformat-macros 到 0.13.8。入口
    `mlirformat::parse::<O>(text) -> (SSA, aliases)`、`mlirformat::print(ssa, aliases, generic)`、`mlirformat::verify(ssa)`；
    `#[mlir::registry]` 接受带 `#[cfg]` 的变体；`#[mlir::dialect(.., directives = [Name = (parse, print[, ahead])])]` 声明方言自己的
    `custom<X>` 指令；方言 enum `impl Embed<Self>`。
  - 全上游的注册表只在测试里：`src` 中 `#[cfg(test)]` 的 `Upstream`（供 `mlir_cases!`），集成测试用 `tests/common/upstream.rs`。
    test 方言是 enum，与上游方言静态组合（P4-4），不再经 `Plugin`。
  - interface：静态 trait，以 `Op` 为超 trait，op 结构体实现，方言 enum 层 `match` 派发（jw238-3e 实现，jw238-bc 审）：
    BranchOp、Cast、ViewLike、DPS、IndexingMap、RegionBranch/Terminator、LoopLike、OffsetSizeAndStride、Symbol、
    Callable/CallOp/FunctionOp。改 IR 的方法与 Promotable* 等 pass 过程的 interface 在 mlirpass。
  - P1（0a689d10 时）：P1-4 全部；P1-5 11077/11834（基线 11833）；P1-6 parse 163/417、verify 730/1047（不低于基线）；
    往返（`tests/fixtures.rs`，自定义形式与泛型形式各自是不动点）：自定义形式 64、上游源码 74、泛型 186 段失败，余下的都在
    各方言的自定义语法（jw238-c0、jw238-3e 在修）。
  - P1 与单元测试（2026-12-05，mlirformat 0.13.11 / 61861142 时）：P1-4、P1-5、P1-7 全部；P1-6 parse 163/417、verify 700/1047
    （不低于基线）；单元测试（`mlir_cases!`）8275/8343（基线 8274）；往返只剩 rocdl 两段自定义形式打印失败。
    P1-8：mlircontext、mlirformat（全部方言）在无 std 目标（thumbv7em-none-eabihf）上能构建；46 个方言逐个单独打开都能构建；
    核心文件无警告，方言目录还有约 550 条（多为生成代码未用的变量）。
  - 用户 2026-12-04 的决定：mlir-opt 自己不是不动点的段落列入 `excluded.txt`（原因 `mlir-opt-not-a-fixed-point`，由
    `scripts/accept/excluded.py` 写出：SPIRV control-flow-ops#60、Affine simplify-structures 泛型#8）；`test.special.op`（上游靠
    allowUnregistered）所在段落排除；`reject_verify` 用例读不进来也算拒绝（与 P1-6 同口径）；测试只由 jw238-bc 跑。
  - 迁移中修掉的核心问题（有测试才发现）：读到的别名名字与打印器对不上；`UnitProp` 的 false 被省；可丢弃属性被拒（隐式
    attrs/loc 字段）；隐式 module 不当符号表；读自定义形式不补默认值（`populateDefaultAttrs`）；泛型打印仍省方言前缀；
    region 按文本顺序而非声明顺序给 op（`Parser::declare_regions`）；泛型形式读 isolated op 的 region 时错误地隔离名字，
    校验器缺 IsolatedFromAbove 检查；affine map 的别名没有替换成 map，affine 的校验在空跑；`close_region` 的错误被丢弃。
    test 方言的测试以前一段都没跑（`excluded.txt` 排除了所有 test 段），已改为只跳过含未声明 op 的段。
  - mlirpass 上游 pass 测试（`crates/mlirpass/tests/upstream_passes.rs`，全部上游方言 + test 方言，`UpstreamPasses`）：
    95fb1bbb 时 exact 1478 / mismatch 452 / error 8 / unsupported 3930（迁移前下限 7616；差距主要是未迁的 pass）。

---

## 第五阶段及以后

待写。
