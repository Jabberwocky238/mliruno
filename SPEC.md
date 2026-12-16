# mliruno SPEC

## 1. 项目形态

- mliruno 是一个多 crate 项目（cargo workspace）。
- 根包 `mliruno` 是**聚合导出包**：自身不写实现，只用 `pub use` 汇总导出各成员 crate 的公开接口。
  使用方只依赖 `mliruno` 一个包。
- 聚合导出的写法：每个成员 crate 整体以**短名**导出，例如 `pub use mlirformat as format;`，
  使用方写 `mliruno::format::X`。不用 `pub mod` 包装，也不用 `pub use xxx::*` 摊平到根下。
  短名：`context`、`format`、`pass`、`target`；`moremath` 不取短名，原名导出（`pub use moremath;`）。
- 所有 crate 之间（包括 `mliruno` 对成员 crate、成员 crate 彼此之间）的依赖一律用**发布版本号**，
  不使用 `path = ...`，也不使用 `workspace = true`。
  这条同样适用于主包与它自己的宏子 crate，例如 `moremath` 依赖 `moremath-macros = "=x.y.z"`。
- 版本号一律**精确锁定**：`foo = "=x.y.z"`。
- 目录：成员 crate 放在 `crates/<name>/`，根目录是 `mliruno` 聚合包。
- 这些 crate 名在 crates.io 上已有旧 mliruno 的发布版本，所以本地开发时由根 `Cargo.toml` 的
  `[patch.crates-io]` 把它们替换为 `crates/` 下的本地代码；各 crate 的依赖声明本身仍只写 `"=x.y.z"`。
- 成员 crate：
  - `mlircontext`
  - `mlirformat`
  - `mlirpass`
  - `mlirtarget`
  - `moremath`
- `exts/` 放**不算 mliruno 成员 crate** 的外部扩展，各自独立 workspace：`exts/rustc_codegen_mliruno`（rustc 后端，见第 10 节）、
  `exts/riscvc`（git submodule，github `Jabberwocky238/riscvc`）。

## 2. 与 MLIR / LLVM 的关系

- mliruno 只是**借鉴** MLIR 的格式和思路，是独立项目。
- 对 MLIR / LLVM 没有任何兼容性要求：不要求文本格式、方言、op 语义、pass 行为或输出结果与上游一致，
  也不以 mlir-opt / opt / clang 的输出作为正确性基准。

## 3. 并行计算优先

- 整个 mliruno 是**并行计算优先**的架构。
- 性能要求：单线程不要求比谁快；**多线程必须快于所有编译器**。
- 所有的解析过程、翻译过程和 pass 都必须兼容 moremath 的 execute 架构
  （`moremath::Execute` 为一个任务，`moremath::Executor` 执行一批任务并按任务顺序返回结果；
  执行器有单线程 `ThreadSingle` 与线程池 `ThreadMulti` 两种实现）。
- 兼容方式：所有解析、翻译、pass 的接口都接收执行器参数 `&dyn Exec`（mlirformat 定义，任意 `moremath::Executor` 自动实现，见 7.1），
  库内不自行选择执行器。直接在原签名上加执行器参数，不另开 `_in` 之类的并行版本。
- 只有入口（如命令行工具的 `main`）才选择具体的 `ThreadSingle` / `ThreadMulti`。
- 例外（用户批准）：mlirformat 的六个格式 trait 不带执行器，以便做成 `dyn`；格式层的并行放在 `SsaCfg` 层的入口函数，由它接收 `&dyn Exec`（见 6.2）。
- 全仓库使用 **std**，不再支持 `no_std`。
- **禁止使用锁**（`Mutex`、`RwLock` 等）。
- 原子操作（`AtomicUsize` 等）**尽可能不用**；确有需要时逐个特殊处理，先与用户讨论再加。
  - 特批：`SsaCfg` 的 id 段分配计数器（`Arc<AtomicU32>`，`fork` / `lend` 分出的 IR 各取不重叠的段）保留。
- **禁止读取环境变量**。
- 允许 `unsafe`；目标是**极致速度**。

## 4. 依赖关系

| crate | 依赖 |
|---|---|
| `moremath` | 无（通用库，被所有 crate 依赖） |
| `mlircontext` | `moremath` |
| `mlirformat` | `mlircontext`、`moremath` |
| `mlirpass` | `mlirformat`、`mlircontext`、`moremath` |
| `mlirtarget` | `mlirformat`、`mlircontext`、`moremath`（与 `mlirpass` 同层，**不依赖** `mlirpass`） |
| `mliruno` | 以上全部（聚合导出） |

## 5. mlircontext

- 提供 `Context` 结构体，对应 MLIR 的 `MLIRContext`：持有已注册的方言、op，以及类型、属性等需要唯一化的对象。
- `Context` **不是全局单例，而是相对单例**：只为避免重复构建、让同一对象（类型、属性等）在一个 `Context`
  内唯一可匹配。它是普通值，显式创建并传递 / 借用，不做成 `static`（全局规则禁止全局变量）。
- 提供基础 trait：`Op`、`TypeTrait`、`AttrTrait` 等。op trait 定义在 mlircontext；dialect trait 在 mlirformat（见 6.3）。
- IR 的原始数据也在 mlircontext（借鉴旧 mlircontext 的 `data.rs` / `values/`）：id（`OpId`、`ValueId`、`BlockId`、
  `RegionId`）、`Str`、原始类型枚举 `Type`、原始属性枚举 `Attribute`、`NamedAttr`、常量、affine 等。
  结构化的类型 / 属性分别实现 `TypeTrait` / `AttrTrait`（trait 名带 `Trait` 后缀，避免与原始枚举 `Type` 重名）。
- `Op` trait 带两个静态字符串：`NAME`（op 名，不含方言前缀）与 `DIALECT`（所属方言命名空间）。
- 命名按 Rust 习惯：trait 用大驼峰，方法用蛇形（`register_op`）。

## 6. mlirformat

### 6.1 定位

mlirformat 是 mliruno 的**格式层**：负责 IR 在不同表示形式之间的解析（parse）与打印（print）。
它提供三种模式，每种模式各一对 parse / print，共六个能力：

| 模式 | 含义 | 解析 | 打印 |
|---|---|---|---|
| MC | 机器码 / 字节码模式 | `MCParse` | `MCPrint` |
| Asm | 汇编 / 压缩指令模式 | `AsmParse` | `AsmPrint` |
| IR | IR 文字模式 | `IRParse` | `IRPrint` |

### 6.2 trait

上表六个能力各是一个 trait。另外定义三个**聚合 trait**，每个聚合 trait 以对应的两个 trait 为超 trait，
并对任意同时实现了这两个 trait 的类型做 blanket impl（使用方不需要手写聚合 trait 的 impl）：

```rust
pub trait MC: MCParse + MCPrint {}
impl<T: MCParse + MCPrint> MC for T {}

pub trait Asm: AsmParse + AsmPrint {}
impl<T: AsmParse + AsmPrint> Asm for T {}

pub trait IR: IRParse + IRPrint {}
impl<T: IRParse + IRPrint> IR for T {}
```

签名采用返回值式；三种模式会被同一类型同时实现，方法名带模式前缀以免调用歧义；都接收 `Context`。
格式 trait **不带 `Executor` 泛型**，以便做成 `dyn`（打印 trait 可直接 `dyn`；解析是构造函数，标 `where Self: Sized`）。
并行放在 `SsaCfg` 层的入口函数（`Dialects::parse` / `Dialects::print`）：它接收 `&dyn Exec`（见 7.1），把 op 分批并行，每个 op 调用已注册的单 op 格式实现。

IR 文字模式（用户 2026-12-06 定：传 `ctx` + `ssa` + 游标）：

```rust
pub trait IRParse<'a> {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> where Self: Sized;
}
pub trait IRPrint {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String;
    fn result_names(&self, ssa: &SsaCfg<'_>) -> Vec<Option<String>> { Vec::new() } // getAsmResultNames
}
```

- `Cursor`：文本位置、名字作用域（`%x` → `ValueId`、先用后定义的占位）、正在读的 op 的 region 帧；`SsaCfg` 不存名字。
- `Printer`：值 / 块的名字（照 MLIR `SSANameState`）、region 打印、缩进。
- op 读写的是 op 名之后的 custom 形式。
- 入口是 `Dialects` 的方法：`dialects.parse(&ctx, src, exec)`、`dialects.print(&ctx, &ssa, generic, exec)`（mlirformat 不导出自由函数）。
- **解析必须落到具体 op 结构体**：custom 形式经结构体 `IRParse` 读出再经 `Op::state` 写回；通用格式读成 `Operation` 后也必须能
  `TryFrom` 成已注册结构体。未注册的 op 是解析错误。

Asm / MC 模式（用户 2026-12-06 定：打印传 `ssa` 视图并返回 `Result`；解析与 IR 侧同构，传 `ssa` + 游标）：

```rust
pub trait AsmParse<'a> {
    fn asm_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> where Self: Sized;
}
pub trait AsmPrint {
    fn asm_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError>;
}
pub trait MCParse<'a> {
    fn mc_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> where Self: Sized;
}
pub trait MCPrint {
    fn mc_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError>;
}
// 聚合：Asm<'a> = AsmParse<'a> + AsmPrint，MC<'a> = MCParse<'a> + MCPrint
```

- 打印一条指令（汇编不含换行）。寄存器未分配、位宽不一致、立即数越界等返回 `PrintError`。
- 解析一条指令（汇编含助记符）；不是本 op 的写法时返回错误，调用方回退游标位置再试别的 op。
- `AsmCursor` / `McCursor`：文本 / 字节位置，加上"寄存器单元 → 当前值"：读寄存器取当前值，没有则作为目标块的参数
  引入（live-in）；op 建好后调 `commit`，其结果成为所写寄存器的新当前值。寄存器单元编号由方言决定。
- 块 / 符号引用一律经 fixup（见 6.9）：`McOut` 收字节与 fixup，`AsmPrinter` 给出块标签名。
- 整段读写入口：`Dialects` 的方法 `parse_asm` / `print_asm` / `parse_mc` / `print_mc`（`parse_*` 带方言名 `ns`），以 region 为单位（见 6.9）。
- **查找要高效**（用户 2026-12-06）：
  - 每个注册的 op 在 `Dialects` 中有稠密编号，建 op 时写进 `Operation::kind`；打印时按编号直接取实现（核对名字，对不上再按名字查）。
  - 完整 op 名 → 编号：哈希表。
  - 汇编：`AsmParse::MNEMONICS` 声明助记符（含别名），每个方言一张"助记符 → 候选 op"哈希表，读到助记符后只试候选。
  - 机器码：`MCParse::MATCH` 声明 `(掩码, 固定位)`，每个方言一张判定表：取各模式共有且有区分度的固定位（至多 8 位）作桶号，
    桶内掩码细的在前，一个字只比较桶内几项。
  - 按能力分开登记：`register_op`（IR，必需）、`register_asm`、`register_mc`。

### 6.3 SsaCfg

mlirformat 还提供结构体 `SsaCfg`，它定义了整个编译器的基调：
mliruno 中**所有** IR 分析与操作变换都基于 `SsaCfg` 进行。

`SsaCfg` 借鉴 MLIR 原有的分层，包含以下概念：

- operation
- dialect
- region
- basic block（基本块）
- attribute
- type

#### 结构

- 代码在 `mlirformat/src/ssacfg/`，**一个结构体一个文件**（`mod.rs` 只放 `SsaCfg` 本体）。
- operation / value / block / region 各存一张按段分配 id 的表（`Slab`），互相用 id（`OpId`、`ValueId`、`BlockId`、
  `RegionId`）引用。
- **use-def 存在 `SsaCfg` 里、由 `SsaCfg` 维护**：
  - 每个值（`ValueData`）存 `Def`（`Result(op, i)` / `Arg(block, i)` / 解析时先用后定义的占位 `Forward`）与使用表
    `uses: [Use { op, index }]`（按使用的先后）。
  - 每个块（`BlockData`）存前驱表 `preds: [Use]`（哪个终结符的第几个 successor 指向它）。
  - 所有改 IR 的操作（建 op、改 operand / successor、替换使用、克隆、删除）同步维护这两张表；删除仍被使用的值直接 `assert`。
- op 节点（`OpNode`）存无类型的 `Operation`（名字、平铺的 operand / result / successor / region、各分组大小、属性、loc）
  加上它在 block 中的前后链接（`Links`）。
- **访问一律经句柄（Ref）**（用户 2026-12-07 定，迁移见 11.2）：`ssa.op(id)` / `ssa.value(v)` / `ssa.block(b)` / `ssa.region(r)`
  返回持有借用的 `OpRef` / `ValueRef` / `BlockRef` / `RegionRef`，查询与修改都是句柄的方法；
  `SsaCfg` 自身只留整份 IR 层面的操作（新建、整体遍历、`fork` / `absorb`、`lend` / `unlend`、resources）。
- 新 op 由 `create(name, OperationState)` 建立；结构化 op 用 `get::<T>()`（经 `TryFrom<&Operation>`）取得，
  `is::<T>()` 按 `T::DIALECT.T::NAME` 比对（迁移后挂在 `OpRef` 上）。
- 并行基础：每个 `SsaCfg` 在自己的段里分配新 id；`fork` / `absorb`、`lend` / `unlend` 让 IR 分开构建、
  分开修改（可在不同线程），合回时 id 不变。

#### 别名（照 mlir-opt）

- 解析：别名定义（`#map = ..`、`!t = ..`）只在读入时有效，引用处展开成定义（方言 body、`loc(..)` 里的文字引用也展开），
  `SsaCfg` 中不保留别名。
- 打印：照 MLIR `AliasInitializer` 重新取别名。哪些属性取别名由**方言提供**（`Dialect::aliases()`，同 MLIR 的
  `OpAsmDialectInterface::getAlias`；`#[mlir::dialect("ns", aliases = [..])]`），不用全局表：builtin 给 `affine_map`、`affine_set`、
  属性值 `loc(..)`，sparse_tensor 给 `#sparse_tensor.encoding`，llvm 给若干 `#llvm.*`。可取别名的属性按（嵌套深度、基础名、首次出现）排序，同名依次编号 `map`、`map1`、..，
  定义写在最前。mlir-opt 不统计别名的位置（如 custom 形式下带函数体的 `func.func` 的参数属性）由 `Printer::unvisited` 标出。

#### 方言与 op：运行时注册

- **`Operation` 是通用结构，存放所有 op 的通用数据**；写入和写出 `SsaCfg`（解析 / 打印）的过程都只操作 `Operation`。
  结构化的 op 结构体服务于后续的 mlirpass。
- `Dialect` trait 在 mlirformat（用户 2026-12-06 定，与原 `DialectRegistry` 合并）：带 `NAMESPACE`，提供 `register_op` / `lookup`。
- **注册表是函数指针表，不用 `dyn`**（用户 2026-12-11 定，取代原 `Box<dyn OpUNO>`）：
  - 通用设施在 moremath `function_pointer.rs`：`FnSet`（`fn` 指针组成的 `Copy` 结构体，即手写虚表）、`FnSetOf<T>`（关联常量 `OF`
    为类型 `T` 填好，对 trait 做 blanket 实现，编译期算好，无全局变量）、`FnTable<K, V>`（按键查、保持插入次序、位置编号稳定，同键覆盖不改位置）。
  - `OpUNO<'a>` 是**纯组合 trait**：`Op<'a> + IRParse<'a> + IRPrint + IRVerify`，blanket 实现，**没有方法**。
  - 注册表每个 op 一条记录 `OpRecord`：`Op` 的常量直接存成字段（`DIALECT`、`NAME`、`ISOLATED_FROM_ABOVE`、`DEFAULT_DIALECT`、`TRAITS`、`SLOTS`、`OPCODE`），
    要按类型执行的代码是函数指针组 `IrFns: FnSetOf<T>`（`parse`、`print`、结果名 / 入口块参数名、`restate`（`accepts` 即 `restate(..).is_some()`）、
    `default_state`、`verify`→`IRVerify`）；汇编 / 机器码是可选的 `AsmFns` / `McFns`（取代 `AsmUNO` / `McUNO`）。
  - **每个 op 一条编译期造好的静态记录，注册仍是运行时动态的**（用户 2026-12-11 定）：`OpRecord::of::<T>()` 是 `const fn`；
    `register_op::<T>()` 里取 `const { &OpRecord::of::<T>() }`（每个 `T` 一条 `&'static OpRecord`，在只读数据段，同类型重复注册地址相同），
    运行时只把这个指针挂进表。用泛型生成，不靠 `#[mlir::op]` 宏，手写读写的 op（riscv / aarch64）同样适用。不做方言级常量 op 表，按需注册（riscv 扩展）不变。
    op 结构体本身不存进表，只在 pass 需要字段时经 `TryFrom<&Operation>` 取出；解析 / 打印 / 起名 / verify / trait 查询走记录（快路径）。
  - **键是 `(&'static str, &'static str)` = `(DIALECT, NAME)`**（用户定的方案 A）：`FnTable<(&'static str, &'static str), &'static OpRecord>`，
    查找时把完整名字在第一个 `.` 处切开（方言名不含点）；**op 编号（kind）就是 `FnTable` 的位置编号**，不另维护 `kinds` / `by_name`。
  - **尽可能减少分配**（用户要求）：注册与查找不拼字符串、不分配（删去现有 `format!("{}.{}")`、`HashMap<String, u32>`、记录里的 `String` 名字）；
    打印时方言与 op 名分两段写出；`default_state` 是函数指针按需构造，不在注册时预先建好；记录里只放 `&'static` 数据与函数指针。
  - 函数指针写成高阶生命周期（`for<'a> fn(..)`）时，被取地址的泛型函数的生命周期必须 late-bound（约束写 `T: for<'b> X<'b>`）。
  - 这是注册表的读写派发；pass / pattern / interface 的行为派发仍用类型列表静态派发，不用函数指针表（原规矩不变）。
- 方言通过**运行时**的 `register_op` 操作注册 op，而不是编译期固定。注册的是**类型**：`dialect.register_op::<AddOp>()`。
- 方言实现 dialect trait；op trait 只能注册给 dialect trait（op 只能注册到某个方言里，不存在脱离方言的注册）。
- **operation 是 op 的原始状态，没有类型可言**：`SsaCfg` 中存放的是无类型的 operation。
  `Operation` 定义在 mlircontext；`Op` trait 以 `for<'o> TryFrom<&'o Operation>` 为超 trait，编译期强制。
- 注册进方言的 op 结构体**不带生命周期参数**（类型、属性存 `'static`），同一张注册表可用于任意来源的文本。
- `Operation` 也存结果类型（`result_types()`，与 `SsaCfg` 值表同步），`TryFrom<&Operation>` 无需 `SsaCfg` 即可读到。
- 所有结构化的 op 类型结构体都实现 op trait，并且**必须实现 `TryFrom<&Operation>`**：
  从借用的 operation 转换成具体 op 结构体，不匹配则转换失败。
- `register_op` 注册给方言的内容是 **op 结构体本身**。op 结构体 `#[derive(Default)]`，内部字段 `pub`，
  通过 `Default` 加字段赋值来构造、修改和拷贝。
- 结构化 op 修改后写回 `SsaCfg`（迁移后为 `OpRef` 的方法）：
  - `ssa.update(op, &t)`：原地写回，同名 op。OpId、结果 ValueId、region 都不变；改 operand（同步 use 链）、successor（同步前驱）、属性、props、loc（给了才改）、结果类型（同 `set_value_type`）。名字、结果组数、region 组数对不上返回 `SsaError::Mismatch`，不做任何改动。
  - `ssa.rewrite(op, &t, kind) -> Result<OpId, SsaError>`：换成另一个 op（A→B，也可同名）。`kind` 是新 op 的登记编号（调用方传 `dialects.kind_of(名字)`，trait 位要靠它查）；传 `None` 时同名沿用旧编号。在原 op 前新建，旧 region 按序整体搬过去，旧结果的使用全部改指新结果，删掉旧 op，返回新 OpId。结果个数、region 组数对不上返回 `Mismatch`。
  - 两者只校验个数：泛型 `T` 里拿不到 region id，region 内容不经结构体改，用 `BlockRef` / `RegionRef` 的接口。


#### affine map / affine set

- affine map、affine set 是多方言共用的内建属性（linalg 的 `indexing_maps`、vector 的 `permutation_map`、memref 布局、affine 方言）。
  结构化形式在 mlircontext：`AffineMap`、`AffineSet`（实现 `AttrTrait`，与 `Attribute` 经 `TryFrom` / `From` 互转）。
- 常量用宏写：`mlir::affine_map!("(d0, d1) -> (d1)")`、`mlir::affine_set!("(d0)[s0] : (d0 - s0 >= 0)")`，
  编译期解析（复用 mlircontext 的解析器），生成直接构造的代码；写错编译不过，运行时不解析。

### 6.4 校验：op 自己的约束进 op 定义，全局约束单独做（用户 2026-12-11 定，改写原"不含 verify"）

- **op 局部的约束全部写在 op 定义里**：`#[mlir::op(.., traits(..))]` 的 traits 是唯一的写法，由宏生成检查；不另开字段标记、
  不另写一份行为表、不开手写的 `impl Check` 旁路。traits 里三类项：
  - 无参 trait 位（`SameOperandsAndResultType`、`SameOperandsAndResultShape`、`Elementwise` 等）：生成对 `mlirformat::OpTypes` 上
    同名检查的调用；
  - 类型约束项 `约束名(字段, ..)`：约束名是 `mlirformat::TypeConstraint` 的变体（同 ODS 名：`FloatLike`、`BoolLike`、
    `SignlessFixedWidthIntegerLike`、`NonZeroSignlessIntegerOrIndexLike` ……），报错同 ODS："operand #0 must be X, but got 'T'"；
  - 带参数的结构约束（已有 `AllTypesMatch(a, b)`；`scf.if` 有结果须有 else、region 终结 op 的类型、subview 的偏移个数 = 秩、
    shuffle 下标、cast 位宽等写成带参数的 trait 项，通用的放 mlirformat 公共层，只一个方言用的放该方言）。放不进 traits 的先报统筹问用户。
- 校验是 mlirformat `ir.rs` 里与 `IRParse` / `IRPrint` 同层的 **`IRVerify`**（`fn ir_verify(&self, ctx, ssa: &SsaCfg) -> Result<(), String>`，默认 `Ok`）：
  `#[mlir::op]` 为每个 op 生成实现（约束项生成检查，没有约束项为空）；不经宏、手写读写的 op（riscv 151、aarch64 100）写一行空实现。
  带参数的结构约束经 `mlirformat::Constraint<A>`（零大小的标记结构体，`A` 是字段引用的元组；arith 的放在 `dialects/arith/constraints.rs`）。
  traits(..) 里的检查按写的次序（类型约束项先查）。原 `IR<'a>` 组合 trait 无人用，已删；`OpUNO` 改成 `Op + IRParse + IRPrint + IRVerify`
  的组合（注册表那一面的 dyn 方法去处待用户定）。
- **按需调用，不自动跑**：不在解析末尾、也不在每个 pass 后写死调用；uno-opt 的 `--verify` / `--verify-diagnostics`、测试、调试某个 pass 时调用。
- **全局约束**（跨 op、跨 region）不在 op 上：mlirpass 的 `Verifier`（`passes/transforms/verifier.rs`）做支配（值先定义后使用）与符号引用
  （`func.call` / `memref.get_global` / `llvm.call` 的符号存在、类型一致），同样按需调用。
- **不开"视图"口子**（用户定的通用规矩）：下层 crate 需要上层数据时，把功能放到能直接看到数据的那层（这里是 mlirformat 直接拿 `SsaCfg`），
  不定义 `XxxView` / 只读抽象 trait；mlircontext 的 `Op` 不动。

### 6.5 IR 的范围

mliruno 体系下 IR 的范围比 MLIR 大得多：机器码本身、平台特殊的代码，也都属于 IR。
**IR 本身就是汇编**，所以 IR 除了 `IR`（IR 文字模式）之外，还要实现 `Asm`（汇编 / 压缩指令模式）
和 `MC`（机器码 / 字节码模式）。

#### 目标即方言（用户 2026-12-07 定）

- MLIR 把所有方言下降到 llvm 方言、再交给 LLVM 输出；mliruno 不是：**每个 target 都是一个方言**，高层方言直接转换成对应的目标方言
  （`passes/conversions/<源>_to_<目标>.rs`，如 arith → riscv），由目标方言自己输出，不默认绕道 llvm。llvm 只是众多方言之一。
- 现有的直接下降：`convert-arith-to-riscv`（`ArithToRiscv`，arith / index / cf / func / memref → riscv，RV64GC 与 RV32IMAFDC，
  浮点调用约定 lp64/lp64f/lp64d、ilp32/ilp32f/ilp32d 可选；scf 先经 `convert-scf-to-cf`）。选指令部件与 `convert-llvm-to-riscv`
  共用（`llvm_to_riscv` 里与源方言无关的函数带调用约定 `Conv`），两条入口只是根 op 不同，值的约定、调用约定、比较合进跳转一致。
  两倍 XLEN 宽的整数（RV32 的 `i64`、RV64 的 `i128`）放一对寄存器（除法、与浮点互转走 libgcc）；调用约定按 psABI：参数放不下上栈、
  寄存器对可跨 a7 与栈、变参的对从偶数寄存器起；放不进返回寄存器的聚合结果降级成隐藏的第一个参数；变参被调方把剩下的参数寄存器
  存到帧顶，`va_list` 是指针。与 riscvc 的对拍：`scripts/riscv32/parity.py`（exts/riscvc 的 fixtures：programs、compiler-rt
  单元测试与 builtins，uno-opt + uno-ld vs llc + ld.lld，qemu 里比 main 的返回值）；2026-12-09 ilp32d O2 / O0、ilp32f、ilp32
  都是 175/178（另 programs-a、programs-d 全过），余下 f128（riscvc 也不做）与宽于 2×XLEN 的整数（`_BitInt`）。
  f16 / bf16 的位放通用寄存器（符号扩展的 `i16`），硬浮点调用约定下 NaN-box 进浮点寄存器传；聚合按叶子拆开读写、传参、返回；
  比字窄的原子与 `cmpxchg` 用 LR/SC 循环。`-march` 没有的浮点（没有 F 的 `f32`、没有 D 的 `f64`）走软件浮点（`LlvmToRiscv::fpu`，
  同 LLVM 的 softening：值换成同宽整数，运算调 compiler-rt / libm，符号位运算直接做）。
  memref 只做步长静态的有秩 memref：放在一个寄存器里，是**元素 0 的地址**（布局偏移已算进去；函数参数也按此传），大小、步长取自类型；
  读写逐条照写出访存指令（MMIO 可直接用带偏移的 strided memref）；入口块的静态 `alloca` 同 `llvm.alloca` 进帧。堆分配、`copy`、原子不做。
- 但"目标方言"里的 op 性质不一，要分清三类：

| 类别 | 例子 | 输出方案 | 输出前要做的 |
|---|---|---|---|
| A. 纯 IR 的目标专用 op（相当于 intrinsic） | `x86.avx*`、`x86.amx.*`、`arm.*` | 都不能 | 选指令成 C 类 op（或降到 llvm） |
| B. SSA 即可序列化 | `spirv`（mc：SPIR-V 二进制）、`llvm`（asm：`.ll`）、`emitc`（asm：C 源码） | 实现了哪种走哪种 | 不做寄存器分配，逐条直接写出 |
| C. 机器指令 op | x86 机器指令、`aarch64`、`riscv` | asm 与 mc | 寄存器分配（编码时遇虚拟寄存器报错） |

- **x86**：方言名就叫 `x86`，不拆。A 类（上游的 `x86.avx*` / `x86.amx.*`）与 C 类（机器指令）同在一个方言里，各 op 留着。
  其中 `x86.avx*` / `x86.amx.*` 是双重身份：operand 是向量类型时为 A 类，寄存器分配后（operand 为 x86 寄存器类型）可直接汇编 / 编码。
- **arm**：上游 `arm_neon` / `arm_sve` / `arm_sme` 三个方言合并为一个 `arm` 方言（A 类），与机器指令的 `aarch64` 方言（C 类）分开。
  op 名与属性名把上游方言名并进来：`arm_neon.intr.smull` → `arm.neon.intr.smull`、`arm_sve.*` → `arm.sve.*`、`arm_sme.*` → `arm.sme.*`、
  `#arm_sme.layout<..>` → `#arm.sme.layout<..>`（fixture 读入时同样改名后比对）。上游只为降到 llvm 而设、没有自定义格式的 `*.intr.*` 包装 op 不迁。
- **spirv**（尚未迁移）：B 类。spirv op 本身就是 SPIR-V 指令，IR 直接序列化为 SPIR-V 二进制；mlirtarget 只做模块头等容器层（见 8.1）。
- **mlirtarget 有两种输出方案，各有一条前提**，都由**上游**（pass 流水线：转换、选指令、寄存器分配）负责保证，mlirtarget 不做任何转换：
  - **asm**（文本：汇编 `.s`、`.ll`、C 源码等）：IR 里所有 op 都实现了 `AsmUNO`（`Dialects::asm(kind)` 非空）。
  - **mc**（二进制：`.o`、ELF、SPIR-V 等）：IR 里所有 op 都实现了 `McUNO`（`Dialects::mc(kind)` 非空）。
  - A 类 op 两者都没有，必须在上游换掉。前提不满足时报错并指出 op 名（`print_asm` / `print_mc` 报"没有汇编形式" / "没有机器码形式"），
    不静默跳过；未分配寄存器的 C 类 op 有 `AsmUNO` / `McUNO`，由其 `AsmPrint` / `MCPrint` 报错。

### 6.6 方言的代码组织

- 所有方言（包括 aarch64 等目标方言）都放在 **mlirformat**。
- **一个方言一个文件夹**，**一个 op 一个文件**。
- **上游 MLIR 方言**（builtin、func、arith、linalg、gpu 等，自旧 mliruno 搬入）用 `#[mlir::op]` / `#[mlir::dialect]` 宏定义：
  按格式字符串生成解析 / 打印逻辑的 op 宏是本库的核心；每个 op 仍一个文件，宏调用逐个手写（不套 `macro_rules!`）。
- aarch64 等**目标方言**的 op 一律**手写**；生成工具（如从 Arm 官方 A64 ISA XML 生成）只可作辅助参考，不直接生成 op 代码。
- 只涉及一个文件的单元测试写在该文件末尾（`#[cfg(test)] mod tests`）；涉及多个 op / 整个方言的测试放同目录 `test_` 前缀文件
  （如 `test_dialect.rs`；测试共用工具 `test_util.rs`），`mod.rs` 里以 `#[cfg(test)] mod test_xxx;` 引用，不在 `mod.rs` 里塞测试。
- **导出路径**：`mlirformat::dialects::<方言>::<Op>`，例如 `mlirformat::dialects::aarch64::AddImm`。
  这是全局"禁止 `pub mod`"规则的**特批例外**，只限方言层：`lib.rs` 里 `pub mod dialects;`，
  `dialects/mod.rs` 里每个方言 `pub mod <方言>;`。方言文件夹内部（各 op 文件）仍用私有 `mod` + `pub use`。

### 6.7 aarch64 方言

- op 按**编码形式**划分，不按助记符：如 `aarch64.add_imm`、`aarch64.add_sreg`、`aarch64.add_ereg`；
  32 / 64 位（`sf` 位）不拆成两个 op，也不设属性：直接取自结果寄存器的类型（`!aarch64.x` / `!aarch64.w`）；
  没有通用寄存器结果的 op（如 `ccmp`）才用属性 `sf` 记位宽。别名（`mov`→`orr`、`cmp`→`subs` 等）只在 `AsmParse` / `AsmPrint` 处理。
- **寄存器放在值的类型上**：分配前是虚拟寄存器 `!aarch64.x` / `!aarch64.w` / `!aarch64.v` 等，分配后是物理寄存器
  `!aarch64.x<5>`（即 x5）。op 本身不变，寄存器分配 pass 只改值的类型；编码时遇到虚拟寄存器报错。
- **读的位宽由 op 决定**（同 LLVM 操作数上的子寄存器编号，不插视图 op）：值的类型只给出寄存器编号，op 按自己的位宽读它。
  同一寄存器先按 64 位写、再按 32 位读（或反之）时直接用同一个值，数据流不断开；打印汇编时名字的位宽跟 op 走。
  aarch64 写 W 寄存器会清零高 32 位，两种方向在硬件上都是确定的。
- 汇编语法按 **GNU / LLVM** 写法（`add x0, x1, #16`），别名规则也照它。
- 每个 op 编码为一个 32 位字。块 / 符号引用经统一 fixup（见 6.9）：函数内跳转在 `print_mc` 布局后由方言回填，
  符号引用（`bl foo`、`adrp` 等）交给 mlirtarget 成为重定位（`R_AARCH64_*`）。
- 已有整数、访存、跳转、系统指令与标量浮点；NEON、SVE 未做。

### 6.8 op 宏 `#[mlir::op]`

op 宏是本库的核心：**在编译期**解析格式字符串，直接生成该 op 的读写代码（类似 MLIR 的 tblgen），不在运行时解释格式。
宏与 `#[mlir::dialect]` 放在 mlirformat 自己的宏子 crate `mlirformat-macros`，经 mlirformat 导出、只经 mlirformat 引用。
生成代码里的路径一律写 `::mliruno::format::..` / `::mliruno::context::..`（用户 2026-12-06 定），使用方只依赖 `mliruno` 一个包；
mlirformat 自身以 `extern crate self as mliruno;` 加根上私有的 `use crate as format;`、`use mlircontext as context;` 让同一路径在本 crate 内可解析（不导出）。
宏的冒烟测试因此放在 crate 内（`src/test_op_macro.rs` 等），不放 `tests/`。

**参数排版由宏强制**（用户 2026-12-06 定，`macros/src/layout.rs`，不合规即编译错误）：`#[mlir::op(..)]` / `#[mlir::dialect(..)]`
有两个以上参数时，每个参数单独一行、比 `#` 多缩进 4 格，`)]` 单独一行、与 `#` 对齐；参数里嵌套的括号组（`traits(..)`、
`aliases = [..]` 等）要么开闭在同一行，要么每项单独一行、多缩进一级、闭括号单独一行；只有一个参数时可以整个写在一行。

三个核心部分，**不写就不实现**对应的 trait：

| 参数 | 定义 | 生成 |
|---|---|---|
| `format = "..."` | IR 文字格式（MLIR 声明式 assembly format 语法） | `IRParse` / `IRPrint` |
| `asmfmt = "..."` | 汇编格式 | `AsmParse` / `AsmPrint` |
| `mcfmt = "..."` | 机器码格式 | `MCParse` / `MCPrint` |

```rust
#[mlir::op(
    "arith.addi",
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct AddI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "overflowFlags"]
    #[attr(dialect = "arith.overflow", default = "<none>")]
    pub overflow_flags: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
```

- 字段的角色按**字段类型**定：`ValueId` / `Vec<ValueId>` 是 operand（组），`Type` / `Vec<Type>` 是结果类型（组），
  `RegionId` 是 region，`BlockId` 是 successor，其余（`bool`、整数、`Attribute`、`Option<..>` 等）是属性 / property。
  结构体不带生命周期（见 6.3）。
- 字段标记：`#[name = ".."]` 给出 MLIR 里的名字（缺省同字段名）；`#[attr(..)]` 属性的取值方式（`dialect`、`default`、`int`、`dense` 等）；
  `#[dtype(is = "..")]` 固定的值类型；`#[dtype(reg = R)]` operand 的寄存器类型；`#[dtype] pub rd: R` 寄存器结果（见 6.8.1）。
- 类型约束写进 `traits(..)`，如 `AllTypesMatch(lower_bound, upper_bound, step)`。
- 宏的其他参数：`asm_name` / `asm_names`、`default_dialect`、`generic_only` / `generic_when`、`terminator`、`op_en`（x86 SDM 写法）等。
- 宏还生成：`Op` 的 `NAME` / `DIALECT` / `state()`、`TryFrom<&Operation>`（按字段的个数把平铺的 operand / result 分组，
  必要时读 `operandSegmentSizes` / `resultSegmentSizes`）、`ISOLATED_FROM_ABOVE` / `DEFAULT_DIALECT`、`result_names`。
- **traits 是位图**（用户 2026-12-06 定）：不再对应一堆 Rust trait。trait 名是 `mlircontext::Traits` 上的字符串常量
  （`Traits::IS_TERMINATOR = "IsTerminator"`，编译期常量、不是全局变量）；`traits(IsTerminator, ..)` 生成 `Op::TRAITS`，
  写错名字编译不过。`Context` 维护位图表：每个 trait 名一个位、每个 op 编号一张位图（`Dialects::declare_traits(&mut ctx)` 灌入），
  `ctx.has_trait(op, Traits::X)` 查表。
- **尽量不用 `custom<..>`**（用户 2026-12-06）：能用标准元素表达的一律改写；格式语言为此提供：可有可无的结果作可选组锚点、
  空白字面量 `` ` ` ``、固定类型 `#[dtype(is = ..)]`、内建 `async($token, $deps)`（gpu 的异步前缀，空格与 mlir-opt 逐字节一致）。
  内建 `index_list($dynamic, $static)`（用户 2026-12-06 定，所有方言共用）：动态值与静态整数混排的 `[%a, 4, %b]`
  （MLIR 的 `DynamicIndexList`），静态数组里 `i64::MIN` 处依次取动态值；读写是 `Cursor::index_list` / `Printer::index_list`。
- custom 形式与通用格式（generic）的区别**模糊掉**（用户 2026-12-06）：实现上合并，通用格式就是“没写 `format` 时的格式”；
  仍保留 `print(.., generic)` 开关，以对齐 `mlir-opt --mlir-print-op-generic`。
- `asmfmt` / `mcfmt` 的语法见 6.8.1。

#### 6.8.1 `asmfmt` / `mcfmt` 语法（用户 2026-12-06 定）

原则：**宏只管"一种汇编写法对应一种编码"的 op，其余按 trait 手写**。不写 `asmfmt` 就手写 `AsmParse` / `AsmPrint`，
不写 `mcfmt` 就手写 `MCParse` / `MCPrint`，可以只手写其中一个。宏不为个别 op 加新语法（同 6.8 的"不用 `custom<..>`"）。

**字段**

- 寄存器 operand：`#[dtype(reg = R)] pub rn: ValueId`，`R` 是寄存器类型（实现 `mlirformat::Reg`），
  寄存器取自值的类型；IR 文字里 `type($rn)` 直接读写这个值的类型。不带标记的 `ValueId`：类型任意（如块参数），同样直接读写值的类型。
- 寄存器结果：`#[dtype] pub rd: Gpr`，字段类型是寄存器类型，经 `Reg` 与 `Type` 互转，就地读写字段，没有中间结构。
- 编号 31 等"同一编号不同含义"放在类型上：aarch64 `GprSp`（31 = `sp`）与 `Gpr`（31 = `xzr`）是两个类型。
- 未在 `asmfmt` / `mcfmt` 里出现的寄存器字段（如条件标志 `Nzcv`）照样参与寄存器跟踪：读入时 operand 经 `read_reg`、结果经 `def_reg`。

**`asmfmt`：汇编格式**，元素同 `format`，不加修饰：

| 元素 | 含义 |
|---|---|
| `` `add` `` `` `,` `` `` `#` `` `` `[` `` | 字面量；第一个是助记符（生成 `MNEMONICS`） |
| `$f` | 交给字段类型读写：寄存器按 `Reg`，立即数 / 符号等按 `AsmValue`，successor 写标签 |
| `( .. $f^)?` | 可选组，锚点为 bool / Option / 列表字段 |

**`mcfmt`：机器码格式**，由高位到低位写一串位段，总宽即指令宽度（32 或 16，小端存放）：

| 元素 | 含义 |
|---|---|
| `0` `1` `100010` | 固定位，同时生成解码掩码 `MATCH` |
| `f:n` | 字段占 n 位（寄存器取编号） |
| `f[h:l]` / `f[i]` | 字段的位切片；各切片合起来须覆盖连续的 `[l, h]`，未覆盖的低位必须为 0（解码补 0），有符号类型从最高位符号扩展 |
| `{a.x, b.x}:1` | 一位绑定多个量（aarch64 `sf`）：编码时要求相等，解码时同时赋值 |
| `@fixup(K)` | 写在最后：字段是块 / 符号时相关位填 0，登记 fixup `K`（Rust 常量路径）；successor 解码为 `p.target(位移)` |

- 编码时字段放不进指定的位（越界、低位非 0、虚拟寄存器）报 `PrintError`。
- 有两个 successor 而 `mcfmt` 只写第一个时，第二个是落空目标：编码时 `out.falls_to`，解码时取下一条指令处的块。

**示例**

```rust
#[mlir::op(
    "aarch64.b",
    format = "$dest (`(` $dest_args^ `:` type($dest_args) `)`)? attr-dict",
    asmfmt = "`b` $dest",
    mcfmt = "000101 dest[27:2] @fixup(BRANCH26)",
    traits(IsTerminator)
)]
pub struct B {
    pub dest: BlockId,
    pub dest_args: Vec<ValueId>,
}

#[mlir::op(
    "aarch64.madd",
    format = "$rn `,` $rm `,` $ra attr-dict `:` type($rn) `,` type($rm) `,` type($ra) `->` type($rd)",
    mcfmt = "{rd.wide,rn.wide,rm.wide,ra.wide}:1 0011011 000 rm:5 0 ra:5 rn:5 rd:5"
)]
pub struct Madd {
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
    #[dtype(reg = Gpr)]
    pub ra: ValueId,
    #[dtype]
    pub rd: Gpr,
}
```

**不进宏、手写的**：别名（`mov` ↔ `add #0`、`neg`、`cmp`）、按值选编码（`ldr` / `ldur`、RVC 压缩）、
随位宽变化的缩放、不定长编码（x86）。共用片段放方言里的共用结构体（一个结构体一个文件，如 aarch64 `threesrc.rs`），不写自由函数。

### 6.9 地址与控制流（用户 2026-12-06 定）

适用于所有目标方言（aarch64、x86 …）。

**统一 fixup**（x86 不定长，块偏移在编码前未知，所以不在编码时算地址）

- op 编码时不知道任何地址：地址字段先填 0，向 `McOut` 登记 `Fixup { at, kind, target, addend }`。
  `at` 是指令内字节偏移；`target` 是 `Block(BlockId)` 或 `Symbol(..)`。
- `FixupKind` 由方言定义，与输出格式（ELF / Mach-O / COFF）无关：aarch64 `Branch26`、`CondBr19`、`TestBr14`、`AdrpPage21`、`Lo12` …，
  x86 `Rel8`、`Rel32`、`Abs32`、`Abs64` …。
- 方言经 `Dialect::fixups()` 给出回填实现 `Fixups::apply(&Fixup, target_addr, &mut 指令字节) -> Result<(), PrintError>`，自己检查范围；
  PC 基准（aarch64 指令起点，x86 指令末尾）由方言处理。
- `print_mc`（以 region 为单位）：各 op 独立编码（可并行）→ 长度前缀和得块偏移 → 目标是块的 fixup 当场回填 →
  目标是符号的 fixup 原样输出给 mlirtarget，由它按格式映射成重定位类型。
- **mlirformat 不做松弛**：回填越界就报 `PrintError`（指出 op）。远近跳转是不同 op（x86 `jmp_rel8` / `jmp_rel32`），
  改写由 mlirpass 的 `branch-relax` pass 迭代完成（aarch64 远 `b.cond` → 反条件跳过 + `b`；x86 rel8 ↔ rel32）。
  x86 汇编里不带长度的 `jmp .L` 读成 rel32。

**CFG：边一律显式，不用 LLVM MIR 的隐式落空**

- 调查结论：LLVM MIR 允许块尾隐式落空到布局后继，CFG 要靠 `analyzeBranch` 反推，长期出问题：
  `getFallThrough` 只能给保守答案、无法分析的跳转与落空并存时 IfConversion / MachineBlockPlacement 出错（PR #145471 等），
  `updateTerminator` 从后继表推断落空目标"相当棘手"，2020 年改为调用方显式传入原布局后继。
  Cranelift 的做法更好：IR 里的分支全部显式、与布局无关，消除"跳到下一块"是降级步骤。这里采用后者的思路。
- 条件跳转（`b.cond`、`cbz`、`tbz`、x86 `jcc`）有两个 successor：跳转目标、落空目标；落空目标必须是布局上的下一块，
  `print_mc` 检查，不满足报 `PrintError`。汇编只打印跳转目标。
- 块尾没有跳转时，解析器插入方言的 `<ns>.fallthrough ^next(..)`：0 字节、汇编不打印，只承载边和块参数。
- 改块的顺序（布局）由 mlirpass 负责：重排后反转条件、补 `b` / 删多余的 `fallthrough`。

**寄存器跨块**

- 每块单独跟踪"寄存器单元 → 当前值"，块内先用后定义的单元成为块参数。
- 整个 region 读完后做不动点传播：对每条边，目标块的参数由前驱末尾该单元的当前值提供；前驱也没有时给前驱添块参数，迭代至不变；
  最后填入各跳转 op 的 successor operand。只认单元编号，写在 mlirformat 通用代码里。
- 约定：跳转 op 的**最后 n 个 operand 分组**依次是它 n 个 successor 的块参数；落空目标用 `McOut::falls_to` 声明。

**解析时取块**

- 汇编：标签 `foo:` 开始新块；op 调 `p.label(name) -> BlockId`，没有则新建（允许前向引用）。
- 机器码：两遍。第一遍解码进临时 `SsaCfg`，游标记下各指令偏移与 `p.target(pc_rel)` 的目标；在目标处与终结指令后切块；
  第二遍正式解码，`p.target` 返回块。超出解码范围的目标按调用方给的重定位表变成符号，没有则报错。

**符号**

- op 字段存符号属性 `symbol = @foo` 加 `addend`（为 0 省略），汇编打印 `foo+8`，IR 写 `@foo+8`；PC 相对目标（`bl`、`adr`、`adrp`）
  是"符号或已知偏移"（`PcRel`）：反汇编不知道符号，得到已知偏移，直接编码。
- aarch64 的 `:lo12:foo` **不另设 op**：`add`（立即数）与无符号偏移访存的偏移字段是"数或 `:lo12:` 符号"（`Lo12`），
  同 `PcRel`（也同 LLVM 的 `MO_PAGEOFF` 操作数标记）。写符号时字段填 0 并登记 fixup；机器码读回得到数。

**op 的划分（各方言的机器指令通用）**

- 一个 op = 一种语义。只是编码不同的写法合进同一个 op，用字段区分：
  - 立即数还是符号（`PcRel`、`Lo12`）；
  - 编码形式由值决定的（aarch64 `ldr` 的缩放偏移与 `ldur` 的不缩放偏移：按偏移自动选，另有"强制不缩放"标记保证机器码逐字节读回）；
  - 数据寄存器的种类（aarch64 访存的 Rt 是通用或浮点 / SIMD 寄存器）。
- 同一种运算只差一个参数的，参数做属性（同 `arith.cmpi` 的谓词）：aarch64 `fcvt_int` 的舍入方式与有无符号、`frint` 的舍入方式、
  `cvtf` 的有无符号、`b.cond` 的条件。
- 仍分开的：operand / 结果的个数或种类不同（前、后变址多一个回写结果，寄存器偏移多一个 operand），或语义不同
  （零扩展与符号扩展的取数、各算术运算）。
- fixup 种类的名字由方言给出（aarch64：`Aarch64Fixups::name`，如 `branch26`、`adrp_page21`、`ldst64_lo12`），mlirtarget 据此映射重定位类型。
- 局部块地址当值用（`adr` 到标签、跳转表）暂不做，以后照 `llvm.blockaddress` 补。

**x86 预定**

- 汇编语法：**Intel**。
- `al`/`ax`/`eax`/`rax` 同一单元，读宽由 op 定（同 6.7）；`ah` 在操作数上另带高字节标记。
- 部分写（`al`、`ax`；EFLAGS 的部分更新如 `inc` 不改 CF）：op 把旧值作为隐式 operand 读入，结果即新旧合并；写 `eax` 清零高 32 位。
- 前缀（66 / REX / VEX）使 `MATCH` 分桶不够用：方言可提供自己的解码分派。

## 7. mlirpass

mlirpass 负责 **IR 变换**，包括任意形态的变换（在 6.5 所述的整个 IR 范围内，基于 `SsaCfg` 进行）。

### 7.1 Pass

- 每个 pass 本身是一个**结构体**。
- `PassManager` 和每个 pass 都实现 `Pass` trait（`PassManager` 自身也是一个 `Pass`，可以嵌套）。
- `Pass` 的执行要支持**原生并行**：按第 3 节，接口接收 `Executor`，由入口决定单线程或多线程。
- 并行方式是**按 op 嵌套并行**（类似 MLIR 的嵌套 pass 管线）：pass 锚定在某类 op 上，对每个这类 op 的实例并行执行。

接口（用户 2026-12-06 定：dyn + 执行器适配）：

```rust
pub trait Pass: Send + Sync {
    fn name(&self) -> &str;
    fn anchor(&self) -> Option<&str> { None }          // 只能跑在这个完整名字的 op 上，如 "func.func"
    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError>;
}
// mlirformat::Exec：执行器的 dyn 形式（解析、打印、pass 共用）
pub trait Exec: Sync { fn threads(&self) -> usize; fn split_dyn<'t>(&self, f: &mut dyn FnMut(&mut Split<'t>)); }
impl<E: moremath::Executor + Sync> Exec for E { .. }   // 任意执行器自动可用
impl dyn Exec + '_ { pub fn split<'t, F: FnOnce(&mut Split<'t>)>(&self, f: F); }   // 直接用这个

exec.split(|s| for p in parts.iter_mut() { s.spawn(move || work(p)) });   // 同 thread::scope：返回时全部完成

let pm = PassManager::on("func.func").add(Canonicalize).add(CommonSubexpressionElimination::new());   // 或 PassManager::new().nest("func.func", ..)
pm.run(PassCx::new(&ctx, &dialects), &mut ssa, &ThreadMulti::default())?;
```

- `Executor` 的方法是泛型的，不能 dyn；解析、打印与 pass 之间改传 `&dyn Exec`（定义在 mlirformat），入口仍只选 `ThreadSingle` / `ThreadMulti`。
- 并行一律经 `split`（同 `moremath::Executor::split`，作用如 `std::thread::scope`）：闭包里 `s.spawn(..)` 拆出任务，任务可借用调用方的东西，
  `split` 返回时全部完成；拆出的任务由空闲线程领走，任务里还可以再 `split`（嵌套并行）。每个 op 每个 pass 一次虚调用，相对 pass 本身的工作量可忽略。
- `PassCx`：只读环境，`Context` 与 `Dialects`。`PassManager` 存 `Vec<Box<dyn Pass>>`，可在运行时按名字组装流水线。
- `PassManager` 按顺序在同一个 op 上跑各 pass；pass 的锚点与当前 op 对不上时报错，不静默跳过。
- `nest(anchor, inner)`：对当前 op 的**直接子 op** 中名为 `anchor` 的每一个运行 `inner`。入口 `run` 把顶层块看作根，
  对其中符合本管线锚点的每个 op 运行。
- 并行方式：这些 op 各自 `SsaCfg::lend` 借出成独立的 IR，交给执行器并行处理，完成后 `unlend` 归还，id 不变。
  被并行处理的 op 必须与外界隔离（没有 operand / result / successor，内部不引用外部的值，同 MLIR 的 `IsolatedFromAbove`），
  否则报错。只有一个 op 或执行器单线程时不借出，原地依次运行（借出 / 归还有 O(函数大小) 的开销）。

### 7.2 行为（用户 2026-12-06 定）

- **trait 位只回答"有没有"**（`traits(..)`，`Context::has_trait`），不承载行为。不照搬 MLIR 的 interface，不用 dyn_cast 式分派。
- **行为在 mlirpass 里定义和实现**，按行为组织，不按 op 组织：
  - 每个行为是一个 Rust trait（如 `Effects`、`Fold`、`Branch`、`RegionBranch`、`Allocation`、`Rule`），按具体 op 结构体实现；
    op 结构体（mlirformat）不知道自己有哪些行为。
  - **注册表只有一个泛型 `Table<H>`**（用户 2026-12-07 定，迁移见 11.4）：完整 op 名 → 该 op 的实现。注册时就知道具体类型 `T`，
    查询时取出 `T` 再调 `T` 的实现，没有向下转型。各行为不再各写一个 `XxxTable` 结构体。
  - **注册只是一个操作**：`table.add::<Op>()`，不为登记写自由函数。外部扩展往表里登记更多 op。
  - 行为表的归属只有两种：属于某个 **pass**（由 pass 结构体保存），或属于某个 **behavior**（`Behaviors` 组合几张表）。
    `Rewriter` 等工具类型不转手代理行为查询（如"这个值是不是常量"归 fold 行为）。
- 命名：结构体用全称（`DeadCodeElimination`、`CommonSubexpressionElimination`），文件名保留缩写（`dce.rs`、`cse.rs`）。
- 查询顺序：先看 trait 位（如 `NoMemoryEffect` → 没有副作用，`HasRecursiveMemoryEffects` → 合并内部 op），再查表，都没有就按最坏情况。

```
mlirpass/src/
  behaviors/table.rs                        泛型注册表 Table<H>
  behaviors/<行为>/{mod.rs, <方言>.rs}     行为的定义、按方言的实现
  passes/manager.rs                         PassManager 结构体
  passes/transforms/{dce,cse,canonicalize}.rs   通用变换，只调用行为
  passes/conversions/<源>_to_<目标>.rs      方言转换（如 arith_to_llvm）
  passes/dialects/<方言>/...                方言专属的 pass
```

## 8. mlirtarget

mlirtarget 负责**输出**：通过 trait 和目标约束条件，把 IR 输出为目标内容，例如：

- ELF 可执行文件
- `.o` 目标文件
- EmitC（C 源码）
- SPIR-V（spirv 方言直接序列化，B 类，见 6.5）
- x86、aarch64、riscv 等平台机器码（目标方言的机器指令 op，C 类，见 6.5）

### 8.1 分工：只做容器

- **单条指令的编码全部交给各 op 自己的 `MCPrint` / `AsmPrint`**，mlirtarget 不参与指令编码。
- **两种输出方案**：asm（所有 op 实现 `AsmUNO`）与 mc（所有 op 实现 `McUNO`），前提由上游保证（见 6.5「目标即方言」）；mlirtarget 不负责下降或补转换。
  asm 输出由 `AsmText`（8.4）做，uno-opt / uno-mc 经它写出。
- mlirtarget 只做**容器层**：节 / 段布局、符号表、重定位、文件头、模块头、文件组织等指令之上的结构。
- 容器输出应尽可能做成**流式**，并与并行（第 3 节 execute 架构）配合。
- 输出端**可回头改写（seek）**：先写占位的文件头，各块编码完成即按顺序写出，最后回头修正文件头等全局字段。
- 依赖 moremath 新增的**按顺序回调 / 流式执行接口**（见第 9 节），做到编完一块写一块，不必把整个输出留在内存。
- 切块粒度：**按函数切**，每个函数是一个任务；函数内部还可以再派发子任务（moremath 的概念，见第 9 节）。
- 已实现（ELF）：`ElfObject`（8.4）——`.text` 紧跟文件头，各函数经 `Exec::execute_ordered` 并行编码，
  编好一个按顺序写一个；数据节、重定位、符号表、节头表写在后面，最后回头改写文件头；REL 格式的 addend 回头 seek 改进 `.text`。
  输出与先建 `Object` 再 `write` 逐字节相同（单元测试 `test_stream`）。

### 8.2 目标文件（用户 2026-12-06 定；已实现 ELF）

- 三层：
  - `Object`：与文件格式无关的模型——节（代码 / 数据 / 只读 / bss）、符号（局部 / 全局 / 弱，函数 / 对象 / 无类型）、重定位。
    重定位用方言给出的 **fixup 名字**描述（`Fixups::name`），目标是符号，或"某节某处"（写出时生成局部标签，如 RISC-V `pcrel_lo12`）。
  - `ObjectBuilder`：模块 → `Object`。每个有函数体的 `func.func` 用 `print_mc` 编码进 `.text`，成为函数符号；只有声明的成为未定义符号；
    `sym_visibility = "private"` 为局部。指向符号的 fixup 一律成为重定位（第一版不在本文件内解析）。
    定义全局数据的 op 经行为 `GlobalData`（按具体 op 实现的 Rust trait，注册表 `DataTable` 归 `ObjectBuilder` 保存，外部可再登记）
    给出 `Global`：名字、绑定、初值（外部声明 / 全零 / 字节 + 其中的地址）、对齐、只读、可选节名。
    只读进 `.rodata`，可写全零进 `.bss`，其余进 `.data`（与 LLVM 一致：常量不进 `.bss`）；数据里的地址成为 `abs64` / `abs32` 重定位。
    已实现 `memref.global`（`dense<..>` 的整数 / index / f16 / bf16 / f32 / f64，十六进制块，splat；对齐缺省为元素大小，超过 16 字节提到 16）
    与 `llvm.mlir.global`（`dense` 初值，或 initializer 里的 constant / addressof / insertvalue 拼成字节与地址重定位）。
    模块里其他 op 报错。
  - `Layout`：指针字节数、字节序、函数对齐与填充，由 `ElfArch::layout` 给出。
  - 写出器：ELF（`ElfWriter`），以后 Mach-O / COFF 并列。
- 架构差异经 `ElfArch` 给出：机器号、32/64 位、字节序、`e_flags`、RELA / REL、函数对齐与填充、fixup → 重定位的映射。
  映射负责 r_offset（aarch64 / RISC-V 为指令起点，x86 为地址字段）与 addend（x86 PC 相对减去字段到指令末尾的距离）；
  一处 fixup 可映射成多条（RISC-V 开松弛时附带 `R_RISCV_RELAX`）；REL 格式（i386）把 addend 写进节内容。
- 已有：`Aarch64`（含 aarch64_be）、`X86_64`、`I386`、`Riscv`（rv32 / rv64，`e_flags` 的 C / 浮点 ABI / RVE，松弛开关）。
  x86、RISC-V 的 fixup 名字由 mlirtarget 预定（见各文件），以后的方言照此命名。
- glibc 与 musl 的目标文件相同（`ELFOSABI_NONE`），区别在链接阶段（crt、动态链接器路径、静态链接）。可执行文件由 `Linker`（8.3）或外部链接器生成。
- 文件布局：文件头占位 → 各节 → 重定位节 → `.symtab` / `.strtab` / `.shstrtab` → 节头表 → 回头改写文件头（输出端 `Write + Seek`）。
  另带空的 `.note.GNU-stack`。
- 映射符号（`ElfArch::mapping_symbol`，与 llvm-mc 相同）：每个非空节起点一个局部无类型符号——aarch64 代码 `$x`、数据（含 `.bss`）`$d`；
  RISC-V 代码 `$x<ISA 串>`（缺省由 `e_flags` 推出，`Riscv::isa` 指定，`rv64gc()` 同 LLVM `-march=rv64gc`）、数据 `$d`；x86 不生成。
- 验证：
  - 同一段汇编由 llvm-mc 生成参考 `.o`，对照符号、重定位（类型 / 偏移 / addend）与代码字节。
  - `scripts/link-check.sh`：`test_link` 写出的 aarch64 / x86_64 / i386 / riscv64 目标文件用 ld.lld 静态链接（裸 `_start`，以及与 musl 的
    `crt1.o crti.o libc.a crtn.o` 链接的 `main`），在 docker 镜像 `mliruno-cross` 里用 qemu-user 运行，期望打印 "hi"、退出码 42。

### 8.3 静态链接（用户 2026-12-06 定：mlirtarget 自带 `Linker` 结构体）

- `Linker::new(arch)`：保存一种架构（`LinkArch: ElfArch`，四种架构都已实现）与全部输入：`add_object`（本仓库的 `Object`，按同一架构写成 ELF 再读入）、
  `add_elf`（ELF 可重定位文件）、`add_archive`（GNU ar 静态库，含长名字表）；`entry`（缺省 `_start`）、`base_address`；`link(out)` 写出。
- 输出：静态 `ET_EXEC`（不做 PIE、动态链接、TLS）。三个 `PT_LOAD`：只读（含文件头与程序头，供 musl 经 `AT_PHDR` 读取）、可执行、可写（`.bss` 在末尾），
  段按页对齐（aarch64 64KiB，其余 4KiB），另有 `PT_GNU_STACK`；带节头表与全局符号的 `.symtab`。
- 符号解析：目标文件全部载入；静态库成员按需拉取（定义了仍未定义的强引用符号就载入，反复直到不变，与库的先后无关）。
  强定义覆盖弱定义与 COMMON，两个强定义报错，未定义的弱符号为 0（对它的跳转在 aarch64 上跳到下一条）。同签名的 COMDAT 节组只留第一个。
- 节：只要 `SHF_ALLOC` 的节，按名字归并（`.text.*` → `.text` 等）；COMMON 进 `.bss`；GOT 重定位用到的符号各占 `.got` 一槽，槽里放绝对地址（不做 GOT 松弛）。
  可合并的节（`SHF_MERGE`、没有重定位）按条目（定长常量按 `entsize`、字符串到 NUL）去重，同 lld（不做字符串尾部合并）；`.eh_frame` 同 lld 按记录合并
  （相同的 CIE 留一份、FDE 跟在它的 CIE 后、丢弃函数的 FDE 不要、末尾补零长度记录），排在别的输入节之后；节里的符号与重定位按条目换算。
  链接器提供的符号（被引用而没有定义时）：`__{preinit,init,fini}_array_{start,end}`、`_GLOBAL_OFFSET_TABLE_`、`__global_pointer$`、`__ehdr_start`、
  `__executable_start`、`_etext`、`_edata`、`__bss_start`、`_end` 等。
- 链接脚本（`Linker::script`，uno-ld `-T`；GNU ld / lld 的子集，自 riscvc 移植）：`ENTRY`、`SECTIONS` 里的输出节（地址、`ALIGN`、`(NOLOAD)`、
  `AT` 只算 `LOADADDR`）、输入描述（文件 / 节通配、`KEEP`、`*(COMMON)`）、`/DISCARD/`、`.` 与符号赋值（含复合赋值）、`PROVIDE`、
  `BYTE`–`QUAD`、`ADDR` / `SIZEOF` / `ALIGNOF` / `DEFINED` / `MAX` / `MIN`。孤儿节同 lld 的 `findOrphanPos` 插位；`PT_LOAD` 按地址顺序、
  分段同 lld 的 `createPhdrs`（`PT_PHDR`、带文件头的 `PT_LOAD`、权限一变 / relro 一串结束 / 区域或装载区域不同 / 节有 `AT(…)` 另起 `PT_LOAD`，再加 `PT_GNU_RELRO`、`PT_GNU_STACK`、`PT_NOTE`、`PT_RISCV_ATTRIBUTES`），
  个数即 `SIZEOF_HEADERS`；定地址后同 `allocateHeaders`：第一个节下面那页放得下就把文件头与程序头放进第一个段，否则不进段、删 `PT_PHDR`，空 `PT_LOAD` 删掉（预留空间不变）。`MEMORY`（属性、`> 区域`、`AT> 区域`、`ORIGIN` / `LENGTH`、`REGION_ALIAS`、放不下报错）与 `PHDRS`（`FILEHDR` / `PHDRS` / `AT` / `FLAGS`、`:段` 沿用）同 lld 的 `findMemoryRegion` / `assignOffsets` / `createPhdrs`，有它们时孤儿一律放在锚后面（lld 的 mustAfter）。`scripts/riscv32/run.sh` 的 `lds_` 变体与
  ld.lld `--no-relax` 比对布局。
- 符号解析同 lld：输入按给出的次序，静态库成员登记懒符号、被强引用就立刻载入（深度优先），文件先后 = 载入先后；GOT 槽按符号表次序（全局在前、再各文件的局部）。
  脚本布局里 `.got` 是输出节里的一块（脚本给了 `.got` 就放那里，否则按 relro 孤儿插位），relro 的一串结束处另起 `PT_LOAD`；没有 `.sdata` 时
  `__global_pointer$`、没有的 init / fini 数组的起止符号都按文件头地址算（同 lld）。
- 链接松弛（`Linker::relax`，uno-ld `--relax` / `--no-relax`，缺省开；`link/linker/relax.rs`，同 lld 的 relaxOnce / finalizeRelax）：RISC-V 的
  `R_RISCV_ALIGN`（关了也做）、`CALL` → `c.j` / `c.jal` / `jal`、`HI20` / `LO12` → 相对 x0；定地址与松弛交替到不变（30 轮上限），节里的符号按删掉的字节前移。
  不做相对 gp 的松弛（lld 缺省也不做）与 TLS 松弛。验证：rv32 / rv64 × C 开关 × 松弛开关的手写用例，以及 musl 的 riscv64 `main`（crt1 + libc.a）
  按脚本链接，与 ld.lld 的所有分配地址的节逐字节相同、程序头相同；link-check.sh 四架构仍全过。
- x86-64 GOT 松弛（jw238-e7，`linker/got_relax.rs`，同 lld 的 `adjustGotPcExpr` / `relaxGot`）：`(REX_)GOTPCRELX`、addend −4、符号本模块定义且非绝对 / TLS / ifunc 时，
  `mov` → `lea`、`call` / `jmp *` → 直接调用，带 REX 的 `test` / 算术改立即数；松弛掉的不占 GOT 槽。aarch64 ADRP 松弛（`linker/adrp_relax.rs`，同 `AArch64Relaxer`）：
  `adrp + ldr :got:` → `adrp + add`，`adrp + add` → `nop + adr`，套用时做、不改布局。
- 同 lld 的细节（e7 逐项比对时补）：`.got` 开头保留槽按架构（RISC-V 1、其余 0）、x86 的 `_GLOBAL_OFFSET_TABLE_` 在 `.got.plt`（3 个头槽）；可执行节空隙填陷阱指令（x86 `0xcc`）；
  输出节标志取各输入节的按位或、`sh_entsize` 相同才保留；`.note.gnu.property` 不照搬（lld 在全部输入都带同一特性时另合成，这里未合成）；`.riscv.attributes` 合并
  （`linker/riscv_attrs.rs`，同 `mergeAttributesSection`，不推导隐含扩展）；每个文件先登记定义再处理引用（修掉 i386 musl 因 COMDAT 里的 `__x86.get_pc_thunk.*` 多拉 100 多个成员）。
- 比对工具 `scripts/link-cmp.py`：同一组参数分别交给 ld.lld 与 uno-ld，比入口、程序头、分配地址的节（类型、标志、地址、大小、对齐、entsize、偏移、内容）。
  四架构的 musl `main` × 三个脚本（含 `SIZEOF_HEADERS`、只读节在前）× 开 / 关松弛全部相同；riscv64 不丢调试节时 `PT_RISCV_ATTRIBUTES` 的偏移不同（调试节没带进产物，见 12.4 DWARF）。
  缺省布局（不给脚本）不对齐 lld 的布局。
- TLS（jw238-e7，静态可执行文件，同 lld）：`.tdata` / `.tbss` 归进线程局部的输出节，排在可写段最前（lld 的 RF_NOT_TLS）；`.tbss` 不占后面节的地址
  （脚本里同 lld 的 `tbssAddr`），不进任何 `PT_LOAD`，由 `PT_TLS` 管（在各 `PT_LOAD` 之后）；节头表按输出次序（`.tbss` 的地址可在后面的节之后）。
  线程局部符号的值是它在 `PT_TLS` 里的偏移（同 lld 的 `getVA`），相对线程指针的偏移由 [`LinkArch::tp_offset`] 给（x86 Variant 2、aarch64 Variant 1 带
  16 字节间隙、RISC-V Variant 1）。x86-64 / i386 / aarch64 的 GD、LD、IE、TLSDESC 都同 lld 改写成 LE（x86 的 GD / LD 连同紧跟的 `__tls_get_addr`
  调用一起改写，那条调用不再套用、也不占 GOT 槽）；RISC-V 的 IE / GD 不松弛，用 GOT 项（IE 放线程指针偏移，GD 放 1 与 DTPREL），TLSDESC 改写成 LE；
  RISC-V 开松弛时 `TPREL_*` 值小的删掉 `lui` / `add`、TLSDESC 删掉 `auipc` / `ld`（同 lld 的 `relaxTlsLe`）。`_TLS_MODULE_BASE_` 被引用时补上（偏移 0）。
  `.eh_frame` 同 lld 的合成节输出为 `SHT_PROGBITS`（llc 在 x86-64 上给 `SHT_X86_64_UNWIND`）。
  验证 `scripts/link-tls.sh`（`scripts/link-tls/tls.ll` 用 llc 编出四架构 × pic / static / TLSDESC / RISC-V 开松弛共 14 个目标文件）：与 ld.lld
  四个链接脚本 × 开 / 关松弛 112 组逐项相同；uno-ld 的缺省布局与脚本布局各 14 个在 qemu 里都打印 hi、以 42 退出。
  未做：PIE / 共享库下的 GD / LD / TLSDESC（要动态重定位，归下一步）、aarch64 的 TLSGD_* / TLSLD_* 重定位（LLVM 不生成）、`TLSLE_ADD_TPREL_LO12`（无 NC，lld 也不支持）。
- `LinkArch`：页大小、缺省装载地址、哪些重定位用 GOT、REL 的隐式 addend、配对的高 / 低位部分（RISC-V `pcrel_hi20` / `pcrel_lo12`），以及
  `apply`（算值、查范围、填进指令 / 数据）。已覆盖 musl 静态链接用到的全部类型（aarch64 含 GOT 与 MOVW，x86-64 含 GOTPCREL，
  i386 含 GOTOFF / GOTPC / GOT32X，RISC-V 含 CALL / BRANCH / RVC / ADD / SUB / SET）。
- 验证：`scripts/link-check.sh` 同时跑 ld.lld 与 `Linker` 的产物（裸 `_start`、与 musl 的 `crt1.o crti.o libc.a crtn.o` 链接的 `main`），
  四架构在 qemu-user 里运行，aarch64 另在真内核上直接跑；单元测试读回可执行文件核对重定位填写的值与符号解析。

### 8.4 `Target` 与 `TargetEmitter`（用户 2026-12-09 定）

mlirtarget 的输出拆成两个正交的 trait：**输出什么**与**输出到哪**。

- `Target`：**输出类型**。每一种产物是一个实现 `Target` 的结构体，例如：
  - ELF 目标文件（`.o`，现 `ElfWriter` + `ObjectBuilder`）、ELF 可执行文件（现 `Linker`）；
  - `.ll`（llvm 方言的 asm 形式）、EmitC（C 源码）、汇编 `.s`（机器指令方言的 asm 形式）；
  - 以后的 Mach-O / COFF、SPIR-V 二进制等，都并列成新的 `Target`。
  `Target` 只负责把 IR（或已建好的 `Object`）按自己的格式写进一个 `TargetEmitter`，不关心写到文件还是内存；
  仍守 8.1：只做容器，单条指令的编码交给 op 的 `MCPrint` / `AsmPrint`，接收 `&dyn Exec`，按函数并行、流式写出。
- `TargetEmitter`：**输出器**，即产物写到哪。可 `dyn`，提供顺序写入与回头改写（seek，见 8.1）。两种实现：
  - `OsFile`：写到操作系统文件（命令行工具与 rustc 后端写出的 `.o`）。
  - `Memory`：写到进程内存，产物留在内存里供调用方取用；**JIT（8.5）经 `Memory` 拿到产物**，不落盘。
- 任一 `Target` 可以配任一 `TargetEmitter`（如 ELF `.o` 写到 `Memory` 再交给 JIT，`.ll` 写到 `OsFile`）。
- 顶替而不是新增：`ElfWriter::write` / `write_module`、`Linker::link` 现在泛型接收 `W: Write + Seek`，改成经 `TargetEmitter` 输出；
  原先 ulang（已删，见第 10 节）/ uno-mc 里直接调 `print_asm` 的 asm 输出收成 `Target`（即 8.1 所说"待收进 mlirtarget"）。命令行工具只选 `Target` 与 `TargetEmitter`。
- 接口（2026-12-09 定，jw238-74 实现）：

```rust
// mlirtarget/src/emit/：target_emitter.rs、os_file.rs、memory.rs
pub trait TargetEmitter: Write + Seek {}                 // 可 dyn
pub struct OsFile { .. }    // OsFile::create(path)；内部带缓冲
pub struct Memory { .. }    // Memory::new()；bytes() / into_bytes()
// mlirtarget/src/target/：target.rs、module.rs、asm_text.rs
pub trait Target { fn emit(&self, out: &mut dyn TargetEmitter, exec: &dyn Exec) -> Result<(), TargetError>; }  // 可 dyn
pub struct Module<'i, 'a> { dialects, ctx, ssa, body }   // 一个模块的输入（原 module.rs 私有的 Input）
```

  - 输入在构造 `Target` 时给（结构体持有借用），`emit` 只管写：`ElfObject<'i, 'a>`（`.o`：`ElfObject::new(ElfWriter, &ObjectBuilder, Module)`，在 `elf/`）、
    `Linker`（可执行文件：输入经 `add_object` / `add_elf` / `add_archive` 先给，`Linker` 自身实现 `Target`，`link` 已删）、`AsmText<'i, 'a>`（`.s`：`AsmText::new(Module)`）。
    两个生命周期同 `Module`：`SsaCfg<'a>` 对 `'a` 不变，不能并成一个。
  - 已实现（jw238-74）：`ElfWriter::write(obj, &mut dyn TargetEmitter)` 仍公开（写已建好的 `Object`）；流式的 `write_module` 收为 crate 内部，只经 `ElfObject`；
    `ObjectBuilder::build(exec: &dyn Exec, Module, &Layout)`。`Exec::execute_ordered` 的 dyn 形式把任务结果擦成 `Box<dyn Any + Send>`，
    所以结果类型要 `'static`（不用锁、不用 unsafe）。
  - `ElfWriter::write` / `write_module`、`Linker::link` 的 `W: Write + Seek` 换成 `&mut dyn TargetEmitter`；链接器内部的 `Cursor` 换成 `Memory`。
  - 执行器一律 `&dyn Exec`（第 3 节）：mlirformat 的 `Exec` 加 `execute_ordered`（按顺序回调，同 `moremath::Executor::execute_ordered`），
    mlirtarget 里的 `X: Executor` 泛型同时换掉。

### 8.5 JIT（用户 2026-12-09 定）

- 位置：`crates/mlirtarget/src/jit/`，**JIT 的所有事情都在这个文件夹里**，别处不写 JIT 逻辑（一个结构体一个文件，同 11.1）。
- 流程：IR 经某个机器码 `Target`（如 ELF 目标文件）写进 `Memory` 输出器 → `jit/` 从内存里取出产物，装进可执行内存 →
  解析符号、填重定位 → 按名字取函数地址调用。
- `jit/` 负责：
  - 可执行内存：申请、写入后改成可执行（W^X；Apple Silicon 上要 `MAP_JIT` 与写保护切换）、释放；
  - 进程内链接：节在内存里的布局，内部符号用装入地址，外部符号（libc、libm 等）在宿主进程里查找；重定位复用 `LinkArch::apply`
    （算值、查范围、填写），只是目标地址换成内存里的真实地址；超出跳转范围的（如 aarch64 `bl` 的 ±128MiB）生成跳板；
  - 调用入口：按名字取函数、按宿主调用约定调用（memref 参数经 `llvm-request-c-wrappers` 的 C 接口）；对应 mlir-runner 的命令行工具
    以及上游测试用到的 runtime 函数（`printMemref*` 等）也在这里或基于这里实现。
- 限制：守第 3 节——不用全局变量、不用锁、不读环境变量；JIT 的状态都放在 `jit/` 的结构体里，由调用方持有。
  宿主须是已有选指令与调用约定的架构（现 aarch64 / riscv；macOS arm64 的 ABI 差异与 x86 选指令见 12.6）。

#### 8.5.1 定位与分阶段（2026-12-09 定）

- 对标：HotSpot / GraalVM / V8 TurboFan 是**为动态 / 托管语言做的自适应虚拟机**，大部分性能来自"画像 → 猜测 → 激进优化 → 猜错退回（deopt）"。
  mliruno 的前端是 rustc（静态类型、已单态化），能猜的东西少，猜测与退回的收益大致相当于 PGO。所以先对标 **LLVM ORC / wasmtime** 加分层编译，
  HotSpot / TurboFan 那一层只在接动态语言前端时做。
- 阶段：

| 阶段 | 内容 | 对标 |
|---|---|---|
| 0 | 整个模块一次编完，ELF `.o` 写进 `Memory` 再装入；aarch64 宿主；跑通 mlir-runner 类测试 | MLIR ExecutionEngine |
| 1 | 直接产出内存镜像的 `Target`（不经 ELF 序列化）；按函数懒编译 + 调用桩；moremath 后台并行编译；代码缓存（8.5.2）；宿主集成（8.5.3） | LLVM ORC lazy、wasmtime |
| 2 | 分层：O0 + Fastalloc（12.5）为基线层，插调用 / 回边计数；热函数后台以 O2 重编、换入口；旧代码按 8.5.2 失效、回收 | HotSpot C1→C2、V8 Sparkplug→TurboFan |
| 3 | 画像进 IR、猜测守卫、退回元数据（帧状态穿过所有 pass 与寄存器分配；regalloc2 不给栈映射，需自己补）、OSR、安全点 / GC 栈映射、内联缓存；Truffle 式部分求值（sccp + inline + canonicalize 已有雏形） | HotSpot C2、Graal、TurboFan |

  阶段 3 **只在有动态语言前端时做**，是否做由用户定，现不排。

#### 8.5.2 代码缓存：分配、回收、失效（重点）

代码缓存是 JIT 的核心数据结构（HotSpot 的 CodeCache / nmethod、V8 的 code space、Graal 的 InstalledCode）。`CodeCache` 是 `jit/` 里的结构体，
**由调用方持有**（不是全局的，同一进程可以有多个）。

- **分配**
  - 预留大块连续地址（如 aarch64 128MiB，让所有 JIT 代码都在 `bl` 的 ±128MiB 内，函数间直接调用不用跳板；x86 rel32 为 ±2GiB），按需提交页。
  - **分段**（同 HotSpot 分段代码缓存）：桩 / 跳板段、基线代码段（短命、换得勤）、优化代码段（长命），分开放以减少碎片；
    代码的元数据（重定位、展开信息、符号、依赖）放在可执行内存之外的普通内存。
  - 段内：块内顺序分配，加按大小分级的空闲表复用回收的空间；对齐取 `Layout::code_align`。
  - W^X：Linux 用**双映射**（同一物理页映射为可写和可执行两个地址，写入不用来回 `mprotect`，别的线程照常执行）；
    Apple Silicon 用 `MAP_JIT` + 每线程 `pthread_jit_write_protect_np`。写完必须刷指令缓存（aarch64 `sys_icache_invalidate` / `__clear_cache`；
    RISC-V 要让所有核心都刷，`fence.i` 只管本核）。
  - **无锁并行装入**：编译任务（moremath `split`）只在普通内存里产出"可重定位的代码块"（字节 + fixup + 元数据）；
    由持有 `&mut CodeCache` 的线程统一分配、复制、填重定位、刷缓存、发布（同 V8：后台编译、主线程装入）。这样不需要锁，守第 3 节。
- **回收**
  - 什么时候：函数被更高层的版本替换、模块卸载、代码失效、缓存满了要淘汰冷的基线代码（同 HotSpot 的 code cache flushing）。
  - 难点：正在执行的代码、返回地址还在某个线程栈上的代码、还被没改写的调用点指着的代码，都不能释放。
  - 阶段 1 的做法：**借用检查保证**——可调用的函数句柄借用缓存（`JitFn<'c>`），释放要 `&mut CodeCache`，句柄还在时编译不过；
    回收分两步：`retire`（标记）→ `collect`（调用方保证没有线程在执行已退役的代码时调用，真正释放）。
  - 阶段 2 起（正在运行时要换代码）：静态借用不够，需要静止点 / 纪元（epoch）或在安全点扫栈（HotSpot 做法，依赖栈回溯）；涉及第 3 节的原子 / 锁，见下面"冲突"。
  - 释放时：注销 `.eh_frame`（`__deregister_frame`）、perf map 与调试器里的条目；把内存填成陷阱指令（`brk` / `ud2` / `ebreak`），让残留跳转立刻崩而不是乱跑；
    还回空闲表，整块空了就归还系统（`madvise` / `munmap`）。
  - 碎片：代码里有绝对地址和返回地址，**不能移动、不压缩**；靠分段与大小分级缓解。
- **失效**
  - 原因：被调函数重编（换层）、符号重定义（REPL 式重定义）、外部符号重绑定、（阶段 3）猜测前提被打破。
  - 机制：函数间调用先一律经**间接槽**（每个函数一个入口槽，类似 PLT / GOT）；失效 = 改写一个槽，指向新代码或"解析 / 编译"桩，不改指令。
    以后热路径改成直接 `bl` 时，要记"谁调用了谁"的依赖表（同 HotSpot nmethod dependencies、Graal Assumptions），失效时改写所有调用点；
    运行中改指令要守各架构的交叉修改代码规则（aarch64 只能原子改 `B` / `BL` / `NOP` 等），所以优先改数据槽。
  - 状态机（同 HotSpot）：`Live` → `NotEntrant`（入口槽改指解析桩，新调用不再进来）→ `Retired`（没有执行中的了）→ `Freed`。
  - 依赖记录：`Dependency { code, on }`，`on` 为符号地址、被调函数的版本、（阶段 3）猜测守卫；某个前提变化时，把依赖它的代码全部转为 `NotEntrant`。
- **已实现（阶段 1，jw238-74，a535f4bb2）**：`CodeCache`（`jit/code_cache.rs`）与 `CodeBlock` / `CodeReloc` / `CodeTier` / `CodeState` / `Dependency` /
  `DependsOn` / `Freed` / `JitFn`。
  - 可执行内存在 `jit/exec_memory.rs`（mlirtarget 里 `unsafe` 只在这个文件）：macOS `MAP_JIT` + `pthread_jit_write_protect_np`，Linux memfd 双映射，
    写完刷指令缓存（aarch64 `dc cvau` / `ic ivau`，RISC-V `riscv_flush_icache` 全核，x86 不刷）；代码区旁边一块普通读写的数据区（±2GiB 内）放数据对象、GOT 槽与 `.eh_frame`。
  - 缺省 128MiB = 桩 8MiB + 基线 56MiB + 优化 64MiB，数据区 64MiB（`CodeCache::with_sizes` 可改）；段内顺序分配 + 大小分级空闲表（`jit/segment.rs`）。
  - 装入 `install` / `install_data` / `install_module`（一个模块的代码块与数据块一次装入、可互相引用）：先分配、再填重定位（复用 `LinkArch::apply`，含 GOT 槽、
    RISC-V hi / lo 配对）、复制、刷缓存，最后发布；出错时本次分配全部还回、什么也不发布。
  - 每个函数一个**入口桩**（`ldr x16, #8; br x16; .quad 槽` 等，槽在桩里）：对函数的调用与取地址都指向桩，`JitFn::addr` 给桩地址；调宿主函数的调用经跳板（同样的桩）。
    懒编译用 `reserve(名字, 编译桩)` 先建桩。
  - 失效：`not_entrant` / `add_dependency` / `invalidate`；回收：`retire` → `collect`（填陷阱指令、还回空闲表、整段空了还页，返回 `Freed` 带 `.eh_frame` 供注销）。
  - 本机 aarch64 测试真的执行装入的代码（换版本、跳板、数据、懒编译桩、失效、回收复用）；Linux aarch64 / riscv64 与 x86_64 macOS 只做了交叉 `cargo check`。
  - 未做：`.eh_frame` 注册与 perf map（宿主集成，8.5.3，2a）；淘汰冷基线代码的策略；阶段 2 的原子改槽（见下"冲突"）。
- **冲突（待用户定）**：阶段 0、1 不碰；阶段 2 起，别的线程正在执行时改写入口槽要原子写（第 3 节：原子"尽可能不用、逐个讨论"），
  共享缓存的发布要同步（第 3 节：禁止锁），gdb / lldb 的 JIT 接口要求全局变量 `__jit_debug_descriptor`（第 3 节：禁止全局变量），
  用信号处理做隐式空指针检查 / 安全点轮询也要全局状态。做到阶段 2 之前要用户特批或另定方案。

#### 8.5.3 宿主集成

- 刷指令缓存、W^X 见 8.5.2。
- 展开信息：JIT 代码的 `.eh_frame` 注册给运行时（`__register_frame`），否则 Rust 的 panic 展开与栈回溯穿不过 JIT 代码。
- 性能分析：写 `/tmp/perf-<pid>.map`（perf）；调试器接口受第 3 节限制（8.5.2"冲突"）。
- 调用约定：本机 macOS arm64 与现用的 Linux AAPCS64 不同（变参全上栈、x18 保留、窄整数参数由调用方扩展等），要有 Apple arm64 约定（12.12）；
  x86 宿主要先有 llvm → x86 选指令与寄存器分配（12.11）。

## 9. moremath

moremath（`crates/moremath`，0.2.4）：bf16 / f16 / tf32 / u1 / u4 / i4 等标准库之外的数值类型、位模式、IEEE 舍入与转换，
以及执行器 `Executor`（`ThreadSingle` / `ThreadMulti`）。使用 std。
- `Executor::split(|s| s.spawn(..))`——作用域式拆任务（同 `thread::scope`），任务可借用调用方、可嵌套再拆，返回时全部完成；
  `Exec`（7.1）是它的 dyn 形式。
- `Executor::execute_ordered(tasks, each)`：按顺序回调 / 流式执行，任务并行、结果按任务顺序逐个交给回调（缺省实现先收集再回调；`ThreadSingle` 跑一个回调一个；`ThreadMulti` 每个槽位
  一个完成标志，调用线程按顺序等下一个、等的时候先帮自己这批再帮别的批）。子任务用 `split` 嵌套拆分。

## 10. 命令行工具（用户 2026-12-06 定；2026-12-09 删 ulang）

- 命令行工具在根包 `src/main/`，每个文件一个，名字带 `uno` 前缀：`uno-opt`（对应 mlir-opt）、`uno-mc`（llvm-mc）、`uno-readelf`（llvm-readelf）、`uno-ld`（ld.lld）。
- **没有编译器驱动**：原先对标 clang 的 `ulang` 已删除（用户 2026-12-09 定，提交见 12.8），它的工作分两处接走：
  - **`.rs`**：`exts/rustc_codegen_mliruno` 自己跑完流水线（sroa → mem2reg → instcombine → cse → 选指令 → 寄存器分配，目标与扩展取
    `--target` / `-Ctarget-feature`），经 mlirtarget 的 `Target` + `OsFile`（8.4）直接写出 `.o`；链接由 rustc 驱动（调它配置的链接器）。
    `--emit=llvm-ir` 仍输出 llvm 方言。
  - **`.mlir` / `.s` / `.o` / `.a`**：流水线用 `uno-opt -p` 写全（没有 `-O` 级别；选指令的 `march` / `abi`、寄存器分配的 `const-pool` / `fpr-spill`
    是 pass 选项），`--target=<三元组> -march= -mabi=` 定目标机器，`-c` / `-S` 经 `ElfObject` / `AsmText` 写出 `.o` / `.s`；`.s` → `.o` 用 `uno-mc`；
    链接用 `uno-ld`（`.o` / `.a`、`-T` 链接脚本、`-l` / `-L`、`-e`、`-o`、`-m`，经 `Linker` + `OsFile` 写出；不自动加 crt / libc）。
  - 例（riscv32，llvm 方言）：`uno-opt x.mlir --target=riscv32 -march=rv32imafdc -mabi=ilp32d -p 'builtin.module(sroa{ptr-bits=32},mem2reg,instcombine,cse,
    convert-llvm-to-riscv{march=rv32imafdc abi=ilp32d},riscv-regalloc{march=rv32imafdc})' -c -o x.o`；arith 等上游方言把前段换成
    `convert-scf-to-cf,convert-arith-to-riscv{..}`。`scripts/riscv32/parity.py`、`run.sh` 即这样调用。
- 源语言前端不自己写（C/C++ 前端 cfront 已放弃）：**用 rustc 做前端**，写 rustc 代码生成后端 `exts/rustc_codegen_mliruno`。
  - rustc 负责解析、类型检查、借用检查、单态化；后端把 MIR 翻成 llvm 方言 IR，用 mliruno 解析校验后输出（`--emit=llvm-ir`）。
  - 该 crate 依赖 nightly（`rustc_private` + rustc-dev 组件），**不进主 workspace**：自带 `[workspace]` 与 `rust-toolchain.toml`，按发布版本依赖 `mliruno`（本地 `[patch.crates-io]` 指向仓库）。它放在 `exts/`，不算 mliruno 的 crate 之一（所以不受"不新增 crate"限制）。
  - 后端的流水线见上；选指令为 `convert-llvm-to-riscv` / `convert-llvm-to-aarch64`，寄存器分配为 `riscv-regalloc` / `aarch64-regalloc`。
    riscv64、aarch64 有 llvm → 目标机的下降（x86 未做）。
  - 后端只翻译单态化后可达的基本块（同 rustc 的 `mono_reachable`），走不到的块只留 `llvm.unreachable`。
  - 寄存器分配交给 regalloc2（`=0.15.2`，Ion；mlirpass `transforms/regalloc.rs` 是通用部分，`regalloc_prog.rs` 把函数交给
    regalloc2 的 `Function`）。寄存器类型的值是 vreg；物理寄存器的值（实参、返回值、调用的隐式结果）是固定约束，不可分配的寄存器
    （零寄存器、sp、帧指针等）的值不参与；读改写 op 的结果复用绑定的 operand；调用破坏可分配的调用者保存寄存器。
    多后继跳转里带实参的边与关键边先拆块；分配后按 regalloc2 的搬运补拷贝 / 读写栈槽，删掉块参数与跳转实参；
    用到的被调用者保存寄存器在序言 / 尾声里保存恢复，帧对象经帧指针访问。各目标只给：寄存器表 `RegFile`（数据）、
    op 角色表 `Roles`（op 结构体实现 `MachineOp`：拷贝、绑定、调用、返回、落空、相对 sp 的偏移，登记即 `add`）、
    跳转实参用行为"分支"（`BranchTable::machine`），以及发射 `Isa`（寄存器类型、拷贝、读写栈槽、调 sp、无条件跳转）。
    riscv：`t3` 留给 `auipc` 重算、`t6` 现算大偏移，帧指针 s0，没人用的整数结果写 `x0`。aarch64：x14 现算大偏移，
    x18 保留，帧指针 x29；编号 31 的入口块参数里第一个是进入时的 sp、其余是零寄存器（选指令保证次序）。
  - 选指令的值约定（两个目标相同）：整数、指针都在 64 位寄存器里，`i8` / `i16` / `i32` 符号扩展，`i1` 为 0 / 1。
  - 调用约定（LP64D）：整数 a0–a7、浮点 fa0–fa7，浮点寄存器用完占剩下的整数寄存器（fmv），再用完按次序上栈（每个 8 字节）。
    调用方选指令时用 `addi sp, sp, 0` 标出"调用时的 sp"并往它上面存实参，寄存器分配把它换成序言后的 sp、在帧底留出实参区；
    被调用方从进入时的 sp（经帧指针）读。
  - 调用约定（AAPCS64）：整数 x0–x7、浮点 v0–v7，用完的按次序上栈（每个 8 字节）；"调用时的 sp"用 `add sp, sp, #0` 标出。
    窄整数实参与返回值的高位不定（与 RISC-V 不同），收到时按值的约定扩展。`bl` / `blr` / `ret` 带隐式读写（同 riscv 的 `call` / `jr`）。
  - 全局数据 `llvm.mlir.global` 由 mlirtarget 的 `GlobalData` 输出（见 8.2）。
  - 语义验证（tests/ 下，各用例与普通 rustc 的结果比对）：`run.sh` 借上游 mlir-translate / llc；`run-riscv.sh` 全走 mliruno
    （后端出 riscv64 `.o`，本机 ld.lld 与 musl 静态链接，docker `mliruno-cross` 里 qemu-riscv64 运行）；`run-aarch64.sh`
    同样全走 mliruno（后端出 aarch64 `.o`，容器里 aarch64-linux-gnu-gcc 与 glibc 静态链接，qemu-aarch64 运行）。

## 11. 重构与迁移计划（用户 2026-12-07 定，进行中）

起因：mlirpass 有约 700 个顶层自由函数，很多在各文件各拷一份；`SsaCfg` 有 100 个公开方法，几乎都是 `xxx(id, ..)`；
8 个行为表各自重复同一套"表 + Handler + 适配器"；`src/ext.rs` 给外部类型挂扩展 trait 打补丁。本节是整体的搬运计划，
完成一项更新一项，全部完成后把结论并入前面各节、删掉本节。

### 11.1 原则

- **定义 = 一个结构体 + 一个 trait**；**注册只是一个操作**（`table.add::<T>()`）。
- **多用 table 和 ref**：按 op / 类型分派的做成注册表 `Table`；查询做成持有借用的 `Ref` 句柄或类型视图。
- **方法写在定义该类型的 crate 里**（固有方法）。**禁止给外部类型挂扩展 trait**（`TypeExt` / `SsaExt` 这类是打补丁）。
- **每一种不同的情况，定义一个局部结构体 + 借用生命周期来完成**：一组函数总是传同样的 `(ssa, rw, ty, op, ..)` 时，
  把这些借用放进一个结构体，函数变成它的方法；不同情况各一个结构体，不合成大而全的工具类型，也不做只装函数的空类型。
- **每一个特殊结构体、局部结构体都单独一个文件**。
- 自由函数：**重复的、跨文件用的**一律收成方法；只在一个文件里用的私有辅助函数保留。
  同名但语义不同的不是重复（如 behaviors 里"读常量"的 `int_const` 与 passes 里"造常量"的 `int_const`）。
- 行为表的东西"要么是 pass，要么是 behavior"：`Rewriter` 只负责改 IR，不代理行为查询。
- 建常量用短构造函数还是 `X { .., ..Default::default() }` 不作要求。

### 11.2 `SsaCfg` → `ssacfg/` + Ref 句柄

现状：`ssacfg.rs` 已拆成 `mlirformat/src/ssacfg/`（`slab.rs`、`row.rs`、`links.rs`、`op_node.rs`、`value_data.rs`、`block_data.rs`、
`region_data.rs`、`def.rs`、`value_use.rs`、`at.rs`、`block_ops.rs`、`preorder.rs`、`mapping.rs`、`resource.rs`、`ssa_error.rs`、`mod.rs`），
四种 Ref 已加（`op_ref.rs`、`value_ref.rs`、`block_ref.rs`、`region_ref.rs`，3453b3805）：方法体都在 Ref 上；`SsaCfg` 上按 id 的旧方法已全部删除（0dda04420 及本次），入口已改回 `op` / `region`。

目标：

- 四种句柄，各一个结构体、各一个文件：`OpRef`、`ValueRef`、`BlockRef`、`RegionRef`。
- **查询和修改都在 Ref 上**，不另设 `OpMut` 之类的类型。句柄按借用方式参数化：`OpRef<S> { ssa: S, id }`，
  查询写在 `impl<'s, 'a> OpRef<&'s SsaCfg<'a>>`（按值取 `self`，返回的引用活到 `'s`，所以 `let xs = ssa.op(o).operands();`
  之后还能用），修改写在 `impl<'s, 'a> OpRef<&'s mut SsaCfg<'a>>`；可变句柄 `.read()` 得只读句柄。不用 `Deref` 泛型 impl：
  那样查询只能借 `&self`，临时句柄一丢返回值就失效。读写冲突由借用检查保证，不做运行时检查。
- 入口：`ssa.op(id)` / `ssa.value(v)` / `ssa.block(b)` / `ssa.region(r)`（只读），`ssa.op_mut(id)` / `value_mut` /
  `block_mut` / `region_mut`（可改）。迁移期间曾暂叫 `op_ref` / `region_ref`，旧方法删完后已改回。`&Operation` 用 `OpRef::data()`。
- 热点访问保留 `#[inline]`；产物速度不能退（bench：canonicalize 指令数）。

方法去向（旧 `ssa.xxx(id, ..)` → 新）：

| 句柄 | 方法 |
|---|---|
| `OpRef` | `exists`（原 `contains`）、`data`（原 `op`）、`get::<T>`、`is::<T>`、`name`、`dialect`（新，`.` 之前的方言名）、`operands` / `operand`、`results` / `result`、`successors`、`regions` / `region`、`group_range`、`group_sizes`、`operand_group` / `result_group` / `successor_group` / `region_group`、`attrs` / `attrs_mut`、`loc` / `set_loc`、`parent_block`、`parent_op`、`next` / `prev`（原 `next_op` / `prev_op`）、`ancestors`、`is_before`、`preorder` / `postorder`、`is_lent`；修改：`insert`、`detach`、`move_to`（原 `move_op`）、`erase`、`set_operand`、`set_operand_group`、`erase_operands`、`erase_results`、`set_successor`、`replace`（原 `replace_op`）、`update`、`rewrite`、`clone_op`、`split_block`（在该 op 处切块） |
| `ValueRef` | `exists`（原 `has_value`）、`ty`（原 `value_type`）、`loc`（原 `value_loc`）、`def`、`defining_op`、`defining::<T>`（新，原 `def_of`）、`block`（新，值所在块，原 `block_of`）、`uses`、`has_uses`；修改：`set_ty`、`set_loc`、`define`（填 `Forward` 占位）、`replace_all_uses`、`replace_uses_if` |
| `BlockRef` | `exists`（原 `has_block`）、`parent`（原 `block_parent`）、`parent_op`（原 `block_parent_op`）、`args`、`preds`、`first_op` / `last_op`、`len`（原 `block_len`）、`ops`（原 `block_ops`）、`index`（新，在 region 里第几个）；修改：`add_arg`、`insert_arg`、`erase_arg`、`replace_all_uses`（原 `replace_all_block_uses`）、`splice`、`move_to`（原 `move_block`）、`erase` |
| `RegionRef` | `parent`（原 `region_parent`）、`blocks`；修改：`add_block`、`insert_block`、`splice`（原 `splice_region`）、`erase`（原 `drop_region`） |
| `SsaCfg`（保留） | `new`、`top`、`fork`、`create`、`create_block`、`create_region`、`forward`、`undefined`、`erase_blocks`、`erase_ops`、`absorb`、`lend`、`unlend`、`resources` / `resource` / `set_resource`、`all_ops` / `all_values` / `all_blocks` / `all_regions`、`sketch` |

新查询的落点：

- 符号表：`SymbolTable`（一个结构体 + 一个 trait，单独文件），**带缓存**（用户 2026-12-07 定，同 MLIR 的 `SymbolTable` /
  `SymbolTableCollection`）：
  - 建表时扫一遍符号表 op 的 region，把带符号的 op（经 `Symbol`）记成 `名字 → OpId` 的哈希表；之后 `lookup(name)` 为 O(1)，不每次线性扫描。
  - 一个 pass 里多张符号表（如嵌套的 module）按符号表 op 缓存，各建一次；增删、改名符号经 `SymbolTable` 的方法进行，同步更新缓存。
  - 缓存不存在 `SsaCfg` 里：由用它的 pass（inline、sccp、symbol-dce 等）或 mlirtarget 在一次运行里持有，借用 IR 时有效。
  - "离某 op 最近的符号表"从 `OpRef::ancestors` 往上找第一个带 `SymbolTable` trait 位的 op。不往 `SsaCfg` 上加。
  - 引用按名字（`@foo`），没有"谁引用了这个符号"的 use 列表；需要时由 pass 自己扫（同 MLIR `getSymbolUses`）。
- 符号名、可见性、链接属性（用户 2026-12-07 定）：`Symbol` trait（在 mlirformat，mlirpass 与 mlirtarget 都要用），
  由带符号的 op 结构体（`func.func`、`llvm.func`、`memref.global`、`llvm.mlir.global`、`llvm.mlir.alias`、`llvm.mlir.ifunc`、
  `builtin.module` 等）各自实现，从自己的字段返回，不按属性名在 `Operation` 上查：
  - `name()`：`sym_name`。
  - `visibility()`：符号可见性 `public` / `private` / `nested`（`sym_visibility`，缺省 `public`）。
  - `linkage()`：**链接属性，必须给出**，类型化的枚举 `Linkage`（同 LLVM `LinkageTypes`：`external`、`available_externally`、
    `linkonce`、`linkonce_odr`、`weak`、`weak_odr`、`appending`、`internal`、`private`、`extern_weak`、`common`）。
    llvm 方言的 op 取自己的 `linkage` 字段；没有该字段的 op（`func.func`、`memref.global` 等）按各自语义给出缺省值，写在各自的实现里。
    mlirtarget 据此决定 ELF 符号绑定（局部 / 全局 / 弱）与 COMDAT，不再自己按可见性推断。
  - 有哪些 op 带符号用一张 `Table` 登记。`ext.rs` 的 `OperationExt::symbol_name` / `visibility` 删除。

步骤：

1. 加四种 Ref，旧方法暂时保留并转调 Ref（行为一致、不掉速度），提交。
2. 按目录逐步把调用改成 Ref，每迁完一块提交一次；新写的代码一律用 Ref。
3. 某个旧方法全仓库没有调用后，从 `SsaCfg` 上删掉；最终 `SsaCfg` 只剩上表"保留"一行。

### 11.3 类型视图与常量

- `MemRefType`、`VectorType`、`TensorType`（mlircontext，一个结构体一个文件）：借用 `&Shaped`，各自实现 `TryFrom<&Type>`
  （写法同寄存器 `impl TryFrom<&Type<'_>> for Gpr`，对应 MLIR 的 `dyn_cast<MemRefType>`）。共有查询（`rank`、`shape`、`elem`）
  由一个 trait 给出；`is_scalable` 只在 `VectorType`；memref 的 layout、memory space 在 `MemRefType`。
- mlirpass 里手写的 `ShapedKind::MemRef / Vector / Tensor` 判断（约 60 处、20 个文件）与 `is_memref` / `is_scalable` / `rank`
  自由函数全部换成 `XxxType::try_from`。
- 常量：**"这个值是不是常量"归 fold 行为**（fold 表的 `constant_value`）；**"从常量里取整数 / index / i64 / bool / 是否为 1"
  是 mlircontext `Const` 的方法**。`Rewriter` 上的 `const_int` / `const_index` / `const_i64` / `const_bool` / `is_const_one` 删除。
- 具体 op 的含义放在 op 上：如 `arith.constant` 的整数值是 `arith::Constant` 的方法。

### 11.4 行为表 → 泛型 `Table<H>`

- 一个泛型注册表 `Table<H: ?Sized>`（`behaviors/table.rs`）：按完整 op 名存 `Box<H>`，提供 `add` 与查找。
- `EffectsTable`、`FoldTable`、`BranchTable`、`RegionBranchTable`、`PromoteTable`、`RuleTable`、`InlineTable`、`GeneralizeTable`、
  cse 的 `Table` 全部换成它的实例；各自重复的 `new` / `add` / `by_name` / 查找删除。
- 每种行为只留自己的 trait；各行为的私有 `Handler` 镜像 trait 能消就消，需要类型擦除的统一经一个 `Typed<T>` 适配
  （6 个 `Typed` 已合成一个）。
- 44 个 `register` 自由函数收成 `table.add::<Op>()`。
- `Behaviors` 仍是几张 `Table` 的组合。

### 11.5 寄存器分配：替换 `Machine`

- 原来 `transforms/regalloc.rs` 的 `Machine` trait（22 个方法；`Riscv`、`Aarch64` 各实现一遍）已替换（用户拍板用 regalloc2）：
  - 分配：regalloc2 `=0.15.2` 的 Ion（`exts/riscvc` 同版本）。
  - 寄存器描述：数据 `RegFile`（每类：调用者保存 / 被调用者保存的可分配寄存器、丢弃寄存器、缺省类型；sp / fp / lr 编号）。
  - 指令查询：op 角色表 `Roles`（`Table<dyn Role>`，op 结构体实现 `MachineOp`）；跳转实参用行为"分支"（`Branch`，riscv / aarch64 的跳转已实现）。
  - 每个目标剩下的 trait `Isa`：`regs`、`roles` 两张表，`reg_of` / `assign` 两个寄存器类型方法，`prepare`（可选），
    发射 `mv` / `load` / `store` / `add_const` / `jump`。
  - 选指令（`llvm_to_riscv` / `llvm_to_aarch64`）的平行复制不在此列。

### 11.6 删除的东西

- `mlirpass/src/ext.rs`（`TypeExt`、`SsaExt`，以及 `lib.rs` 里的导出）：分别由 11.3 的类型视图、11.2 的 Ref 取代。
- `Rewriter` 上代理行为查询的方法（`const_*`、`successor_operands`）与重复 `SsaCfg` 的 `def<T>`。

### 11.7 分工与进度

| 项 | 负责 | 状态 |
|---|---|---|
| 11.2 拆 `ssacfg/` | jw238-e5 | 完成（5d569745e） |
| 11.2 Ref 句柄 + mlirformat / mlirtarget / `src/main` / `exts` 调用迁移、删旧方法 | jw238-e5 | Ref 已提交（3453b3805、dffb5a522）；mlirformat / mlirtarget 已迁（b5a7ae84b），`src/main` 已迁（c356ca440），`exts/rustc_codegen_mliruno` 不用 `SsaCfg`；mlirpass 由 cf / f2 迁完（fd800e300 等）；旧方法全部删除、`op_ref` / `region_ref` 改回 `op` / `region`，完成 |
| 11.2 mlirpass `behaviors/` 调用迁移 | jw238-cf | 完成（c0e3fbbea）；bench：`Table` 单项不经 `Vec`（1a191d7dc） |
| 11.2 mlirpass `passes/` 调用迁移 | jw238-f2 | 完成（1510d08f0、b5a0abc2f、b5b19e3f2、d20599fc7）；inline / sccp / symbol_dce 的符号查找等 e5 的 `SymbolTable`；`conversions/convert_to_llvm.rs`（同事未提交的新文件）未迁 |
| 11.3 类型视图、`Const` 方法、fold 认常量 | jw238-cf | 完成（a489f9a70；behaviors/ 换视图 42479987a） |
| 11.3 passes/ 调用换成类型视图 | jw238-f2 | 完成（fd0615584）：`ShapedKind::` 判断与 is_memref / is_kind / shaped_kind / rank 自由函数已换成视图；构造 `Shaped` 处不动 |
| 11.4 泛型 `Table<H>` | jw238-cf | 完成（2bf55c82f）：`Table<H>` / `Entry<T>` / `Typed<T>` 在 mlirformat（e5 的 Symbol 表也要用）；孤儿规则下 mlirpass 各表是包一层 `Table` 的新类型（Deref 到 `Table`，`add::<T>()` 共用）；行为 register 函数已内联进 `upstream()`；`RuleTable` 按值登记规则、保留自己的 `add`；`GeneralizeTable` 已换（e8058b66a）；cse 的 `Table` 是表达式哈希表、不是行为表，不改 |
| 11.2 `Symbol` trait + 带缓存的 `SymbolTable` | jw238-e5 | `Symbol` / `Linkage`（4dd0995d6）、带缓存的 `SymbolTable` + `SymbolTables` + `Table<dyn SymbolOp>`（c356ca440）已提交；inline / sccp / symbol_dce 改用（d783bfd6a）；mlirtarget 按 `linkage()` 定 ELF 绑定（`Binding::of`：private / internal 局部，linkonce / weak / extern_weak / common 弱）已完成；可合并的（linkonce / weak）单独成节（`.text.<名>` / `.data.<名>` 等）并以符号名为签名写 COMDAT 节组（`SHT_GROUP`，成员带 `SHF_GROUP`），链接器同签名只留一份，完成 |
| 11.5 regalloc2 替换 `Machine` | jw238-e5 | 完成：riscv / aarch64 端到端各 10/10；O0 也用 Ion（Fastalloc 未接） |
| 11.6 删除 `ext.rs` 与 `Rewriter` 代理 | jw238-cf | 完成（ext.rs 42479987a；const_* a489f9a70；def / constant / successor_operands e8058b66a） |

### 11.8 规矩

- 每步只要求 `cargo check` 通过；测试由负责测试的会话跑。迁完一块用 bench 看 canonicalize 指令数，产物速度不能退。
- 只提交自己的改动（`git commit -- <路径>` 或临时索引），不撤别人的暂存；搬代码用脚本，不手抄。
- 不加自由函数、不加扩展 trait、不加 `pub mod`；`pub` 取最小可见性。

## 12. 问题列表（用户 2026-12-09 定）

与 LLVM / MLIR 相比还缺的能力。12.1–12.3 是当前**最高优先级**，排在其他新功能之前；其余按列出顺序记录。全部条目都已排出，负责人见 12.8（由 jw238-f3 分派，不问用户）。
每项完成一部分就更新本节的现状与数字，全部完成的条目删掉、结论并入前面各节。

### 12.1 op 源位置与 pass 报错位置

- 现状：解析器不记录 op 在源文件里的位置。`OpRef::loc` / `ValueRef::loc` 只保存文本里明写的 `loc(..)` 字符串（`Option<Str>`），
  没写 `loc(..)` 的 op 没有任何位置；`PassError` 只有 pass 名与消息，不指向 op，也没有位置。
- 后果：pass 报错无法定位到源码；上游所有 `-verify-diagnostics` 类测试（各 `*-invalid.mlir` 等）都过不了
  （SCF/one-shot-bufferize-invalid 曾是假通过）。
- 目标：解析时为每个 op 记下源位置（文件、行、列，与显式 `loc(..)` 并存）；pass 报错指向出错的 op 并带上它的位置；
  uno-opt 支持 `-verify-diagnostics` 的比对。位置的存放方式（`SsaCfg` 里另开一列还是并进 `loc`）由负责人定，定了写进本节；对解析速度与内存的影响量出来写进本节；
  负责 jw238-be（用户 2026-12-09 排出，见 12.8）；产物速度与解析速度不能退（bench）。
- 做法（jw238-be 定，2026-12-09）：
  - 存放：`SsaCfg` 的 op 节点（`OpNode`）另带一个 `u32`，记读入时 op 在源文本里的起点（字节偏移，同 `ParseError::offset`；
    同 MLIR，起点含结果名）；不是读入的 op 没有。`OpRef::source_offset()` 取出。不并进 `loc`：`loc` 是 IR 的一部分（要打印、
    要随 op 搬动），源位置只是这次读入的事实；行列由工具按偏移在自己手里的源文本上算（`SsaCfg` 不存源文本、不存文件名）。
    并行读入的 region 用同一段源文本的绝对偏移，fork / 并回时随节点走。
  - 代价（b2000，单线程，scratch bench）：解析 1.161G → 1.167G 条指令（+0.5%，噪声量级）；峰值内存 93.3 → 95.1 MB
    （+1.9%，每个 op 8 字节：节点 8 字节对齐）。canonicalize 指令数不变。
  - 报错：`PassError` 带一条或几条错误（出错的 op，原因），同 MLIR 一次失败可报几条（缓冲化先报原因、再在 op 上报
    "failed to bufferize op"）；`PassError::at(op)` / `also(op, 原因)`。转换失败、pass 跑错了 op、one-shot-bufferize
    （分析与缓冲化）、bufferization-lower-deallocations 已指向 op；uno-opt 报 `file:line:col: error: <pass>: 原因`，
    `-verify-diagnostics` 逐条核对。`expected-error @+1`（`@` 前有空白，上游的常见写法）以前被静默跳过，造成 6 个假通过，已改。
  - 缓冲化的错误带 op（jw238-1f，2026-12-11）：行为 `Bufferize` 与 `BufferAnalysis` / `Bufferizer` 的失败由 `String` 改为
    `BufferizeError`（原因 + 出在哪个 op 上）；`BufferAnalysis::buffer_type_in` 把某值所属 op 的 `buffer_type` 报的错记在那个 op 上
    （里层先记的不覆盖），one-shot-bufferize 报原因时指向它，"failed to bufferize op" 仍报在正在缓冲化的 op 上
    （同 MLIR：`scf.yield` 缓冲化时 `scf.if` 报 "incompatible buffer types on then/else branches"）。SCF/one-shot-bufferize-invalid 通过。
  - 其余 pass 的报错补 op（jw238-1f，2026-12-11）：func-to-llvm（跑错 op、bare-ptr 的 memref、签名转换报错指向所在函数 / 调用 /
    返回）、llvm-to-riscv / llvm-to-aarch64（跑错 op、函数体里的参数类型报错指向函数）、并行转换归还借出 op 失败、
    bufferization-lower-deallocations、scf-forall-to-parallel、expand-realloc、static-memory-planner-analysis（指向函数）、
    buffer-results-to-out-params（指向函数或调用）。`PassError::or_at(op)`：里层没指向 op 时才指向外层的 op。
    仍不指向 op 的：regalloc（错误来自 regalloc2）、affine-super-vectorize 的选项检查（与 op 无关，同 MLIR）、
    buffer-deallocation-simplification 转报规范化驱动的错误（不收敛，与 op 无关）。
  - 未做：op 校验器（12.13）报的错。上游 234 个 `-verify-diagnostics` 文件现过 9 个；不过的里约 114 个卡在命令行（多是没有的 test-* pass）、48 个卡在未注册的 op、约 24 个是期望的错误没报出（多为校验器）。

### 12.2 上游 fixture 通过率

- 对照手段：`scripts/fixtures/upstream_run.py --opt <uno-opt>`（简易 lit，把 RUN 行里的 mlir-opt 换成 uno-opt，用 FileCheck 判定）；
  基准为本地 mlir-opt 能过的文件（本地没编 test-* pass），约 660 个。
- 现状：2026-12-07 记录为 152 / 660；2026-12-09 重跑基线仍为 152，补 `buffer-deallocation-simplification`（`BufferOrigin` 来源分析）后 153；再补 `scf-for-to-while`、`scf-forall-to-for`、`scf-forall-to-parallel`、`scf-parallel-for-to-nested-fors`、`static-memory-planner-analysis` 后 159；be 的 12.1（28bfcbce7）新过 2 个，同时纠正了 6 个假通过（`expected-error @+1` 带空格的声明以前被跳过，见 12.1；这些报错来自 op 校验器，见 12.13），为 155 / 660；1f 的 12.1 余下（缓冲化错误带 op，2026-12-11）新过 SCF/one-shot-bufferize-invalid，现为 **156 / 660**。
- 已知卡点：12.1 的源位置（所有 `-verify-diagnostics` 测试）；带未注册 op（test 方言）的整个文件；缺 pass——
  affine 的 fusion / tiling-validity / dma-generate / pipeline-data-transfer / parallelize / simplify-structures（需要 Presburger：
  IntegerRelation / Simplex / FM，mliruno 没有）、bufferize 的 ownership-based-buffer-deallocation / buffer-deallocation-simplification、
  linalg 的 tiling / vectorization / block-pack-matmul / fold-unit-extent-dims / parallel-loops 等、sparse_tensor（方言目录为空）。
- 目标：按"卡住的文件数"从多到少逐项补；每次补完重跑 upstream_run.py 并在此更新数字。负责 jw238-b4（自称 f2，用户 2026-12-09 排出，见 12.8）；
  `-verify-diagnostics` 一类归 12.1（be），做完后由 b4 重跑计数。

### 12.3 LLVM 式中端优化

- 起点：没有 LLVM 那套 IR 优化，流水线只有 mem2reg → canonicalize → cse → 选指令 → 寄存器分配；
  没有 SROA、instcombine、GVN、循环优化（除 `loop-invariant-code-motion` 外：unroll、rotate、强度削减、归纳变量化简等）、向量化器（循环 / SLP）。
- 后果：产物质量明显落后 clang / llc 的 -O2。
- 目标：在 mlirpass 里补齐这些 pass（作用在 llvm 方言上；能写成方言无关、只调行为的放 `passes/transforms/`），
  接进流水线（rustc 后端，与 uno-opt / 脚本里写出的 `-p`，见第 10 节）。衡量：产物速度（运行时间、指令数）对比 clang -O2，单独测，不为编译速度牺牲产物（见 bench）；
  语义用 riscvc 对拍（`scripts/riscv32/parity.py`）与 tests/ 的 `run-riscv.sh` / `run-aarch64.sh` 保证不退。
- 顺序：SROA → instcombine → GVN → 循环（rotate / unroll / indvars）→ 向量化（用户 2026-12-09 排出，负责 jw238-85，见 12.8）。
- 进度（中端 pass 放 `passes/dialects/llvm/`，llvm 方言专属）：
  - **SROA**（`sroa`，`ScalarReplacementOfAggregates`，选项 `ptr-bits=32|64`）：同 LLVM 按字节切片分区（不按字段），常量偏移的 gep、
    读写、`memcpy` / `memmove` / `memset`（intrinsic 或 C 库调用）；读写正好覆盖分区的用其类型（同宽标量互转），只被复制碰到的
    1/2/4/8/16 字节用同宽整数，其余为字节数组；复制 / 填充按分区切开；pass 内反复到不动点。接在 mem2reg 前。
    rustc 后端 5 个测试的 riscv64 指令数 2226 → 1913（−14%），alloca 652 → 10；clang 出的 C fixture 不变（本就是标量槽）；
    对拍 ilp32d O0 / O2 仍 175/178。
  - **instcombine**（`instcombine`，`InstCombine`）：复用规范化的贪心驱动，另在自己的规则表里登记 llvm 整数窥孔规则（`canonicalize`
    本身不变，上游 fixture 仍与 mlir-opt 一致）：常量折叠、恒等式、常量放右、`x-C`→`x+(-C)`、乘除取余 2 的幂→移位 / 与、
    `(x op C1) op C2` 合常量、`icmp` / `select` / 扩展截断 / `gep` / `bitcast` 的化简。在流水线里顶替 mem2reg 之后的 canonicalize。
    rustc 后端测试的 riscv64 指令数 1913 → 1716（再 −10%）；C O0 fixture 7447 → 7416；对拍不退。
  - **sroa 改名 `llvm-sroa`**（42 定，2026-12-11）：保留 LLVM 式按字节切片（中端流水线要的就是它），不对齐上游 mlir `sroa`
    （上游按类型字段拆、经 `DestructurableAllocationOpInterface`，输出本就不同）；`sroa` 这个名字留给将来与上游一致的实现，
    ~/unotest 的 `test/pass/sroa` 用例按上游写，在那之前不通过。
  - **llvm 分支化简**（`dialects/llvm/simplify_cfg.rs`，登记在 `instcombine` 的规则表里，同 cf 方言的规范化规则，上游 llvm 方言没有）：
    `llvm.br` 并入单前驱 / 越过空转块 / 统一的块参数；`llvm.cond_br` 常量条件、两个后继相同（不同操作数用 `llvm.select`）、
    后继只有 `llvm.unreachable`；`llvm.switch` 常量值、只有默认分支、去掉与默认相同的分支、越过空转块。
  - **GVN**（`gvn`，`GlobalValueNumbering`，选项 `ptr-bits=32|64`）：纯运算的跨块公共子表达式 `cse` 已沿支配树做，这里补
    ① 冗余读与写→读转发：沿支配树记"地址 → 值"，地址拆成基对象（`alloca` / 全局量 / 函数参数 / 其它）+ 常量偏移判重叠，
    没逃逸的 `alloca` 不受调用和未知 op 影响；跨块时把直接支配者到本块各路径上的写都算上；
    ② 分支条件传播：单前驱的边上条件为常量，`icmp eq x, C` 的真边上 `x` 为 `C`，`switch` 专属目标里值为该常量，
    同一对操作数的别的 `icmp` 被蕴含时（`ult` ⇒ `ule` 真、`ugt` 假）为常量。流水线：llvm-sroa → mem2reg → instcombine → gvn → instcombine → cse。
    rustc 后端 7 个程序（5 个测试 + loops、recursion）-O 指令数（c38242a80 时的后端）riscv64 1981 → 1927（−2.7%）、aarch64 1805 → 1732（−4%），
    loops 190 → 180 / 183 → 173（LLVM 99 / 86）；parity 175/178、riscv32 run.sh 三种 ABI 不退（run-riscv / run-aarch64 当时因后端别的提交退了，与 gvn 无关）。
  - **内联接 llvm**（681104587）：`inline` 的调用图节点加 `llvm.func`、边加直接 `llvm.call`；合法性同 MLIR `LLVMInlinerInterface`
    （变参、`personality` / `garbageCollector`、`noduplicate` / `returns_twice`、`byval` / `inalloca` 参数、op bundle 不内联），
    被调者入口块里常量大小的 `llvm.alloca` 挪到调用者入口块（其它位置的 alloca 不内联，上游会加 stacksave/stackrestore），
    `llvm.return` 改成 `llvm.br`；mliruno 扩展：`private` / `internal` 链接的 `llvm.func` 用完删掉（同 LLVM GlobalDCE），
    选项 `callee-limit=N`（被调者超过 N 个 op 且不是只剩一处调用的可丢弃函数时不内联）。流水线：llvm-sroa → mem2reg → instcombine →
    inline{default-pipeline= callee-limit=50} → llvm-sroa → mem2reg → instcombine → gvn → instcombine → cse。
    7 个程序 -O 指令数 riscv64 1927 → 1590（−17%，LLVM 985）、aarch64 1732 → 1409（−19%，LLVM 741）；loops 84 / 89（LLVM 99 / 86）。
    uno-opt 编译时间不变（loops / regs / args 每次约 14ms）；parity 175/175/174/175、riscv32 run.sh 三种 ABI、run-riscv / run-aarch64 10/10。
  - **instcombine 补规则**（de3cbcffe、eafbd1daa、71f307350）：只写不读的 `llvm.alloca`（连同写）删掉、从没写过的对象
    `memcpy` / `memmove` 出去删掉（`llvm/memory.rs`）；`llvm.switch` 默认分支只有 `llvm.unreachable` 时化简；常量下标的
    `getelementptr` 换成按字节的（布局与指针宽度无关时），同一基址的指针判等、`ptrtoint` 相减折成常量；不把 op 换成它自己的结果
    （走不到的块里的自引用 op，曾让 probe strs -O 崩溃）。
  - **循环完全展开**（`llvm-loop-unroll`，`LoopUnroll`，90d6c5499；mliruno 专有，上游 llvm 方言没有）：`llvm/loops.rs` 做自然循环分析
    （支配树、回边、循环体、入口边、出口），之后的循环优化共用。归纳变量（入口传常量、回边传 `iv + step`）+ 支配回边的计数出口
    （`icmp (iv + off), K`）逐轮模拟出轮数；轮数 × op 数 ≤ 32 直接展开，≤ 1024 时在函数副本上展开并跑 instcombine，不变大才展开
    （同 LLVM 估算化简后的大小）；循环外用到的值改由出口块参数传出。流水线在 gvn → instcombine 之后接
    llvm-loop-unroll → instcombine → llvm-sroa → mem2reg → instcombine → gvn → instcombine → cse。
    17 个 probe 程序 -O 指令数（inline 之后 → 现在，LLVM）：riscv64 11701 → 10132（−13%，LLVM 6323）、aarch64 11307 → 9172（−19%，LLVM 4230）；
    generics 169 → 58、iters 1094 → 559。uno-opt 编译时间 sort +16%、strs / iters +3～5%。probe 34/34、run-riscv / run-aarch64 10/10、
    parity 175/175/174/175、riscv32 run.sh 三种 ABI、unotest test/pass 175/547 不退。
  - **尾递归消除**（`llvm-tailcallelim`，`TailCallElim`，2419a1459；mliruno 专有）：自递归的尾调用（`return call` 或跳到只做 return 的块）
    改成跳回原入口（前面插新入口块），`return OP(call, x)`（整数 add / mul / and / or / xor）用累加参数；有 alloca 或变参的不改。
    接在第一轮 gvn → instcombine 之后。qemu-riscv64 里 recursion（fib / ack / hanoi）9.7s → 5.0s（LLVM 2.9s）。
  - **循环旋转**（`llvm-loop-rotate`，`LoopRotate`，2419a1459）：头里判断的循环改成入口判断一次 + 回边上判断，头里的值改由循环体 / 出口的
    块参数接。静态指令数 +0.3%、qemu 上运行时间量不出差别，**暂不进流水线**，等 CFG 上的 LICM / indvars 用它（保证执行的前置块）。
  - 运行时间（qemu-riscv64，驱动循环调 probe 10 万次，墙钟；脚本在 42 的 scratchpad m/bench.sh）：loops 204ms（LLVM 147）、iters 192（18）、
    slices 92（25）、sort 4261（577）。内联上限试过：50 → 100 时 iters 253 → 103ms、slices −11%，但 sort 变慢（200 时 8.7s，大函数里
    溢出多：sort 栈上读写 862 条 vs LLVM 283），静态指令数 +11%；先保持 50，后端寄存器分配改进后再调。
  - **循环不变量外提**（`llvm-licm`，`LoopHoist`，6e1b72c12；上游 `loop-invariant-code-motion` 只管带 region 的循环 op）：CFG 循环里
    操作数都在循环外的纯 op（算术、比较、select、转换、gep、extract/insertvalue、常量；除法只在除数是非零常量时）提到前置块，
    缺前置块就插一个；里层先提。接在最后一轮 gvn → instcombine 之后、cse 之前。
  - 动态指令数（qemu `-singlestep -d exec,nochain` 数日志，(调 11 次 − 调 1 次)/10；m/bench.sh `DYN=1`）比墙钟稳定，之后以它为准：
    loops 11698（LLVM 11926）、iters 9140（1300）、slices 5959（1467）、strs 5380（1834）、fmt 2965（1769）、intops 21758（8962）、
    floats 2445（3678）。rotate + licm 与只 licm 差别 ±1%，rotate 仍不进流水线。
  - **归纳变量范围折比较**（`llvm-indvars`，`IndVarSimplify`，随 207e08cc1 / 7b7c129c8 提交；mliruno 专有）：无符号区间分析——
    常量、`zext` / `add` / `sub` / `and` / `urem` / `udiv` / `lshr` / `select`，循环头归纳变量（进入值 + 回边上 `iv ± C`，算加法处
    的支配条件证明不回绕），支配链上 `cond_br (icmp)` 进来的边收窄；两边范围能定出结果的 `icmp` 换成常量（数组边界检查、溢出检查），
    instcombine 再删分支。范围查询按 (值, 块, 深度) 记忆化（不记时条件链上指数级，曾卡死 riscvc 的 ctzsi2_test）。
    接在 tailcallelim → instcombine 之后、unroll 之前。动态指令数：iters 9140 → 8446、slices 5959 → 5850、loops 11698 → 11678；
    回归全过（探测程序 34/34 ×2、run 10/10 ×2、parity 175/175/174/175、riscv32 三种 ABI、unotest test/pass 179/547）。
    第二轮（随 8519cb9f9 进 0.3.8）：递增变量的上界也从回边自己的条件取（旋转后的 `iv + 1 != K`、`iv + C < K`）；
    累加器（回边上的值比 acc 最多大 G，穿过加法、块参数和内层循环）按同头计数变量定出的次数 T 给范围；
    `x + y` 对 `x` 的无符号比较在加法不回绕时直接定（Rust 求和的溢出检查）。动态指令数 iters 8446 → 8250、
    slices 5850 → 5811、sort 128586 → 128187；静态指令总数 riscv64 9970 → 9936、aarch64 9091 → 9052；回归全过（unotest 198/547）。
  - **上游 `sroa`**（`Sroa`，passes/transforms/sroa.rs）：照 `Transforms/SROA.cpp` 与 `LLVMMemorySlot.cpp` / `MemRefMemorySlot.cpp`
    的 memory-slot 接口逐条移植（llvm.alloca / memref.alloca 按类型字段拆；gep / load / store / memset / memcpy / memmove、
    memref.load / store 改接子槽；bitcast / lifetime / invariant / 调试信息等挡路的使用去掉；MLIR 缺省数据布局）。
    unotest mlir23 的 LLVMIR/sroa 31/31、sroa-intrinsics 29/29、MemRef/sroa 8/8；mlir22 剩下的 6 例是旧版的子槽顺序和 test 方言 op。
    与 `llvm-sroa`（按字节切片，rustc 后端流水线用）并存：语义不同，不是新旧两套。
  - **instcombine 小块复制**（782cff382）：1/2/4/8 字节的 `memcpy` / `memmove`（内建，或按名字认的库函数调用，同 LLVM
    LibCallSimplifier）换成一次 load + store；`ptrtoint (zero)` → 0。slices 里 `swap` 走的 4 字节 memmove 调用没了：
    动态指令数 sort 128187 → 41415、slices 5811 → 3185；回归全过。
  - 向量化等后端向量支持（见 12.8.1）。下一步：12.10 指令调度；大差距：iters / slices / strs（迭代器闭包没内联）、intops。

### 12.4 目标文件与链接

- 文件格式：只能写出 ELF（`ElfWriter`）。**没有 Mach-O、COFF**（8.2 里预留了与 ELF 并列的位置）。
- 调试信息：**没有 DWARF**，不生成任何 `.debug_*` 节（`.debug_info` / `.debug_line` / `.debug_abbrev` 等），源位置（12.1）也没有传到产物里。
- 链接器（8.3）只输出静态 `ET_EXEC`：
  - 没有 PIE（`ET_DYN` 可执行文件）、动态链接（`PT_INTERP`、`.dynamic`、PLT / GOT 的动态重定位）、共享库（`-shared` 输出与读入 `.so`）。
  - ~~没有 TLS~~：静态可执行文件的 TLS 已做（jw238-e7），见 8.3；PIE / 共享库下的 TLS 随动态链接一起做。
  - ~~链接松弛~~：RISC-V（jw238-2a）、x86-64 GOTPCRELX 与 aarch64 ADRP（jw238-e7）已做，见 8.3；`scripts/link-cmp.py` 四架构与 ld.lld 逐项相同。
  - ~~链接脚本不支持 `MEMORY`、`PHDRS`、`SIZEOF_HEADERS`~~：已做（2a；`SIZEOF_HEADERS` 与无 PHDRS 时文件头进段 e7），见 8.3。
  - 不带非分配节：`.comment`、`.debug_*` 都丢掉（与 ld.lld 比时脚本里 `/DISCARD/` 掉才逐项相同），归 DWARF 一步。

### 12.5 O0 寄存器分配

- 现状：O0 也用 regalloc2 的 Ion（`transforms/regalloc.rs` 里写死 `Algorithm::Ion`），**没有接 Fastalloc**。
- 目标：O0 按优化级别改用 Fastalloc（同 LLVM `-O0` 的 fast 寄存器分配），换取编译速度；按优化级别选择（rustc 后端取 `-Copt-level`）。
  产物与 debug 速度分开测（产物快不能牺牲在 O0 上，O0 要的是编译快）。
- **测过，暂不切（2026-12-11，jw238-73）**：Fastalloc 原先根本用不了（O0 探测程序 7 个报"搬运的源 Slot 里什么都没有"）：它按块编号倒着处理块、
  只在定义处写溢出槽，要求用到值的块编号在定义块之后，而后端布局常把循环体放在条件块前面。现在交给 regalloc2 的块按逆后序编号
  （`regalloc_prog.rs` 的 `rpo_order`），Fastalloc 下 17 个探测程序 riscv64 / aarch64 全对；Ion 也受益（-O 指令 20130 → 19900，−1.1%）。
  uno-opt 的 `riscv-regalloc` / `aarch64-regalloc` 加了 `fast` 选项。
  量出来不值得切（release uno-opt，sort O0 复制 200 份、约 3.6 万个函数，只跑寄存器分配）：墙钟 Ion 2.82–2.90 s、Fastalloc 2.94–2.97 s，
  峰值内存 3.1–3.2 G → 4.0 G；O0 产物 ops 24616 → 40031（+63%）。regalloc2 本身 Fastalloc 快约 7 倍，但溢出代码多，改 IR（建 `ld` / `sd`、
  `set_ty` 克隆类型）的开销抵掉了；寄存器分配又是逐函数串行的。所以 rustc 后端 O0 仍用 Ion。
  要让 O0 编得快，先做：寄存器分配按函数并行（`Split::run`）、改 IR 那一步减分配（溢出读写建 op 与类型克隆），之后再比 Fastalloc。

### 12.6 JIT

- 现状：没有 JIT（对应 LLVM ORC / MLIR `ExecutionEngine`、mlir-runner）。运行产物只能写 `.o` → `Linker` → 可执行文件 → qemu / 真机；
  `upstream_run.py` 把 RUN 行含 mlir-runner 的文件全部记为 skip（上游 Integration 测试都不在通过率里）。
- 设计见 8.4（`Target` / `TargetEmitter`，`Memory` 输出器）与 8.5（`mlirtarget/src/jit/`）。
- 缺：`jit/` 全部内容（8.4 的 `Target` / `TargetEmitter` / `Memory` 已完成，fac8b0687）。分阶段与代码缓存见 8.5.1–8.5.3；
  阶段 2 起与第 3 节（锁、原子、全局变量）冲突，待用户定。

### 12.7 删除 ulang

- 已完成（见 12.8）。决定与迁移方案：`.rs` 由 `exts/rustc_codegen_mliruno` 直接出 `.o`，`.mlir` / `.s` / `.o` 拆进 `uno-*` 工具，脚本同步改，然后删 `src/main/ulang.rs`。
- 前置：8.4 的 `Target` / `TargetEmitter`。

### 12.8 Target / TargetEmitter 与删 ulang 的分工（2026-12-09，jw238-f3 统筹）

遇到问题写进本节留档，并通知 jw238-f3；不问用户。

| 项 | 负责 | 状态 |
|---|---|---|
| 8.4 核心：`TargetEmitter` / `OsFile` / `Memory`、`Target` / `Module` / `ElfObject` / `AsmText`、`Linker` 实现 `Target`、`Exec::execute_ordered` | jw238-74 | 完成 fac8b0687（uno-ld 已顺手换成 `Linker` + `OsFile`） |
| `uno-ld`（链接，自 ulang 移植） | jw238-2a | 第一版 5a68d867a（.o / .a、`-T`、`-l` / `-L`、`-e`、`-o`、`-m`；架构取 `-m` 或第一个 .o）；输出暂用 `Linker::link` + `Cursor`，待核心换成 `Target` + `OsFile` |
| `uno-opt` / `uno-mc` 经 `Target` 出 `.o` / `.s`；ulang 的选指令参数（`-march` / `-mabi` / `-mconst-pool` / `-mfpr-spill` 等）变成 pass 选项 | jw238-be | pass 选项完成（9efb72471：convert-llvm-to-riscv / convert-arith-to-riscv / riscv-regalloc 加 `march=<isa>`，定 XLEN 与浮点，abi 缺省按 F/D；`-mconst-pool` / `-mfpr-spill` 原是 riscv-regalloc 选项）；完成：uno-opt `--target=<三元组> -march= -mabi=`（RISC-V 只注册 `-march` 的扩展、e_flags 按 `-mabi`），管线跑完 `-c` 经 `ElfObject`、`-S` 经 `AsmText` 写出（顶层 module 先拆平）；uno-mc 加 `-filetype=obj`（整段汇编读成 IR 经 `ElfObject`）、`-target-abi`；两者共用 `src/main/machine.rs`（三元组 / 扩展 / ElfWriter / 读汇编，自 ulang 移出）。scripts/riscv32/progs 的 7 个程序按 arith 路、llvm 路、rm_ 变体 `-c` / `-S` 共 28 例与 ulang 逐字节相同，uno-mc `.s→.o` 3 例相同。命令行见 uno-opt 文件头注释 |
| `exts/rustc_codegen_mliruno` 自己跑流水线、经 `ElfObject` + `OsFile` 出 `.o`；`run-riscv.sh` / `run-aarch64.sh` 改用它 | jw238-f2（改派） | 完成：流水线进后端 3576d503a，换成 `ElfObject` + `OsFile` 83baddaa9；run-riscv.sh / run-aarch64.sh 各 10/10，不用 ulang |
| JIT 阶段 0–1（8.5.1）与宿主集成（8.5.3，含 12.12 Apple arm64 约定）；mlir-runner 对应工具与 runtime 函数 | jw238-2a | 阶段 0 第一步 4dc69cb19：`JitEngine`（`jit/jit_engine.rs`，`add(&dyn Target)` 写进 `Memory` → `add_elf` → `CodeCache::install_module`）、`jit/elf_module.rs`（.o 拆代码块 / 数据块 / .eh_frame，局部符号按模块改名）；本机 aarch64 真执行。下一步 uno-runner：等 be 的 `src/main/machine.rs` 提交后复用；宿主 dlsym 要 libc + unsafe，届时先在这里记。（2a 注：f3 的会话已不在，进展只记在这里） |
| JIT 代码缓存（8.5.2：分配、回收、失效） | jw238-74 | 完成 a535f4bb2（阶段 1；接口已与 2a 对过） |
| JIT 阶段 2 分层（8.5.1） | jw238-74 | 代码缓存与 Fastalloc 之后；动手前第 3 节冲突须有结论 |
| JIT 阶段 3 | — | 不排：只在有动态语言前端时做，用户定 |
| 12.3 中端优化：SROA → instcombine → GVN → 循环 → 向量化，接进 -O1 / -O2 | jw238-85 | SROA 完成 33c14c028（parity 175/178 不变，rustc 后端 riscv64 指令数 −14%；b4 接进后端、be 接进 uno-opt）；下一步 instcombine；be 的 uno-opt 出 .o 到了先插队删 ulang |
| 12.1 op 源位置：解析时记位置、`PassError` 指向 op 带位置、uno-opt `-verify-diagnostics` | jw238-be | 主体完成（757c0454b、28bfcbce7；做法与代价见 12.1）；余下：`Bufferizer` 的错误带 op、其余 pass 逐个补 op |
| 12.2 上游 fixture 通过率：按卡住文件数补 pass / op，每批重跑 upstream_run.py 更新 12.2 | jw238-b4 | 进行中：基线 152 → 153（91936a391，buffer-deallocation-simplification + BufferOrigin）；先做 12.9 回归基线 |
| 12.4 目标文件与链接：链接松弛、`MEMORY` / `PHDRS` → TLS → PIE / 动态链接 / 共享库 → DWARF → Mach-O / COFF | jw238-2a | 进行中（核心到了先换 uno-ld 输出，JIT 与本项穿插） |
| 12.5 O0 接 Fastalloc | jw238-74 | 代码缓存之后；regalloc.rs / aarch64_regalloc.rs 等 2a 提交后再动 |
| 12.9 测试与回归 | jw238-b4 | 立即：先排一轮全量回归，之后每批合入跑 |
| 12.10 指令调度 | jw238-85 | 中端优化之后 |
| 12.11 x86 选指令与寄存器分配 | jw238-be | 12.1、12.13 之后 |
| 12.12 Apple arm64 调用约定 | jw238-2a | 随 JIT 阶段 0 |
| 12.13 verify | jw238-be | 12.1 之后（与诊断、`-verify-diagnostics` 同一块） |
| 12.14 `.ll` / EmitC / SPIR-V 输出（8.4 的 `Target`） | jw238-b4 | 12.2 的间隙做；先 `.ll` |
| 12.15 llvm-mc 覆盖率刷新（aarch64 / riscv） | jw238-74 | 最后 |
| `scripts/riscv32/parity.py` / `run.sh` 改用 uno-opt + uno-ld，对拍数字不退；最后删 `ulang.rs` 与 `Cargo.toml` 的 `[[bin]]` | jw238-85 | 完成（本提交）：parity.py / run.sh 经 uno-opt `-p`（llvm 方言 sroa → mem2reg → instcombine → cse → 选指令 → 寄存器分配；源有 `llvm.func` 的 run.sh 也走这条）+ uno-ld；parity ilp32d O2 / O0、ilp32f、ilp32 各 175/178，programs-a / -d 全过；run.sh 三种 ABI 各 28/28、布局与 ld.lld 一致；`ulang.rs` 与 `[[bin]] ulang` 已删（f84446dad，b4 复核通过）；lds_ 布局开松弛与 `--no-relax` 各比一次（eb702419e） |

#### 12.8.1 重新分派（2026-12-11，统筹为会话"mliruno 当前状态"[1985db]）

上表的负责人（be、b4、2a、74、85、f3）的会话都已不在。12-11 在 HEAD 1e25bbdbf 上重跑了一轮回归，全部不退：cargo test（mlirformat 1278+5、mlirpass 460、mlirtarget 41、moremath 27）、
run-riscv.sh / run-aarch64.sh 各 10/10、parity 四种配置各 175/178、riscv32 run.sh 三种 ABI 各 28/28、link-check 18/18、fixture 155 / 660。
未完成的条目与新发现的问题按下表交给现有会话；做事不停，遇到问题找统筹会话（SendMessage 给"mliruno 当前状态"），统筹答不了的再由统筹问用户。完成一项就更新对应小节与本表。

| 项 | 负责 | 顺序 / 说明 |
|---|---|---|
| **bug**：O0 寄存器分配报 `regalloc2：Branch(Inst(..))`（riscv-regalloc 与 aarch64-regalloc 同时出现，12.16 的 loops 探测程序 O0） | jw238-73 | 完成（13a624981）：不是关键边。后端以通用格式写 `llvm.switch`，读入时分组是"每类一组"，与 op 宏的分组不同，`update` 拒绝，mem2reg 给 switch 补实参静默失败；现在通用格式读入后经 `restate` 整理分组（`SsaCfg::regroup`）。loops O0 riscv64 结果正确、aarch64 编过 |
| 12.16 rustc 后端缺口（intrinsic、rust-call、`[x; N]`、Subslice、原子、i128 溢出乘法）；探测程序固化进 `exts/rustc_codegen_mliruno/tests/` | jw238-73 | 完成（0be119d8a 等，见 12.16）：探测程序 riscv64 / aarch64 各 34/34 |
| 12.5 O0 接 Fastalloc：`fast` 选项已有（ec1380618），剩按优化级别选（rustc 后端取 `-Copt-level`、uno-opt 管线）与量编译速度 | jw238-73 | 量完（4f2201887，见 12.5）：Fastalloc 修好但不比 Ion 快、O0 产物 +63%，暂不切；先做寄存器分配按函数并行 |
| 12.12 Apple arm64 调用约定 | jw238-73 | 完成（见 12.12）：`LlvmToAarch64::darwin()`，本机 JIT 端到端测试 `tests/jit_darwin_abi.rs` |
| 12.11 x86 选指令与寄存器分配 | jw238-73 | **完成**（0bbb274fb，x86 探测 34/34） |
| 12.3 中端：GVN → 循环（rotate / unroll / indvars）→ 向量化（循环 / SLP）；指令数对比 LLVM -O（12.16 的 loops 现为 1.8 倍） | jw238-42 | GVN 完成 c38242a80；inline 接 llvm 681104587（指令数 −17%）；instcombine 补规则；循环完全展开 90d6c5499；尾递归消除、rotate 2419a1459；LICM 6e1b72c12；indvars；上游 sroa；下一步向量化 |
| 后端向量支持：aarch64 NEON / x86 SSE2 指令选择认 `vector<…>`、regalloc2 加 128 位向量寄存器类（12.3 向量化的前提；riscv 基准 rv64gc 无 V，LLVM 也不向量化） | **待协调** | 2026-12-12 42 报：中端向量化暂停，等后端向量支持；顺序等用户定，42 先做 indvars |
| 12.10 指令调度 | jw238-42 | 12.3 之后 |
| ~~12.1 余下：`Bufferizer` 的错误带 op、其余 pass 逐个补 op~~ | jw238-1f | 已完成（2026-12-11） |
| 12.13 verify（op 校验器，`*-invalid.mlir`） | jw238-1f | 12.1 之后 |
| 12.2 fixture 通过率（按卡住文件数补 pass / op；unotest 同步补用例） | jw238-1f | 12.13 之后，接 b4 |
| ~~编译告警：mlirformat llvm intrinsic op 结构体非驼峰（24 个，`masked_gather` 等）、mlirpass `vector_to_llvm.rs` `CreateMask` 未读字段~~ | jw238-1f | 已完成（2026-12-11）：改名 `MaskedGatherOp`、`VectorReduceFAddOp`、`VScaleOp` 等 |
| 12.4 链接：x86 GOTPCRELX / aarch64 ADRP 松弛、`SIZEOF_HEADERS` → TLS → PIE / 动态链接 / 共享库 → DWARF → Mach-O / COFF | jw238-e7 | 接 2a；第一步（松弛、`SIZEOF_HEADERS`、文件头进段、逐项对齐 lld）完成；TLS（静态）完成，见 8.3；下一步按统筹插入的 GPU 方言，之后 PIE / 动态链接 |
| 12.6 JIT：uno-runner（mlir-runner 对应工具与 runtime 函数）、阶段 0–1 收尾；阶段 2 动手前第 3 节冲突要先问统筹（统筹问用户） | jw238-e7 | 与 12.4 穿插 |
| 12.14 `.ll` → EmitC → SPIR-V 输出 | jw238-e7 | 12.4 TLS 之后 |
| 12.15 llvm-mc 覆盖率刷新 | jw238-e7 | 最后 |
| unotest 兼容点（12-11 [7a9845] 调查，unotest b7c9e2b：mlir23 2341/6059、mlir22 86/2082、test/pass 160/551）：uno-opt 认 `--mlir-print-debuginfo`、`--mlir-use-nameloc-as-prefix`；convert-vector-to-llvm 认 enable-arm-sve / enable-x86 / vector-contract-lowering / vector-transpose-lowering；canonicalize 认 cse-between-iterations。**已完成**：cse-between-iterations、llvmintr（ae9ad98c0）；debuginfo / nameloc（510967942）；ensure-debug-info-scope-on-llvm-func + 位置别名（2a4bc1733，add-debuginfo-func-scope 10/10）。**待用户定（倾向不做）**：enable-arm-sve 20 例——CHECK 全是上游只为降到 llvm 而设的 `arm_sve.intr.*` 包装 op，与 arm 方言"*.intr.* 不迁、目标即方言"的设计冲突（e7 已报用户，定之前不动 arm 方言）。enable-x86 1 例同属此类（上游把 x86 IR op 改写成 `llvm.call_intrinsic "llvm.x86.*"`，而 mliruno 的 x86.amx.* 本身就是机器指令 op，等于新开 x86→llvm 回头路），同样待用户定 | jw238-1f | 12.13 之后、12.2 之前（快） |
| 12.2 核心方言缺的 pass（挡 663 个 unotest 用例）：~~fold-memref-alias-ops 110~~（e7 完成 8789a05fc）、~~math-expand-ops 64~~（73 完成 b8f5f98e7：mlir23 全过，mlir22 剩 4 个是 22 版行为不同；全量 3015）、~~convert-complex-to-standard 49~~（73 完成 dbf8dbd50：mlir23 全过，mlir22 剩 3 个是 22 版 mul 不用 fma；全量 3066）、~~linalg-fold-unit-extent-dims 44~~（73 完成 8e6a4d6e8 + 708966d74：46/46；附带 passes/reify.rs 结果形状推导与 resolve dim 规则，供 resolve-shaped-type-result-dims 复用；全量 3153）、~~remove-dead-values 37~~（1f 完成 3b653899c：34/36，余 2 例要 spirv 方言；memref.alloca_scope 登记为 region 分支）、~~promote-buffers-to-stack 30~~（1f 完成 19037a055：30/30）、~~resolve-shaped-type-result-dims 23~~（1f 完成 5a66f2fed：31/31）、~~scf-for-loop-canonicalization 22~~（1f 完成 9294bdc37：22/22；mlir23 全量 3306/5402，无退步）、~~affine-simplify-with-bounds 13、convert-math-to-funcs 12~~（1f 完成 33ceddeb6：13/13、12/12；附带 affine.delinearize_index 折叠）、~~scf-parallel-loop-tiling 8~~（1f 完成 fffcc5046）、~~convert-elementwise-to-linalg 6~~（1f 完成 bf6b77d6e）、~~trivial-dce 选项 recursive/remove-blocks 3~~（1f 完成 0681f6a43；mlir23 全量 3729/5402，无退步）、~~emitc 一族（e7 转派）~~（1f 完成：emitc 方言 99d2d2e5e（上游 roundtrip 48/61，余 if/for/do/switch 只读通用形式、字符串 `\"` 未规整成 `\22`）；convert-arith-to-emitc 42/42（440bc0824）；convert-func-to-emitc 12/12、convert-memref-to-emitc 15/15、convert-to-emitc 61/61、wrap-emitc-func-in-class 14/14（4813af528）；`Lowering::target` 可换目标方言；mlir23 全量 3936/5402，无退步；余 math-to-emitc、form-expressions 等 6 例不在此列）、~~verify-roundtrip~~（1f d00ace756：两次打印同选项，16/21，余 4 例缺 smt 方言、LLVMIR/roundtrip 1 例 noalias.scope.decl 去前缀打印不走别名）、~~lower-quant-ops 19~~（1f aef92cde0：新增 quant、shape 方言；Dialect/Quant 28/28；全量 3977）、~~lower-vector-to-from-elements-to-shuffle-tree 14~~（1f afb3d3c60）、~~lower-vector-multi-reduction 9~~（1f 3eef14245）、~~lift-cf-to-scf 7~~（1f 2adfd190d；上游 22 例中可表达的 18 例与 mlir-opt 逐字节一致）、~~arith-expand 7~~（1f a30b12835：7/7；上游 expand-ops 47 段 45 段与 mlir-opt 逐字节一致，余 2 段同样报非法 op、报错格式不同；全量 4520/7651，无退步）；verify-roundtrip 的 noalias.scope.decl 别名（1f 034c2089b，17/21，余 4 例缺 smt）；全量 4027…；之后 498 个"有 pass 输出不同"。计数改以 `~/unotest/run.py` 为准 | jw238-1f | 并入 12.2 |
| 已有 pass 与上游不一致：mliruno `dce` 删掉、改为 trivial-dce 并补删不可达块；mem2reg 未初始化读给 undef（同上游，现为 poison）；convert-func-to-llvm 留下无用 unrealized_conversion_cast；顶层 `-p 'func.func(..)'` 要同上游报错；sroa 输出与上游不同（对齐上游或改名为专有 pass，42 定） | jw238-42 | **已完成**（2026-12-11）：`dce` → `trivial-dce`（删块）、undef、清死 cast、顶层锚点报错、sroa 改名 `llvm-sroa`（见 12.3）；unotest test/pass 166 → 169 |
| 厂商 GPU 兼容（用户 12-11 定要兼容：amdgpu、rocdl、nvvm、nvgpu、xegpu、xevm）：22 个 pass（挡约 640 用例）与缺的 op（另有 spirv、quant、ml_program 等 274 个用例缺 op） | jw238-e7 | 12.4 TLS 之后、12.14 之前。六个方言已进 mlirformat（7bcaee932、b9804a614；`scripts/port/td_dialect.py` 按上游 td 的 JSON 生成），上游 roundtrip 对拍 amdgpu 108/108、rocdl 82/82、nvgpu 8/8、nvvm 53/60、xegpu 79/85、xevm 8/14（余下为方言属性 / 类型体的规范化、nvvm 另 3 个 mma 与 xevm truncf/extf 的手写格式）；unotest 2581 → 2596。pass 已完成：amdgpu-emulate-atomics（00deda403，18/18）、convert-arith-to-amdgpu（74e39a991，53/53）、amdgpu-maskedload-to-load（349c0bb00，9/9），unotest → 2697。convert-amdgpu-to-rocdl 已完成：跨 lane（144fd6f2e）、fp8 打包转换、访存（transpose_load / gather_to_lds，4d750aaea）、buffer 与同步（207e08cc1）；AMDGPUToROCDL 的 amdgpu-to-rocdl 七个 RUN、load_lds、memory_counter_wait 全过；`LlvmTypes::rocdl_spaces` 按 ROCDL 编号转 gpu / amdgpu 地址空间；unotest → 2741；矩阵乘与点积（mfma、scaled / sparse mfma、dot、RDNA3/4 wmma，88dde5de7）后 AMDGPUToROCDL 的 mlir23 用例全过（mlir22 剩 11 例是 22 版旧格式，不做），unotest → 2749；通用 `fold-memref-alias-ops`（4c6189e49、8789a05fc：读写 / vector 传输 / 拷贝类 op 折过 subview、expand_shape、collapse_shape，合并嵌套 subview，下标折叠器移到 `memref_view::AliasFolder` 与 affine 版共用）上游 mlir23 用例全过，unotest → 2941。余下（无用例）：gfx1250 wmma、sparse / scaled wmma、DMA 描述符、ds_barrier。之后 fold-memref-alias-ops（通用 pass，memref / vector / gpu / nvgpu / amdgpu 共 120 例）→ gpu-to-rocdl → xevm / xegpu 一组 → nvvm；convert-gpu-to-rocdl 89/113 暂停（e6c0da143 起：索引类 op、lane_id、math → ocml、gpu.func 与附属内存、barrier、subgroup 类、global_id、dynamic_shared_memory、bare-ptr、printf（HIP / OpenCL）；uno-opt `--mlir-print-local-scope`），剩 all_reduce、gfx12 具名屏障、宽向量 broadcast、spirv.func（spirv 未迁移）。convert-gpu-to-nvvm 与之共用 `conversions/gpu_lower`（按 `Vendor` 分；b5f4c0333、9b41ff21d）：索引类、lane_id、barrier、shuffle、ballot、wmma（`!gpu.mma_matrix` 类型转换）、libdevice `__nv_*`、vprintf、转换前贪心改写，42/44（6176692b3）；剩 all_reduce、调试位置（`loc(fused<..>)` 取文件行列）。convert-math-to-xevm 64/64（2646c80bf，`__spirv_ocl_native_*` + ocl 库函数；顺带 fastmath 标志按 llvm 位序规整）。convert-xevm-to-llvm 54/55（a7e0a9ba0、06c7d71bf、77da3a6af：启动配置、二维 / 一维块读写与预取、mma / mma_mx、memfence、缓存控制注解、共享内存 alloca 转全局、truncf / extf），剩 legalize_large_vector（HandleVectorExtract）。xegpu 方言 pass（peephole、blocking、linearize、wg-to-sg、propagate-layout）转派 73。convert-xegpu-to-xevm 33/33（3c2b90ed4、c8dd0429c、1cdc48b88：nd 块读写、gather/scatter、mem_desc 矩阵、dpas / dpas_mx、fence、微缩放 extf/truncf，按上游类型转换在定义处物化）。emitc 一族（convert-to-emitc 等 5 个 pass）转派 1f。convert-nvvm-to-llvm 48/48（75c94151d，PTX 内联汇编生成，接入 convert-to-llvm）；gpu-to-llvm 14/17（147f887dc，缺 sparse 运行时调用与 async.execute）。convert-nvgpu-to-nvvm 的 truncf / extf 6/6（fe929a28a；mlir23 只有这 6 例用这个 pass）。厂商 GPU 一组到此告一段落，下一步回到 12.4 PIE / 动态链接 |
| 后端向量（用户 12-12 派：128 位寄存器类，x86 SSE2、aarch64 NEON；与 12.4 穿插） | jw238-e7 | x86 已完成 c51ce5778（llvm→x86 向量选指令 + 溢出槽按类定大小；clang 向量 C 端到端 36/36）。不做：i8 乘与移位、i64 算术右移与大小比较、变量移位量、动态下标、归约 intrinsic、宽于 128 位。aarch64 NEON 已完成 b0380c356（40 个 NEON op、llvm→aarch64 向量选指令、q 溢出槽；有向量的函数不用 v8–v15；端到端 36/36）。不做：动态下标、归约 intrinsic、宽于 128 位。现转修全量失败（Vector / LLVMIR / *ToLLVM / ArmSME·ArmSVE 并入 arm） |
| tosa 一族 pass：Dialect/Tosa 307 例（~~canonicalize 190~~（73 完成 fa007f759：190/190；Dialect/Tosa 255/307；全量 3522）、~~layerwise-constant-fold 60~~（73 完成 4216768c0：59/60（1f 修好 properties 打印后），剩 1 个 dense_resource；全量 3362）、~~decompose-depthwise 6 / decompose-transpose-conv 9~~（73 完成 0113c2779：15/15；全量 3676）、~~arith-const-to-tosa-const 10~~（73 完成 ca125deb3：8/10，余 dense_resource 引号、quant.uniform 规整打印）、~~convert-integer-type-to-signless 10~~（ca125deb3：10/10；全量 3699）、~~downgrade-1-1-to-1-0 14~~（149158465：14/14）、~~transpose-fold 4 / controlflow 2~~（规范化规则已覆盖，6/6）；Dialect/Tosa 现 301/307，余 dense_resource 转置、reciprocal 大常量阈值、inlining、quant scale 打印 3 例（1f 在改）；全量 3800）、~~TosaToTensor 43~~（73 完成 ca8a66a0e：43/43；全量 3291）、TosaToLinalg 19（73：resize 18/19，余 tosa-to-linalg-pipeline 需逐元素降级；全量 3827）、~~TosaToMLProgram 2~~（73：新增 ml_program 方言 11 op + tosa-to-mlprogram + ml_program 缓冲化与内联，连带 Dialect/MLProgram 4 例；6/6；全量 3885）；~~convert-vector-to-xegpu 122 + xevm/nvvm/rocdl-attach-target~~（73，e7 转派：122/122，Dialect/LLVMIR/attach-targets 2/2；全量 4059）；~~xegpu-optimize-peephole 12~~（73：12/12；全量 4092），~~xegpu-vector-linearize 10~~（73：10/10；全量 4207），~~xegpu-blocking 32~~（73：32/32；全量 4505）/ ~~wg-to-sg 4~~（73：4/4；全量 4561/7651）/ propagate-layout 待做（可达仅 3 例：mlir22 的 41 例几乎全是 22 版旧格式）；~~convert-vector-to-gpu 47~~（73：wmma + nvgpu mma.sync，可达 47/47；全量 4716/7651）；~~AMDGPU 方言 22~~（73：规范化规则 behaviors/rewrite/amdgpu.rs、amdgpu-resolve-strided-metadata、amdgpu 可内联；可达全过；全量 4826/7651） | jw238-73 | 12-11 由 e7 派；先 tosa-to-tensor 与 layerwise-constant-fold；TosaToSPIRVTosa 不做（spirv 未迁移） |
| affine-super-vectorize（mlir23 71 例；上游 SuperVectorize.cpp 整套移植，约 2000 行） | **待认领** | 42 暂不接（与 LLVM 层向量化共用不多，会拖 12.3 / 12.10）；42 做完 LLVM 向量化若仍无人接再回来做 |
| transform-interpreter / transform 方言（挡 643 个用例） | — | 不兼容（用户 12-11 定：同 PDL，是内嵌 DSL，没用）；底层变换（linalg 切块 / 融合 / 向量化、vector lowering 规则组）需要时做成普通 pass + 选项 |
| 不兼容（用户 12-11 定）：PDL、OpenACC、OpenMP；Wasm、Shard/MPI 待定 | — | 不做 |
| 回归：每批合入跑 `~/unotest/run.py` + 本节列的脚本；退了通知作者 | 1985db（统筹） | 持续 |


### 12.9 测试与回归

- 现状：由 jw238-b4（f2）负责。2026-12-09 首轮基线（HEAD 约 b83e53709，含同事未提交的工作区）：
  - `cargo test --release` 逐个 crate：moremath 6、mlirformat 1283、mlirpass 460、mlirtarget 40，全过；mlirformat 的测试构建峰值约 32G（与别的构建并发时到过 48G）。
  - `run-riscv.sh` / `run-aarch64.sh` 各 10/10（sroa + instcombine 接入后）；`link-check.sh` 18/18；`upstream_run.py` 153 / 660。
  - riscvc 对拍（删 ulang 前的 parity.py，经 ulang）：ilp32d O0 / O2 各 175/178。
  - 看门狗：`guard.py <上限GB> <时限秒> -- 命令`，按 top 的 MEM（含压缩内存）累计进程组，超限整组杀掉。
- 目标：一个会话专门负责：`cargo test --release`（一次一个目标、后台、自己的 `CARGO_TARGET_DIR`、看门狗防内存失控）、
  riscvc 对拍（`scripts/riscv32/parity.py`）、`run-riscv.sh` / `run-aarch64.sh`、`scripts/link-check.sh`、`upstream_run.py`、bench。
  每批合入后跑；退了就定位到提交，通知作者并写进 12.8。

### 12.10 指令调度

- 目标：寄存器分配前后的调度（按各目标的延迟 / 发射模型），先 riscv / aarch64。
- 寄存器分配前调度完成（jw238-42，2026-12-12）：`riscv-sched` / `aarch64-sched`（`passes/transforms/{sched,riscv_sched,aarch64_sched}.rs`），
  已接进 rustc 后端（`target.rs`）与 `scripts/riscv32/{parity.py,run.sh}`。
  - 调度表：按 op 名登记类别（纯运算 / 读 / 写 / 屏障）与延迟；**没登记的 op 报错**（调用、跳转、原子、fence、csr 也显式登记为屏障）。
    延迟照 LLVM 里 rustc 缺省 CPU 的模型：riscv64 `generic-rv64` = SpacemitX60（双发射），aarch64 `generic` = Cortex-A510 + 读内存固定 4 拍（三发射）；
    看字段的（aarch64 移位量、32/64 位乘除）由 op 实现 `SchedOp`。
  - 算法：块内自顶向下表调度，按关键路径高度优先；依赖 = 数据（按延迟）+ 内存次序 + 屏障 + 唯一资源（物理寄存器、nzcv）+ 终结符最后。
    寄存器压力：块级 SSA 活跃分析算穿过块的值作底数，到阈值（riscv 整数 16 / 浮点 26，aarch64 22 / 26）时优先不加压的，必要时空等或按原次序发。
  - 效果（llvm-mca 按块单次估拍，调度前 → 后）：riscv（spacemit-x60）floats 310→213、intops 526→492、sort 16492→16542、strs 3938→3917、fmt 1555→1530；
    aarch64（cortex-a510）floats 322→231、strs 5778→5511、intops 684→657、sort 16391→16155、fmt 1898→1870。
    qemu 动态指令数 fmt −1.8%、intops −0.3%，sort +3.1%（quicksort 600 条的大块多了溢出），其余持平。回归全过（probe、run、parity、rv32、unotest）。
- 待做：aarch64 寄存器分配后调度（LLVM generic 开了 PostRA）；sort 大块的溢出；NEON 向量 op 登记（e7 提交后）。

### 12.11 x86 选指令与寄存器分配

- 现状：x86 机器指令方言 llvm-mc 对照 99.98%，但没有 llvm → x86 选指令和 x86 寄存器分配，rustc 后端与 JIT 在 x86 上都跑不了。
- 目标：`convert-llvm-to-x86` + `x86-regalloc`（照 riscv / aarch64 的做法，接 regalloc2），调用约定 SysV x86-64。
- 分步（jw238-73，2026-12-11）：
  1. 方言准备 —— 完成 b7d6e9254：cmov 补结果（生成器统一绑定约束方向）；近调用 / 返回的隐式读写（`implicit_uses` / `implicit_defs`）。
  2. `x86-regalloc`：寄存器表（SysV：调用者保存 rax rcx rdx rsi rdi r8–r11、xmm0–15；被调用者保存 rbx r12–r15，作帧指针时 rbp）；
     两地址指令按 `tied` 约束；寄存器分配框架里返回地址寄存器改成可选（x86 返回地址在栈上，进入时 `rsp ≡ 8 (mod 16)`）。
  3. `convert-llvm-to-x86`：整数、访存、控制流、调用（SysV，含栈上实参、sret 在 rdi）→ 浮点（SSE2）→ i128 / 原子 / intrinsic。
  4. rustc 后端接 `x86_64-unknown-linux-gnu`，`tests/run-x86.sh` 与探测程序（docker 镜像 mliruno-cross 里有 qemu-x86_64；musl 取自 Alpine）。
- 进展（2026-12-11）：
  - 第 2、3 步主体已提交（207e08cc1、94701967e、7b7c129c8，随 0.3.3 / 0.3.4 发布）：`x86-regalloc`（两地址指令的清单由 `two_address!` 一处生成，
    同时登记进 `Roles`；`call_r64` 的 `rsp` 操作数不占出参区；x86 跳转登记进 `BranchTable::machine`）；`convert-llvm-to-x86` 的
    `int.rs`（除法走 rax / rdx，变量移位量进 rcx）、`mem.rs`、`ctrl.rs`（SysV，变参调用 `al` = 向量寄存器个数）、`float.rs`
    （SSE2 标量，`ucomis?` 的无序：`oeq` = e 且 np、`une` = ne 或 p）、`wide.rs`（`i128`，`mul` 取高半）。
    要点：标志不进寄存器分配，读标志的 `cmov` / `setcc` / `jcc` 与产生它的比较之间只放 `mov`。
  - 第 4 步：rustc 后端接上 `Machine::X86_64`；`tests/run-x86.sh` **10 / 10**；`probe.sh x86_64`（MUSL_X64，Alpine musl-dev 解开）先是 21 / 34。
- **完成（2026-12-11，jw238-73，0bbb274fb）**：补 `intr.rs`（memcpy/memmove/memset 调 C 库；ctlz/cttz 用 `bsr`/`bsf` + `cmov`，ctpop 用 SWAR，
  bswap/bitreverse、最值、饱和加减、fabs；只用 x86-64 基线指令，不假定 lzcnt/popcnt）、`atomic.rs`（`lock cmpxchg`、`xchg`、`lock xadd`、`mfence`）、
  `u64` ⇄ 浮点（照 LLVM 的修正序列，无分支）、`i128` 的 ctlz/cttz；rustc 后端对 x86_64 补报基线特性 x87/fxsr/sse/sse2
  （目标描述里不写，缺了 core 的 SIMD 掩码函数报"需要 sse"）。**x86 探测 34 / 34**，run-x86 10 / 10；riscv / aarch64 不退。
  - 没做：`maxnum` / `minnum`（NaN 规则与 `maxsd` 不同）、`atomicrmw` 的 and/or/xor/nand/最值（要 `cmpxchg` 循环）、向量（SSE 打包运算）、
    被调方 `va_start` / `va_arg`、JIT 的 x86 宿主（8.5，现在本机是 arm64）。遇到时规则不匹配、报"没能转换"。
  - 注意：rustc 后端的 `mliruno = "=0.3.x"` 要随根包版本一起升，否则 `[patch]` 不生效、后端用的是 crates.io 上的旧版（0.3.3 时出过一次）。

### 12.12 Apple arm64 调用约定

- 现状：aarch64 选指令按 Linux AAPCS64；macOS arm64 不同（变参全上栈、x18 保留、窄整数参数由调用方扩展等）。本机原生运行与 JIT（8.5.3）都需要。
- **完成（2026-12-11，jw238-73）**：`LlvmToAarch64::darwin()`（uno-opt `convert-llvm-to-aarch64{darwin=true}`），差别都在 `llvm_to_aarch64/ctrl.rs` 的 `Conv`：
  - 栈上实参按自身大小对齐、紧挨着放（AAPCS64 每个 8 字节）；调用方按值的大小存（两种约定都这样存，AAPCS64 的被调方本来就按大小读）。
  - 变参调用（`vararg(...)`，固定参数个数取自 `var_callee_type`，`var_fixed` 与 riscv 共用、移到 `llvm_lower.rs`）的变参一律上栈，每个 8 字节、`i128` 16 字节；
    AAPCS64 下变参与固定参数放法相同，现在两种约定都接受变参调用（原来规则不匹配）。被调方的 `va_start` / `va_arg` 仍不做。
  - 带 `llvm.zeroext` 的窄整数实参（调用方）与返回值（被调方）零扩展到 32 位；`signext` 的按值的约定（符号扩展到 64 位）已满足。
    收到的实参 / 返回值仍照旧按约定扩展（不依赖对方扩展过）。
  - `x18`：寄存器分配本来就不分配。
  - 验证：`tests/jit_darwin_abi.rs`（只在 macOS arm64 编译）把 llvm 方言经 `darwin()` + 寄存器分配写成 ELF 装进 `JitEngine`，在本机与 Rust 宿主函数互调：
    12 个实参（栈上 i8 zeroext / i16 / i32 / i64）两个方向、`i8 zeroext` 返回值按 u32 读、调 libc `snprintf`（整数、`long long`、`double` 变参）。
    换成 `new()`（AAPCS64）时这个测试失败。
  - 没做：帧指针 `x29` 始终指向有效帧记录（Apple 要求，影响栈回溯不影响正确性；现在不作帧指针时 `x29` 当被调用者保存寄存器分配）；
    rustc 后端 `aarch64-apple-darwin` 目标要 Mach-O 目标文件（只有 ELF），所以后端仍只接 Linux aarch64；宿主集成（8.5.3）用 `darwin()` 由 JIT 一方接。

### 12.13 verify

- 现状：6.4 把 verify 从 mlirformat 删除，"以后放到别的 crate，归属暂不考虑"；上游 `*-invalid.mlir` 一类测试因此过不了。
- 归属与写法见 6.4（用户 2026-12-11 定，负责 jw238-1f）。
- 进度：
  - 全局 `Verifier`（支配 + 符号引用）已完成（2eaaa53ec）；uno-opt `--verify`，`--verify-diagnostics` 时也做，解析后、管线后各一次。
    上游 660 个本地能过的 fixture 里不期望报错的，`--verify` 无误报。`builtin.module` 补上 `HasOnlyGraphRegion`（同上游 `GraphRegionNoTerminator`）。
  - op 约束：`IRVerify` + 运行时 `mlirformat::{TypeConstraint, OpTypes, Constraint}` + 宏（`macros/src/op/verify.rs`）已完成；
    arith 52 个 op 的约束已写进 traits（`dialects/arith/test_verify.rs`）。uno-opt 接上逐 op 调用要等注册表那一面定下来。
  - `IRVerify::ir_verify` 与 `Constraint::check` 多一个参数 `op: OpId`（自己的 id，查父 op、终结符用）。宏新增：类型约束 `I1`、`SignlessIntegerOrIndex`；
    无参 `SingleBlock`（至多一个块、块非空，`NoTerminator` 时可空）、`NoRegionArguments`；`HasParent(OpA, OpB, ..)`（参数是 op 类型）。
  - SCF 12 个 op 的约束已写进 traits（`dialects/scf/constraints.rs`、`test_verify.rs`）：for / if / while 的 LoopLike 与 RegionBranch 各边、
    parallel / reduce / reduce.return、index_switch、execute_region、forall / in_parallel；报错同 `SCF/invalid.mlir`。
    没做：note（"region branch point" 等，`ir_verify` 只回一条报错）；`may only insert into an output block argument`（归 tensor.parallel_insert_slice，做 tensor 时补）。
  - MemRef 的约束已写进 traits（`dialects/memref/constraints.rs`、`test_verify.rs`）：load / store / atomic_rmw / generic_atomic_rmw / prefetch 下标数、
    alloc / alloca（动态大小、符号数、AutomaticAllocationScope 祖先）、realloc、reshape、view、cast 相容、global、atomic_yield、distinct_objects、
    assume_alignment、dma_wait、subview（推结果类型、降秩、越界）、reinterpret_cast、expand_shape / collapse_shape、transpose 的置换。
    多方言共用的放 `constraint/shaped.rs`：`DynamicSizes`、`IndexedAccess`、`OffsetSizeStride`（tensor 的切片 op 也用）、`SingleOffsetSizeStride`。
    `MemRefType::strides_and_offset`（mlircontext，上游 `getStridesAndOffset`，含线性 `affine_map`）顶替 mlirpass 里三份各自的实现。
    没做：transpose 结果类型与规范化布局的比较（报错要印规范化后的 affine_map）；dma_start 的操作数检查；prefetch / global 的解析期报错。
  - Tensor 的约束已写进 traits（`dialects/tensor/constraints.rs`、`test_verify.rs`，89e3983f0）：extract / insert 下标数、cast、concat、empty / splat / generate
    动态大小与 generate 体、reshape、expand_shape / collapse_shape（`verifyTensorReshapeOp`）、extract_slice / insert_slice / parallel_insert_slice
    （`OffsetSizeStride` + 推切片类型 + 越界；parallel_insert_slice 还查父 op 与"只能插入输出块参数"）、pad 与 pad 体、gather / scatter。
    切片与 reassociation 的公共检查（`rank_reduction_mask`、`in_bounds_slice`、`reassociation`）在 `constraint/shaped.rs`，memref 共用。
    没做：dim / rank / bitcast 的 ODS 类型约束报错、from_elements（解析期报错）。
  - Vector 的约束已写进 traits（`dialects/vector/constraints.rs`、`test_verify.rs`，随 7b7c129c8 提交）：broadcast、extract / insert 位置、shuffle、
    extract_strided_slice / insert_strided_slice、shape_cast、bitcast、transpose、constant_mask / create_mask、reduction / multi_reduction、outerproduct、
    load / store（含最内维单位步长、非负步长）。
    没做：contract、transfer_read / transfer_write、gather / scatter、maskedload / maskedstore、expandload / compressstore、mask、scan、step、
    deinterleave、print、from_elements / to_elements、type_cast、scalable.insert / extract。

### 12.14 `.ll` / EmitC / SPIR-V 输出

- 现状：8.4 列为 `Target`，但实际不存在：llvm 方言的 op 都没写 `asmfmt`（`.ll` 输出没有），没有 emitc 方言，spirv 方言没迁。
- 目标：依次做 `.ll`（llvm 方言 asm 形式）、EmitC、SPIR-V，各自成为 `Target`。

### 12.15 llvm-mc 覆盖率刷新

- 现状：aarch64 / riscv 的 llvm-mc 对照数字还停在 2026-12-06（11.8% / 11.5%，主要是系统寄存器 / CSR 名读不进），之后改进过但没有新数字。
- 目标：用 `scripts/mc/compare.py` 重跑，把读不进的系统寄存器 / CSR 名补上。

### 12.16 rustc 后端覆盖面

- 现状（2026-12-11）：`tests/` 的 5 个程序 riscv64 / aarch64 各 10/10，但写 16 个常见 Rust 写法的探测程序（结构体、enum / match、切片、闭包、trait 对象、迭代器、i128、浮点、
  整数位运算、排序、`core::fmt`、`str`、静态量与原子、泛型）只有 recursion（O0 / -O）、loops（-O）编得过且结果正确，其余 14 个编不过。
  探测程序已搬进 `exts/rustc_codegen_mliruno/tests/probe/`（`probe.sh riscv64|aarch64 [名字…]`；musl 缺省 `~/.cache/mliruno/musl/riscv64/usr`，可用 `MUSL_RV64` / `BACKEND` / `OUT` 指定）。
- 缺口（出现次数从多到少）：intrinsic `ptr_offset_from_unsigned`（凡 `slice.iter()` 接 fold / sum 都要）、`abort_immediate`（O0 的前置条件检查）、
  rust-call 调用约定（`FnOnce::call_once` shim，闭包当 `Fn` 传就要）、`[x; N]`、`select_unpredictable`、`integer_max/min`、`size_of_val`、`arith_offset`、
  `compare_bytes`、Subslice 投影、`typed_swap_nonoverlapping`、`is_val_statically_known`（同 rustc 约定返回 false 即可）、`ctlz/ctlz_nonzero/cttz/bswap/bitreverse`、
  `saturating_add`、`fabs`、`maximum/minimum_number_nsz`、`atomic_load/xadd/cxchg`、`&[MaybeUninit<usize>]` 的值表示、128 位带溢出乘法。
- 产物：loops 指令数 riscv64 182 vs LLVM 99、aarch64 180 vs 86；recursion riscv64 -O 179 / O0 226 vs 127（归 12.3）。
- 目标：16 个探测程序 O0 / -O 在 riscv64、aarch64 上都编过且与普通 rustc 结果一致，固化为 tests/ 的用例。
- **完成（2026-12-11，jw238-73；c0f52ee0a、c8488d01a、e1007275f、c8d3f8410、5e2cb7200、0be119d8a）**：探测程序 17 个（另加 panics：下标越界
  须走 panic）在 riscv64、aarch64 上 O0 / -O 共 68 项全部与普通 rustc 同级别编出来的结果一致；`tests/run-riscv.sh` / `run-aarch64.sh` 10/10。
  `probe.sh` 按同一优化级别编参考（O0 开溢出检查），aarch64 也链接并在 qemu 里跑。做了的：
  - 后端：上面列的 intrinsic 全部；rust-call（调用方拆元组、`spread_arg` 拼回）；`[x; N]`；Subslice / from_end；不定长尾字段带长度；
    Assert 失败同 cg_ssa 调 panic 语言项、`#[track_caller]` 隐式位置形参与 `caller_location`；浮点转整数饱和；不需要析构的不调析构；
    SIMD 内建函数（逐元素展开，aarch64 的 `str::contains` 走 core_simd）；间接返回标 `llvm.sret`
  - aarch64 选指令：内建函数（memcpy 等调 C 库、ctlz / cttz / ctpop / bswap / bitreverse / 最值 / 饱和加减 / fabs / maxnum）；原子（取数存数加
    `dmb ish`，cmpxchg / atomicrmw 调 outline atomics）；i128（寄存器对，`wide.rs`）；sret 地址在 x8；十六进制浮点常量
  - riscv 选指令：`Emit::get` 看穿到零寄存器的转换（int128 -O）；`cmpxchg` 结果类型推断
  - 寄存器分配：分配前删掉不可达块
  - 测试库（basic / globals / arith）补 panic handler：O0 的检查失败现在同 rustc 调 core 的 panic
- 遗留：Rust ABI 里 ≤16 字节的聚合实参后端仍按指针传（rustc 按整数放寄存器），与 LLVM 编的非泛型 core 函数互调时会错位，
  探测程序没碰到；aarch64 的 `nand` / 最值 / 浮点 `atomicrmw` 未做；SIMD 只做整数元素。

### 12.17 访存事实与别名层、verify 补齐、冗余压缩（用户 2026-12-13 定；统筹：会话 011c98"mliruno 冗余实现与 alias/verify 覆盖情况"）

用户的要求原话归纳：
1. 访存信息只留一套：op 定义里声明的访存事实（`traits(Reads(..), Writes(..), ..)`，`mlirformat::MemAccess`）**顶替** `mlirpass/src/behaviors/effects/` 的手写副作用；
2. 自己判断访存的 pass 一律改问别名层；重复的地址 / 常量 / 布局计算**用"trait + 实现 + 操作 trait"抽离**，目标是**减少代码行数、消除各份实现之间不一致的行为（UB）**；
3. 上游 MLIR 有 verify（hasVerifier / 类型约束 / 检查型 trait）的 op，mliruno 要**全部**补上；
4. 第三节列出的冗余全部压缩（选指令公共层、小工具函数、地址追溯）。

总原则（四项都适用）：
- **顶替，不新增**（"Replace, don't add"）：新机制落地的同一提交里删掉旧实现；不留"新旧两条路都能走"。每个提交说明里写 `wc -l` 前后的行数，**行数必须下降**（verify 补齐除外）。
- **trait + 实现 + 操作 trait**：
  - "实现"——事实挂在**数据所在的那层**：op 的事实（访存、是否常量、地址派生）由 op 结构体实现 trait（多数由 `#[mlir::op]` 按 `traits(..)` 生成，手写读写的 op 手写 `impl`）；
  - "操作 trait"——pass 用的查询挂在 `SsaCfg` / `Rewriter` / `Type` 上（扩展 trait，`impl ... for SsaCfg<'_>`），pass 里只调方法，不写自由函数（同"No free functions"）；
  - 不开视图口子（同 6.4"不开视图"）、不用函数指针表做 pass 层派发、op 集合静态列出。
- **消除不一致**：同一个问题只有一个答案。下面 12.17.2 列了已查到的不一致，合并时以"保守且正确"的一份为准，其余调用方的行为随之改变的要在提交里写明并跑回归。
- 回归：`~/unotest/run.py`（全量，报 x/7651 不得下降）+ 改到的 crate 的 `cargo test --release`（用自己的 `CARGO_TARGET_DIR`）+ 碰到后端的跑 `exts/rustc_codegen_mliruno/tests/run-*.sh` 三个架构；只 add 自己的 hunk、不 push、不 `cargo fmt`。
- 完成一项：在本节表里划掉、写提交号，并 SendMessage 告诉统筹 011c98。

#### 12.17.1 访存事实顶替 `behaviors/effects`（A）

现状（HEAD 81f0e8ba8 + 工作区未提交的别名层）：
- 新机制：`mlirformat/src/mem_access.rs`（`MemAccess` / `Access` / `AccessKind{Read,Write}` / `AccessSize{Type,Bytes,Fixed}` / `ordered` / 别名域），
  宏 `macros/src/op/mem_access.rs` 认 `Reads(地址, 值)` / `Writes` / `ReadsBytes(地址, 长度)` / `WritesBytes` / `Ordered(字段..)` / `AliasScopes(域, 不重叠域)`。
  只有 7 个 llvm op 声明了（load、store、memcpy、memcpy.inline、memmove、memset、memset.inline）。
- 旧机制：`behaviors/effects/` 1543 行，`EffectsTable::upstream()` 手工登记 139 个 op：linalg 98（全是"memref 操作数读写 + RECURSIVE"一个模式）、memref 11、vector 11、affine 6、
  gpu 4、bufferization 3、llvm 3（alloca、inline_asm、noalias.scope.decl）、riscv 2（csrrs）、cf 1（assert）。`EffectsTable` 还有 7 个使用处（cse、canonicalize、trivial_dce、
  通用 licm、remove_dead_values、ownership_dealloc 等），`alias::AccessTable` 又是一张按 op 名登记的表——两张表、两套来源。
- `MemAccess` 现在表达不了旧机制里的：分配 / 释放（`Alloc` / `Free`，含 `AutomaticAllocationScope` 资源）、"整个对象"（memref 操作数，没有字节大小）、可变个数操作数
  （linalg 的 ins/outs）、只在操作数是缓冲区类型时才算（vector.transfer_* 作用在张量上没有副作用）、不特定位置的读写（cf.assert、vector.print、inline_asm 带 side effects）、
  易变资源（riscv csrrs 读计数器）、递归副作用（linalg 体）。

做法：
1. 扩 `mlirformat::Access`：`kind` 加 `Alloc` / `Free`；`addr: Option<ValueId>`（`None` = 不特定位置）；`resource: Resource{Memory, Volatile, AutomaticAllocationScope}`
   （`Resource` 从 mlirpass 挪到 mlirformat，mlirpass 的 `Effect` / `EffectKind` / `Resource` 删除，pass 直接用 `Access`）；`AccessSize` 加 `Whole`（整个对象，memref）。
2. 扩 traits 词汇（宏 `mem_access.rs`，`NAMES` 同步，verify 不当约束）：
   - `Reads(x)` / `Writes(x)` 单参数：读写 `x` 指向的整个对象；`x` 可以是可变个数 / 可选字段；**只在值的类型是缓冲区（memref / unranked memref / `!llvm.ptr`）时生效**，
     张量自动跳过（统一了 vector.transfer_*、bufferization.materialize_in_destination、linalg 的"只算 memref 操作数"）；
   - `Allocates(结果)` / `AllocatesScoped(结果)`（栈上，`AutomaticAllocationScope`）/ `Frees(操作数)`；
   - `ReadsAny` / `WritesAny`（无参：不特定位置；带一个字段参数：字段成立时才有，同 `Ordered` 的"成立"）——cf.assert、vector.print、`llvm.inline_asm`（`WritesAny(has_side_effects)`）；
   - `VolatileRead` / `VolatileWrite`（同上，可带条件字段）；riscv csrrs 的"rs1 不是 zero 才写"放不进字段条件的，在 riscv 方言手写 `impl MemAccess`（riscv 本来就是手写读写的 op）；
   - affine.dma_start / dma_wait 的操作数位置靠 map 算，手写 `impl MemAccess`（与 op 同文件）；
   - linalg 结构化 op：`HasRecursiveMemoryEffects` trait 位 + `Reads(inputs) Writes(outputs)`（字段名按 `linalg_named` 宏生成的结构体；从严时 inputs 也写，保持现行为再收紧要另提）。
3. `#[mlir::op]` 生成的 `MemAccess` 进 `OpRecord`（`IrFns` 加 `mem_access`，没声明的 op 为"未知"，`NoMemoryEffect` 的为空），**删掉 `alias::AccessTable` 与 `EffectsTable` 的登记表**：
   副作用查询变成 `Dialects` / 注册表上的一个方法，所有 pass 不再各自 `EffectsTable::upstream()`。查询语义保持：`NoMemoryEffect` → 空；声明了 → 声明的；`HasRecursiveMemoryEffects` → 并上内部；否则未知。
4. 逐个方言把 139 个登记改成 op 定义里的 traits，删 `behaviors/effects/*.rs`（预计 −1400 行；只剩 mod.rs 里的查询与 `trivially_dead` 等，挪到别名层旁边）。
5. 补上旧机制本来就没覆盖、上游有 `MemRead` / `MemWrite` / `MemAlloc` / `MemFree` 的 op（memref.alloca_scope、gpu 其余、sparse_tensor、nvgpu、amdgpu、xegpu 的 load/store 类）——
   用 tblgen JSON 里操作数 / 结果上的 `MemoryEffects` 装饰逐个对照，清单写进本节。
6. 机器方言（riscv / aarch64 / x86）的访存指令声明访存事实：地址 = 基址寄存器值 + 立即数偏移（`Reads(base, 值)` 加 `Offset(imm)` 项，宏生成 `Access.offset`），供 12.17.2 的调度用。
   - 状态（2026-12-13，a00e77）：riscv（f7481db8e）、aarch64（37c89d26b）完成——读写指令手写 `impl MemAccess`（共用 `ldst*.rs` / `amo.rs` 的 `Form`），寄存器偏移与符号偏移用 `AccessSize::Whole`；x86 没有使用方（无 pre-RA 调度），待有使用方时做（统筹 011c98 定）。

验收：`EffectsTable` 类型、`behaviors/effects/` 目录、`alias::AccessTable` 都不存在；全仓库 `Effects for` 0 处；unotest 不降；`cse` / `licm` / `trivial_dce` 的测试全过。

#### 12.17.2 地址模型统一进别名层，自己判断访存的 pass 改问别名层（B）

查到的重复与不一致（"UB"）：
| 重复 | 位置 | 不一致 |
|---|---|---|
| gep 常量偏移 3 份 | `passes/transforms/sroa.rs:297 gep_offset`、`passes/dialects/llvm/sroa.rs:285 gep_offset`（别名层用这份）、`passes/dialects/llvm/instcombine.rs:673 const_gep_bytes`+`gep_indices` | transforms/sroa：`idx[0] as u64 * size` 不查溢出（debug panic / release 回绕），负下标直接放弃，只认原始常量下标；llvm/sroa：`checked_*`，动态下标是常量也认；instcombine：所有动态下标都按 `dynamic_indices[0]` 的位宽做符号扩展（下标位宽不同就算错），且要求 32/64 位指针两种布局结果相同 |
| 数据布局 2 套 | `conversions::LlvmTy`（按 `ptr_bits`，LLVM 布局）、`transforms/sroa.rs` 的 `size_of` / `layout` / `agg`（MLIR 缺省布局：`w<64` 对齐取 2 的幂否则 4） | 同一个 `!llvm.struct<(i8, i64)>` 两份算出的大小不同 |
| 底层对象 2 份 | `alias/mod.rs loc_at`（只穿 gep）、`transforms/inline.rs:1064 underlying_objects`（穿 gep、select、块参数） | 别名层看不穿 select / 块参数，inline 看得穿 |
| 逃逸分析 3 份 | `alias/mod.rs escapes`、`dialects/llvm/memory.rs`（instcombine 的 alloca 用途分类）、两份 sroa / mem2reg 的用途遍历 | 认的"不算逃逸"的 op 集合各不相同（memcpy 源、lifetime、volatile） |
| 溢出 | `alias/mod.rs alias_loc` 里 `y + n as i64`、`x >= y + n` | 偏移接近 i64 上界时 debug panic、release 判错 |
| 常量 7+ 份 | 见 12.17.4 的 `const_int` | |

做法（trait + 实现 + 操作 trait）：
1. **实现**（op 层）：派生地址的 op 实现 `PtrDerive`（mlirpass 别名层定义）：`fn base(&self) -> ValueId`、`fn offset(&self, ssa, layout: &dyn ..) -> Offset{Const(i64), Unknown}`、
   是否"同一对象内"（inbounds）。实现者：`llvm.getelementptr`、`llvm.bitcast`、`llvm.addrspacecast`、`memref` 的视图类 op（subview / reinterpret_cast / cast，偏移按 strides 算）、
   机器方言的 `addi` 类地址计算。`select` / 块参数 由别名层统一处理成"多个来源"。
2. **布局**：一个 `DataLayout` trait（`size`、`align`、`field_offset`），两个实现 `LlvmLayout{ptr_bits}` 与 `MlirDefaultLayout`；`LlvmTy` 的布局计算与 `transforms/sroa.rs` 的
   `size_of`/`layout`/`agg` 都并进去（上游 mlir `sroa` 用 `MlirDefaultLayout`，`llvm-sroa`、别名层用 `LlvmLayout`）。
3. **操作 trait**（别名层，`FuncAlias` 的方法）：`decompose(p) -> (Base, Offset)`、`underlying_objects(p) -> Option<Vec<ValueId>>`、`escapes(v)`、`uses_of(alloca) -> 用途分类`（只读 / 只写 / 复制源 / lifetime / gep / 其他），
   全部偏移运算用 `checked_*`，溢出即"不知道"。
4. 改调用方（删自己的那份）：
   - `transforms/inline.rs`：`underlying_objects` 删，改用别名层；
   - `dialects/llvm/memory.rs`：用途分类改用 `uses_of`；
   - `transforms/sroa.rs`、`dialects/llvm/sroa.rs`、`transforms/mem2reg.rs`：偏移、用途遍历改用别名层；
   - `dialects/llvm/instcombine.rs`：`gep_indices` / `const_gep_bytes` / `ptr_base_off` 删，改用 `decompose`（顺带修掉按 `dynamic_indices[0]` 扩展位宽的错）；
   - ~~`transforms/cse.rs`、`transforms/licm.rs`、`transforms/affine_licm/`、`transforms/canonicalize.rs`：读与写之间问 `FuncAlias::alias`~~ **（12-13 统筹定：撤销）** 这四个是上游同名 pass，期望取自上游 mlir-opt，上游 CSE 夹写不合并、affine-licm 只看同一 memref 值、licm 只外提无副作用 op；改问别名层会比上游多合并 / 多外提，与 fixture 对不上。**上游同名 pass 保持上游语义**，经 `Dialects::mem_effects` 读访存事实即算完成（ccfda8b37）。"读写之间问别名层"只用于 mliruno 专有 pass：`llvm-licm`、`gvn`、调度读写边；`FuncAlias` 看穿 select / 块参数（underlying_objects 接进 MemLoc）；
     memref 层由 12.17.1 的 `Reads(x)` 给出对象，别名层对 memref 的基对象（alloc / alloca / get_global / 函数参数 + `noalias`）同样分类；
   - `transforms/sched.rs`（pre-RA 调度）及 `aarch64_sched.rs` / `riscv_sched.rs`：读写边只在 `alias != No` 时加（现在任意两次读写都串行），依赖 12.17.1 第 6 步。
5. 验收：全仓库只剩一处 gep 偏移、一处布局、一处底层对象、一处逃逸；`rg "fn (gep_offset|const_gep_bytes|underlying_objects|escapes)"` 只在别名层；调度后指令数 / 动态指令数（12.3 的口径）不变差。

#### 12.17.3 verify 按上游补齐（C）

口径：`scripts/verify/gap.py <清单>`（本节新增；llvm-tblgen 导出上游 td 的 JSON，对照 mliruno op 的 traits(..)）。2026-12-13 结果：已移植的上游 op 1855 个，上游带校验 1735 个，
**mliruno 没有任何检查的 1262 个，其中上游有手写 hasVerifier 的 346 个**。按方言（ported / 上游有校验 / 上游 hasVerifier / 缺 / 缺中 hasVerifier）：

| 方言 | 移植 | 上游有 | hasVerifier | 缺 | 缺中 hasVerifier |
|---|---|---|---|---|---|
| rocdl | 373 | 364 | 0 | 349 | 0 |
| nvvm | 208 | 194 | 98 | 182 | 92 |
| llvm | 296 | 294 | 37 | 171 | 30 |
| ~~transform~~ | 234 | 150 | 46 | 136 | 36 |（**不做**：用户 12-11 定 transform 方言不兼容，unotest 不收；73 已交的 ca6577d4a / 08287dfed / 9f5b25541 原样保留，不再追加，unotest `verify/transform/` 删除）
| tosa | 102 | 102 | 52 | 61 | 45 |
| gpu | 68 | 68 | 16 | 58 | 7 |
| shape | 40 | 40 | 12 | 37 | 11 |
| sparse_tensor | 32 | 32 | 24 | 32 | 24 |
| amdgpu | 47 | 45 | 33 | 29 | 20 |
| async | 29 | 29 | 4 | 28 | 3 |
| nvgpu | 26 | 26 | 14 | 25 | 13 |
| xevm | 26 | 25 | 9 | 25 | 9 |
| xegpu | 20 | 20 | 13 | 19 | 12 |
| vector | 39 | 39 | 28 | 18 | 10 |
| mpi | 17 | 17 | 1 | 17 | 1 |
| shard | 22 | 22 | 2 | 16 | 2 |
| affine | 16 | 16 | 16 | 11 | 11 |
| linalg（非结构化） | 8 | 8 | 8 | 8 | 8 |
| ml_program | 11 | 9 | 3 | 8 | 3 |
| memref | 32 | 31 | 19 | 7 | 1 |
| tensor | 21 | 21 | 15 | 5 | 0 |
| index | 26 | 26 | 0 | 5 | 0 |
| func | 5 | 5 | 1 | 5 | 0 |
| cf | 4 | 4 | 1 | 4 | 1 |
| quant | 3 | 3 | 3 | 3 | 3 |
| bufferization | 7 | 6 | 3 | 3 | 2 |
| complex | 29 | 29 | 2 | 2 | 2 |
| arith / math / scf / ub | — | — | — | 0 | 0 |

另：`LinalgStructuredOps.td`（98 个具名结构化 op，`#[mlir::linalg_named]`）、ArmSME、OpenMP、OpenACC、SMT、部分 SPIR-V 的 td 导不出 JSON，不在上表；
其中 **linalg 98 个具名 op 上游都走 `LinalgStructuredInterface::verifyStructuredOpInterface`**（indexing_maps 个数 = 操作数个数、每个 map 的维数 = 循环数、
结果的秩、region 块参数类型），由 `linalg_named` 宏统一生成一个检查即可；arm 方言（含 SME/SVE/NEON）按 `ArmSMEOps.td` 手工对照。
x86 / riscv / aarch64 / ks 等机器方言上游 MLIR 没有，不在此项（寄存器类、立即数范围由类型与读写保证）。

做法：
- 先补**词汇**（`mlirformat::TypeConstraint` 变体与宏 `TYPE_CONSTRAINTS`、`TRAIT_CHECKS` 同步）：缺口里上游用得最多的类型约束是 `I32`(442)、`LLVM_Type`(137)、`F32`(116)、`Index`(85)、
  `Tosa_Shape`(80)、`LLVM_AnyPointer`(46)、`I1`、`AnyMemRef`、`Tosa_TensorAtLeast1D`、`AnySignlessInteger`、`LLVM_AnyVector`、`AnyVectorOfNonZeroRank`、`I64`、
  `TransformHandleTypeInterface`(197)、`TransformParamTypeInterface`、`Tosa_Tensor*`、`LLVM_AnyFloat`、`ROCDL_V{2,3,6}I32Type`、`AnySparseTensor`、`Shape_SizeOrIndexType`；
  trait：`AllElementTypesMatch`(22)、`TypesMatchWith`(11)、`AllShapesMatch`(8)、`AttrSizedOperandSegments`(49，段长之和 = 操作数个数)、`HasParent`/`ParentOneOf`、`PredOpTrait`（逐个写成 Constraint）。
  名字一律同 ODS；带参数的类型（`ROCDL_V3I32Type`、`I32`）用通用变体 `Int(32)`、`VectorOf(Int(32), 3)` 之类表达，不要一族一个变体。
  公共词汇加在 `mlirformat/src/constraint/`，只一个方言用的放方言目录的 `constraints.rs`（同 6.4）。
- hasVerifier 的逻辑照上游 `*.cpp` 的 `verify()` 逐条写成 `Constraint`，报错文字同上游（`-verify-diagnostics` 要逐字对上）；每个方言一个 `test_verify.rs`，用上游 `*invalid*.mlir` 的用例。
- **公共词汇已完成（1f，83f58a742）——写法**：
  - 类型约束：`mlirformat::TypeConstraint` 是 trait，每个约束一个标记类型，名字同 ODS，定义在 `crates/mlirformat/src/constraint/`。
    写法 `traits(I32(x), Index(y), AnyMemRef(m), LLVM_AnyPointer(p), TransformHandleTypeInterface(h))`；带参数的用泛型，ODS 的类型列表 `[A, B]` 写成元组 `(A, B)`：
    `I<32>`、`F<16>`、`VectorOfLengthAndType<3, I32>`、`FixedVectorOfLengthAndType<2, F16>`、`VectorOfRankAndType<1, (I32, F32)>`、`LLVM_PointerInAddressSpace<3>`、
    `LLVM_VectorOf<I1>`、`LLVM_ScalarOrVectorOf<F32>`、`TensorOf<(I32, I64)>`、`MemRefOf<F32>`、`Complex<F64>`、`AnyTypeOf<(I32, Index)>`。
  - 现有词汇：标量 `I1/I8/I16/I32/I64/I128`、`SI`、`UI`、`AnyI`、`F16/F32/F64/F80/F128`、`BF16`、`TF32`、`Index`、`AnyType`、`AnyInteger`、`AnySignlessInteger`、
    `AnySignedInteger`、`AnyUnsignedInteger`、`AnySignlessIntegerOrIndex`、`AnyFloat`、`AnyComplex`、`Complex` 与原有 `*Like`；容器 `VectorOfNonZeroRankOf`、`VectorOfAnyRankOf`、
    `FixedVectorOfAnyRank`、`VectorOfLengthAndType`、`FixedVectorOfLengthAndType`、`VectorOfRankAndType`、`AnyVectorOfNonZeroRank`、`AnyVectorOfAnyRank`、`TensorOf`、
    `RankedTensorOf`、`AnyTensor`、`AnyRankedTensor`、`AnySparseTensor`、`MemRefOf`、`AnyMemRef`；LLVM `LLVM_Type`、`LLVM_AnyPointer`、`LLVM_PointerInAddressSpace`、
    `LLVM_AnyVector`、`LLVM_VectorOf`、`LLVM_ScalarOrVectorOf`、`LLVM_AnyFloat`、`LLVM_AnyStruct`、`LLVM_AnyAggregate`；transform `TransformHandleTypeInterface`、
    `TransformParamTypeInterface`、`TransformValueHandleTypeInterface`。summary 逐字照上游，报错 `operand #k must be [variadic of ]<summary>, but got '<type>'`，
    k 同 ODS（全部 operand / 全部结果平铺后的位置，不是字段序号）。
  - 方言专有类型（`!async.token`、`Tosa_*`、`Shape_SizeOrIndexType` 等）：在方言 `constraints.rs` 写标记类型并 `impl mlirformat::TypeConstraint`（`holds` + `summary`），
    名字同 ODS，加 `#[allow(non_camel_case_types)]`；别名如 nvvm 的 `LLVM_PointerShared` 直接 `pub type X = LLVM_PointerInAddressSpace<3>;`。单独用在 traits 里写
    `AnyTypeOf<Async_TokenType>(x)`（带 `<..>` 的项宏才认作类型约束；不认识的名字按 op 所在模块解析，要 `use super::constraints::X`）。
  - trait 检查：`AllElementTypesMatch` / `AllShapesMatch` / `AllRanksMatch(a, b)`；`TypesMatchWith<X>(from, to)`（X 实现 `mlirformat::TypesMatchWith`：`const SUMMARY` + `fn transform`）；
    `AttrSizedOperandSegments` / `AttrSizedResultSegments` 无参写进 traits；`ParentOneOf(A, B)` 同 `HasParent`。
  - 改名：`SignlessIntegerOrIndex` → `AnySignlessIntegerOrIndex`。
- **约束写法（公共词汇，83f58a742 / ddbd3954f / 08ff5a1e7，`mlirformat/src/constraint/`）**：`traits(..)` 里的 `约束(字段, ..)` / `约束<参数>(字段, ..)`，
  字段是 operand / 结果时是类型约束（`TypeConstraint`），字段是属性时是属性约束（`AttrConstraint`）；名字同 ODS，summary 逐字照上游。
  - 类型：`I32(x)`、`I<32>`、`F16`、`Index`、`AnyMemRef`、`VectorOfLengthAndType<4, F16, 8>`（多长度在末尾）、`LLVM_PointerInAddressSpace<3>`、`TransformHandleTypeInterface` 等；
    ODS 类型列表写成元组（任一）：`AnyTypeOf<(I32, F32)>`；报错 "operand #k must be [variadic of ]..., but got '...'"，k 按平铺位置。
  - 属性：`I32Attr(m)`、`ConfinedAttr<I32Attr, IntIsOneOf<16, 32>>(m)`、`ConfinedAttr<I64Attr, (IntMinValue<0>, IntMaxValue<15>)>(x)`（谓词元组 = 全都满足）、
    `AnyAttrOf<(I32Attr, I64Attr)>(y)`、`ConfinedAttr<DenseI64ArrayAttr, DenseArrayStrictlySorted>(z)`；负数写 `IntMinValue<{ -1 }>`；
    报错 "attribute '<ODS 名>' failed to satisfy constraint: <summary>"，先于操作数类型查；`Option<Attribute>` 字段没有就不查；没写类型的整数 / 浮点属性算满足种类。
  - 方言专有的：在方言 `constraints.rs` 写同名标记类型实现 `TypeConstraint` / `AttrConstraint`；嵌在上面的写法里直接写，单独用时写 `AnyTypeOf<X>(..)` / `AnyAttrOf<(X,)>(..)`
    （带 `<..>` 的项宏才认作约束），op 文件 `use super::constraints::X`。不要再为"某属性是 I32Attr"写一个 `Constraint` 结构体。
  - 多字段：`AllTypesMatch` / `AllElementTypesMatch` / `AllShapesMatch` / `AllRanksMatch(a, b)`、`TypesMatchWith<X>(from, to)`（X 实现 `mlirformat::TypesMatchWith`）；
    无参 trait 位：`AttrSizedOperandSegments` / `AttrSizedResultSegments`；`HasParent` / `ParentOneOf(A, B)`。
- 每做完一个方言，`gap.py` 该方言的"缺"归零（个别做不了的写进本节"遗留"并说明原因）；`--verify` 在上游 660 个 fixture 上不得新增误报。

#### 12.17.4 冗余压缩（D）

1. **选指令公共层**（`passes/conversions/llvm_to_{x86,aarch64,riscv}`，共 16903 行）：x86 与 aarch64 连续 ≥3 行相同的约 2500 行
   （`wide.rs` 601/695、`int.rs` 444/521、`ctrl.rs` 323/626、`intr.rs` 288/406、`float.rs` 224/332、`emit.rs` 209/457、`mod.rs` 164/207、`mem.rs` 141/212、`atomic.rs` 62/144、`rotate.rs` 38/95），
   riscv 与它们相同 25–50%。做法：`conversions/isel/`（新目录，不是新 crate）放与目标无关的部分——i128 / 宽整数拆分、浮点字面量转位（`float_bits(lit, double)` 三份逐字相同）、
   intrinsic 展开为调用 / 序列、控制流与 switch 降级、`Emit` 的通用部分；定义"目标"trait（`IselTarget`：寄存器类、立即数范围、加减乘移位比较的具体 op、调用约定），三家各实现一份，
   公共层按 trait 写一次。验收：三家合计至少 −2000 行；`run-*.sh` 三个架构、`probe.sh`、x86 探测 34/34、llvm-mc 对照不退。
2. **小工具函数**（pass 层的自由函数复制）：`ty_of` 16 份、`const_int` 7 份（返回 i64 / u64 / i128 三种，认的常量 op 与字面量写法各不相同：gvn 把负数 `as u64`、
   ownership_dealloc 只认 arith.constant、alias / llvm::sroa 只认 llvm.mlir.constant、有的认 `true`/`false` 有的不认、有的 `parse_int`（十六进制）有的 `trim().parse()`）、`int_attr` 7、`konst` 6、
   `float_bits` 6、`index_const` 5、`i32c` 5、`is_int` 5、`static_shape` 4、`const_index` 4、`cint`、`attr_int`、`truthy`/`is_false`/`not_volatile`、`parse_int`。做法：
   - 实现：常量类 op（`arith.constant`、`llvm.mlir.constant`、`index.constant`、`index.bool.constant`、`ub.poison` 除外）实现 `ConstantLike { fn value(&self) -> &Attribute }`（mlirformat，op 层）；
   - 操作 trait（mlirpass）：`ConstQuery for SsaCfg`：`const_int(v) -> Option<ApInt>`（按值的类型位宽解释，有符号 / 无符号由调用方 `.as_i64()` / `.as_u64()` 显式取，不许 `as`）、`const_index`、`const_float`、`const_attr`；
     `Build for Rewriter`：`ty_of`、`index_const`、`int_const(w, v)`、`i32_const`；`Attribute` 的 `as_int` / `is_true`（mlircontext 已有的就用已有的）；`Type::static_shape` / `is_int(w)` / `float_bits`（mlircontext）。
   - 删掉全部复制；`rg "^fn (ty_of|const_int|konst|cint|index_const|i32c|const_index|static_shape|is_int|int_attr|attr_int|float_bits)\b"` 结果为 0。预计 −400 行。
3. **地址追溯**：并入 12.17.2。
4. 两份 sroa（`llvm-sroa` 与上游 `sroa`）是 12.3 定下的，**不合并 pass**，只合并它们的布局 / 偏移 / 用途遍历（12.17.2）。

#### 12.17.5 分派（2026-12-13 统筹 011c98；七个会话均摊，每人都有份，没有人空手）

**测试（用户 2026-12-13 定）：除统筹 011c98 外任何会话不许跑测试**（cargo test / nextest / bench、`~/unotest/run.py`、`run-*.sh`、`probe.sh`、`parity.py`、`upstream_run.py`、`compare.py` 等），
用户级 PreToolUse hook（`~/.claude/hooks/no-test.sh`）直接拦截。各会话只用 `cargo check` / `cargo build` 保证编得过，**直接快速推进、随做随提交**；提交号发给 011c98，由它统一跑回归，
发现退步再派回原作者修。上文 12.17 总原则里"回归"一条改由统筹执行。
统筹不复制仓库（用户 2026-12-13 定方案 2）：**直接在共享工作区上测，工作区能编过时才测**。因此各会话**每次保存都必须保持整个工作区 `cargo check` 能过**
（改接口时调用方同一次改完；做到一半编不过的改动不要留在工作区——先写在新文件里不接入，或者一口气改完）。回归结果会混进别人未提交的改动，
统筹按"上次通过以来的提交 + 当时工作区改了哪些文件"归因，退步派回最可能的作者，作者自查。

**及时留 unotest 用例（用户 2026-12-13）**：每做完一步，**同一时间**把对应用例写进 `~/unotest`（README 的格式，一个文件一个点），提交 unotest 仓库，
unotest 提交号和 mliruno 提交号一起发给统筹——不能跑测试，但用例必须留下，由统筹跑。
- verify：每条新约束至少一个报错用例，放 `test/mlir/mlir23/hand/verify/<方言>/<op>/<点>-bad.uno`：`args: --verify %s`，`negative:` 的 `phase: parse`、`message:` 写报错文字
  （同上游 `expected-error` 的文字）；上游 `*invalid*.mlir` 里有的用上游原文改写，`source:` 写出处；op 改了 traits 后用 `tools/gen_decl.py` 刷新 `decl/`。
- 访存事实 / 别名层 / 地址模型：每条行为变化（能越过的读写、能删的 alloca、能提的读、调度能交换的访存）一对 `test/pass/<pass>/<名字>.before.uno` + `.after.uno`；
  不该变的也要一个（证明保守处不出错）。
- 选指令公共层、小工具 trait：纯重构，行为不变，不新增用例；如果合并时统一了原来不一致的行为（常量、偏移、布局），给统一后的行为补用例。
- pass 用例的 `.after.uno`：与上游同名的 pass 用 `~/unotest/tools/expect.py` 生成（取上游 mlir-opt 23.1.5 的输出，不跑 mliruno，允许）；mliruno 专有的 pass
  （`llvm-sroa`、`instcombine`、`gvn`、`convert-llvm-to-*`、`*-sched`、`*-regalloc` 等）照意图手写完整输出，**不许用自己编的 uno-opt 生成**。`.before.uno` 不带 CHECK 行
  （run.py 对成对用例报元数据错误）；新目录同时登记 `features.txt` 与 `tools/passes.py`。
- 回归时统筹先跑这些新用例，再跑全量。

| 会话 | 结构性任务 | verify 份额（12.17.3） | 先后 |
|---|---|---|---|
| indvars 续做 [a00e77]（中端） | 12.17.2 地址模型与别名层：`PtrDerive` / `DataLayout` / `decompose` / `underlying_objects` / `escapes` / `uses_of`；改 inline、instcombine、memory.rs、两份 sroa、mem2reg、sched | llvm 171 | 别名层由 b506ae 先提交（它写的），之后归你 |
| 四个同事广播协作 [0461d9] | 12.17.1 访存事实顶替 effects：扩 `Access` 与 traits 词汇、`OpRecord` 带 `mem_access`、139 个 op 迁移、删 `behaviors/effects/` 与两张登记表（上游同名 pass 不改语义） | tosa 61 + gpu 58 + shape 37 + mpi 17 + shard 16 = 189 | `Access` 结构由你定，`FuncAlias` 由 a00e77 定 |
| mliruno 编译 Rust、C、C++ 支持 [b506ae] | 别名层（23d6d70b9）、选指令公共层前三步（3fbd4d7cd、c338af9a2、f751a06b5，累计 −736）已交；**12-13 用户改派去 ~/docc-mliruno，余下转出**（见下两行） | — | |
| jw238-1f [f201c8]（verify 负责人） | 12.17.3 公共词汇（`TypeConstraint` 通用变体、`AllElementTypesMatch` / `TypesMatchWith` / `AllShapesMatch` / `AttrSizedOperandSegments` / `ParentOneOf`）——**最先做，别人等它** | 核心方言：vector 18、affine 11、linalg 8 + 98 个具名结构化 op（宏统一生成）、ml_program 8、memref 7、tensor 5、index 5、func 5、cf 4、quant 3、bufferization 3、complex 2、ub 1、arm（对照 ArmSME）≈ 180 | 词汇做完通知全体 |
| jw238-43 [1d8e41] | 12.17.4-2 小工具函数 trait 化（`ConstantLike` / `ConstQuery` / `Build` / `Type`、`Attribute` 方法），删光复制 | rocdl 349（多为 `I32` / 向量类型约束） | `ConstQuery` 落地后通知 a00e77 / 0461d9 改用 |
| jw238-5b [c05196] | — | nvvm 182 + sparse_tensor 32 + amdgpu 29 + async 28 = 271 | |
| 12.11 x86 [3fe3bb] | — | transform 136 + nvgpu 25 + xevm 25 + xegpu 19 = 205 | |
| ↳ indvars 续做 [a00e77]（接 b506ae） | 12.17.1 第 6 步机器方言访存事实（riscv / aarch64 / x86 访存指令 impl MemAccess；需求清单见 42 → b506ae 转来的 8 条：成对形式一条合计、addr=基址 + offset=已乘比例字节偏移、寄存器偏移用 Whole、pre/post-index、ordered、调用 / 屏障 ReadsAny+WritesAny、x86 disp / index）；连同别名层认机器层地址（帧对象、全局量、加减立即数）与 sched.rs 读写边改问别名层，三架构各一提交、配 unotest | — | 需求方即实现方 |
| ↳ jw238-5b [c05196]（接 b506ae，nvvm 之后） | 12.17.4-1 选指令公共层余下步骤（三家合计 ≥ −2000 行，已减 736；下一步 float / mem / call 规则并入 `conversions/isel/`） | — | |

- 共享文件（`mlirformat/src/constraint/`、`macros/src/op/*.rs`、`alias/mod.rs`、`mlirformat/src/mem_access.rs`）按 hunk 提交，冲突时等 3 秒重读重试，三次不成找对方协商（CLAUDE.md）。
- 进度：每人完成一个方言 / 一步就在本表后面追加"完成：…（提交号，行数变化）"，并 SendMessage 给 011c98；回归结果由 011c98 追加。统筹答不了的问用户。
- 完成：12.17.3 公共词汇（1f，83f58a742，constraint + 宏 1690 → 2590 行）。`TypeConstraint` 改成 trait，约束是同 ODS 名字的标记类型（`mlirformat/src/constraint/`），
  带参数的用泛型（`I<32>`、`VectorOfLengthAndType<3, I32>`、`LLVM_PointerInAddressSpace<3>`），ODS 类型列表写成元组；方言专有的在方言 `constraints.rs` 实现 `TypeConstraint`，
  `traits(..)` 里单独用时写 `AnyTypeOf<X>(字段)`（带 `<..>` 的项宏才认作类型约束）。新 trait：`AllElementTypesMatch` / `AllShapesMatch` / `AllRanksMatch`（`TypeMatch`）、
  `TypesMatchWith<X>(from, to)`（X 实现 `mlirformat::TypesMatchWith`）、`AttrSizedOperandSegments` / `AttrSizedResultSegments`、`ParentOneOf`。
  类型约束的下标改成同 ODS 按平铺位置数、可变组报 "variadic of"。
- 完成：12.17.4-1 第一步（b506ae，3fbd4d7cd，1430 → 1231 行）：`conversions/isel/` 立 `IselTarget`（目标标记 + 发射器 GAT）与 `Isel`（基本指令），x86 / aarch64 的 `i128` 拆分并成 `isel/wide.rs`，两家只留 `isel.rs` 实现 `Isel`。下一步：Emit 固有方法挪进 `Isel`，合并 int / ctrl / intr / float。
- 完成：12.17.4-1 第二步（b506ae，c338af9a2，−154 行）两家 `Emit` 的基本指令直接实现 `Isel`、删转发；第三步（f751a06b5，−384 行）两家 `int.rs` 并成 `isel/int.rs`（钩子：立即数、`divrem`、`cc`、`zero_extended`；`IselTarget::LOOSE`）。累计 −736。x86 常量逻辑右移不再补 `movsx`（统一到 aarch64），unotest 用例待工作区能编后补。下一步：intr / float / ctrl，再接入 riscv。
- 完成：12.17.3 nvgpu（73，dee3303cd 手写校验 14 个 op + fccdce385 类型约束，gap.py nvgpu 缺口 25 → 0）；`test_verify.rs` 75 条与 unotest `verify/nvgpu/` 75 条（6619de10），取自上游 NVGPU invalid / truncf / extf。
- 完成：12.17.3 async + sparse_tensor（5b）：async 40f8410a8（await / func / return 手写校验、HasParent）+ 9d3c09137（类型约束、runtime.load / store 的 TypesMatchWith），缺口 28 → 0，unotest 53a2d0fc / 8710a062（6 例）；sparse_tensor deb66d264（20 个手写校验 + 类型约束，方言约束 `AnySparseTensorSlice` / `SparseTensorStorageSpecifier` / `AnyNon0RankedMemRef` / `Strided1DMemRefOf` / `StridedMemRefRankOf`；`AnySparseTensor` 报错名改同上游 any non-token type），缺口 32 → 0，`test_verify.rs` 84 例与 unotest `verify/sparse_tensor/` 84 例（4f1f7f5e）取自上游 invalid.mlir（迭代空间一族 op 未搬入，不在内）。下一步 amdgpu → nvvm。
- 完成：12.17.3 amdgpu（5b）：40507a312 补了上游全部 33 个 hasVerifier 和全部类型约束，gap.py amdgpu 缺口 29 → 1；`test_verify.rs` 120 例，unotest `verify/amdgpu/` 120 例（c4dd1bca），都取自上游 invalid.mlir。公共词汇 c3c6f353b 加了小浮点（F8E4M3FN 等 8 个），VectorOfLengthAndType / FixedVectorOfLengthAndType 可以写多个长度。遗留：ODS 的属性约束没做（mfma / wmma / scaled_mfma / sparse_wmma 的 m、n、k 取值集合，sched_barrier 的 opts，上游有 14 例），也就是说 "attribute .. failed to satisfy constraint" 这类报错还没有统一的写法。
- 完成：12.17.3 nvvm（5b）：类型约束 26c01cbd5（183 个 op 按上游 td 生成）；手写校验 e6a2939c4 / 8126439bd / 3fe188eb8 / e7f738109 / 052235a4e 共 58 个 op（cp.async*、mbarrier*、convert*、prmt、shfl、ld/st/movmatrix、fence.proxy*、prefetch、redux、tensormap.replace、addf/subf/fma/sqrt/divf、tcgen05.*、wgmma、mapa）；属性约束 cb76a54af（nvvm 59 个、amdgpu 25 个 op）。gap.py nvvm 缺口 182 → 4，amdgpu 剩 1，都是枚举属性。`test_verify.rs` nvvm 97 例、amdgpu 132 例；unotest 25c27acb。回归修复 cb76a54af：sparse_tensor.yield 缺 IsTerminator 造成误报，amdgpu 3 例。遗留：mma.sync / mma.sp / mma.block_scale / mma.sp.block_scale / wmma.load / store / mma 这 7 个手写校验还没做，依赖上游的 intrinsic 表和 inferMMATypeFromMNK；另有 4 处类型约束译不出来：长度列表超过 4 个，以及 "LLVM struct type"。
- 完成：12.17.3 nvvm 收尾（5b）：0835a049d 补上 mma.sync / mma.sp.sync / mma.block_scale / mma.sp.block_scale / wmma.load / store / mma 这 7 个手写校验。wmma 支持哪些组合，由 `scripts/verify/gen_nvvm_mma_tables.py` 从上游 `NVVM_MMA_OPS` 生成到 `nvvm/mma_tables.rs`。0ee682d44 补了枚举属性约束和余下 4 处类型约束，amdgpu 的 sched_barrier 也一并补上。至此 async / sparse_tensor / amdgpu / nvvm 四个方言 gap.py 全部归零，上面一条"遗留"已清。test_verify nvvm 115 例；unotest d7b5233d。
- 完成：12.17.3 xegpu（73，24613b1e4，gap.py xegpu 缺口 19 → 0）；`test_verify.rs` 76 条与 unotest `verify/xegpu/` 76 条（b4231920），取自上游 XeGPU invalid。layout 能否分发照上游三段，拿不准时按可分发（不误报）。
- 完成：12.17.3 xevm（73，1318d0666，gap.py xevm 缺口 25 → 0）；`test_verify.rs` 12 条与 unotest `verify/xevm/` 12 条（938601ea），取自上游 LLVMIR invalid 的 xevm 段。
- 完成：12.17.4-2 第一步（43，b6d27efbf，涉及 71 文件 28976 → 28821 行）：`mlirformat::ConstantLike`（arith / llvm / index 四个常量 op）、`mlirpass/src/consts.rs` 的 `ConstQuery for SsaCfg`（`const_attr` / `const_int → ApInt` 按值类型位宽 / `const_index`）与 `IrBuild`（`Rewriter`、`conversions::Build`：`ty_of` / `index_const` / `int_const` / `llvm_int_const`），mlircontext 加 `ApInt::as_i64/as_u64`、`FloatKind::bits`、`Type::static_shape/is_int`、`Attribute::as_bool/as_i64`；删 const_int 7、ty_of 15、index_const 5、i32c 6 等。统一后的行为用例 unotest 557bafae（llvm-gvn 负数常量、llvm-sroa 认 arith 常量、instcombine 分支认 arith 常量）。遗留：`llvm_to_{x86,aarch64,riscv}` 里的 `const_int` / `float_bits` 等 b506ae 的 isel 公共层后再并；amdgpu_to_rocdl 的 `attr_int` / `ty` / `i32_const`、mlirformat 方言层的 `int_attr` / x86 `const_int`。
- 完成：12.17.3 rocdl（43，a52004441，gap.py rocdl 缺口 349 → 0）：类型约束按 ROCDLOps.td 的 summary 生成（351 个 op）；`rocdl/constraints.rs` 放 permlane swap 的结果结构体、17 个只有属性约束的 op（I16Attr / I32Attr / SchedGroupMask）与缓存策略四类（36 个 op）。`test_verify.rs` 14 条与 unotest `verify/rocdl/` 14 条（c5e791ec），缓存策略四条取自上游 rocdl-cache-policy-invalid.mlir；另有 unotest pass 用例 151b2fa0、df1bc435（12.17.4-2 统一后行为）。
- 完成：12.17.3 llvm（43，从 42 转来；gap.py llvm 缺口 163 → 0）：39d8e29f6 类型约束 150 个 op（llvm/constraints.rs 加 Token / LLVM_MetadataType / LLVM_AnyNonAggregate / LLVM_LoadableType）；0f8de2e40 属性约束用公共词汇（46 个 op、106 项）；照 LLVMDialect.cpp 补手写校验 05cfc2a98、5794f2380、b56ac89db、65cdc7ddd、46fb88c19——zext/sext、bitcast、sincos、masked.gather/scatter、fence、return、extractvalue、getelementptr、load/store 原子、assume、linker_options、module_flags、global_ctors/dtors、ifunc、blocktag、dbg.label、noalias.scope.decl、landingpad、llvm.func、mlir.constant、mlir.zero、ptrtoaddr、blockaddress。`test_verify.rs` 约 70 条取自上游 invalid*.mlir；unotest 29f81d4a、cb3a2435（每 op 一条类型约束 142 条）、85b598d7、adcc5cd9、bae99bb3，全部用上游 mlir-opt 核过。另：rocdl 属性约束并入公共词汇 834aec0bd（+376 项 I*Attr，unotest 0e71fd86 228 条）；I1Attr 认 true/false 修 143dbdb4d。遗留：mlir.constant 的 dense 元素个数、module_flags 逐键值检查；llvm 属性约束的报错用例——上游对 property 在属性转换时就报 "Invalid attribute `x` in property conversion"，与 AttrConstraint 的 "failed to satisfy constraint" 不同，无法用上游核对，没写。
- 完成：12.17.3 linalg 命名 op（43，从 1f 转来）：verifyStructuredOpInterface 由 `#[mlir::linalg_named]` 统一生成（d74f74bbc、da3731db6，linalg/structured.rs）：纯张量 / 纯缓冲、操作数有秩、region 一个块与块参数类型、indexing_maps 个数 / 符号 / 维数 / 秩，以及形状与循环范围一致；maps 来源三种——indexing_maps 字段、卷积池化的 linalg.memoized_indexing_maps、逐元素的秩多态恒等 map，84 个命名 op 全覆盖。unotest e0fe6327（每 op 一条张量缓冲混用，76）、f4332a45（形状不一致 57）、上游 invalid 12 条，全部用上游 mlir-opt 核过；test_structured.rs 7 条。未做：matmul 一族 hasDynamicIndexingMaps 的 verifyIndexingMapRequiredAttributes（广播语义）、contract；SPEC 说 98 个，mliruno 现有 linalg_named 84 个。
- 完成（续）：linalg matmul 一族自定义 indexing_maps 的广播 / 转置校验 02b4e1432（linalg_named 加 `verify = X`，排在结构化检查之前，同上游次序），unotest 2e2c35cf（上游 invalid 33 条）；contract 手写两条 54ea8894；fill_rng_2d 也挂上结构化校验 e1cc62689（unotest 071834c1）。关于 98：上游命名结构化 op 实为 85 个（LinalgNamedStructuredOps.yaml 81 + td 里 matmul / contract / batch_matmul / batch_reduce_matmul），mliruno 全部已移植（84 个 linalg_named + 手写的 fill_rng_2d），全部有结构化校验；98 是笔误。属性约束两层报错（1f 0936f2e0f）的存储类用例：unotest 69a8b53f（rocdl 228、llvm 60）。
- 进行中（43，12.19 起暂停）：core 份额 vector 16 / affine 11 / ml_program 8 / quant 3。已完成 quant（61fa7e84c，unotest a63a31ee）、vector 11 个 op 的类型约束与 maskedload / maskedstore / expandload / compressstore / gather / scatter / type_cast 的 verify、affine 8 个 op 的类型约束（8216b7cc9）。待续：vector.contract 的 verify 与类型（AnyVectorOfNonZeroRankNonI0Elem）、deinterleave / from_elements / to_elements / print / scalable.extract 的 PredOpTrait、gather / scatter 的 TensorOrMemRef 基址、step 结果类型、type_cast 的 StaticShapeMemRefOf；affine 11 个 hasVerifier；ml_program 8 个（global / output / return 的 verify、MLProgram_TokenType）；vector / affine 新约束的报错用例。
- 完成：12.17.2 第 1、2 步（a00e77）：f8283c9d7 底层对象 / 常量 gep 偏移 / 地址分解进别名层（删 inline.rs `underlying_objects`、instcombine `gep_indices` / `const_gep_bytes` / `ptr_base_off`，修按 `dynamic_indices[0]` 位宽扩展的错，`alias_loc` 改 checked；2825 → 2790 行）；7f45e9fa1 `alias/layout.rs`：`DataLayout`（`LlvmLayout` / `MlirDefaultLayout`）、唯一的 `agg` / `struct_layout` / `gep_offset`（删两份 sroa 的布局与偏移、`LlvmTy` 的结构体排布、`llvm_struct` 的 `split_top`、`func_to_llvm` 的 `is_llvm_ptr`；5705 → 5694 行）。unotest b809bf3e（5 对）。下一步：`escapes` / `uses_of` 合并（memory.rs、sroa、mem2reg），之后调度读写边。
- 完成：12.17.3 transform（73，ca6577d4a 句柄类型约束 115 个 op + 08287dfed 手写 verify 34 个 op 与余下类型 / 属性，gap.py transform 缺口 131 → 2）；`test_verify.rs` 33 条与 unotest `verify/transform/` 33 条（130fb14d）。遗留：`apply_patterns.tensor.rewrite_as_constant`、`type_conversion.tensor.cast_shape_dynamic_dims` 只有 UnitAttr（mliruno 字段是 bool，读入即保证，没有可失败的检查）；named_sequence 的"消耗"标注检查（verifyFunctionLikeConsumeAnnotations）与 dialect_to_llvm 的"方言已加载 / 实现 ConvertToLLVMPatternInterface"要上下文与接口信息，不在格式层。
- 完成：12.17.2 全部（a00e77）：第 3 步 94d528cf0 `alias/uses.rs`（`uses_of` / `root_alloca` / `libc_args`，删 escapes、memory.rs、llvm-sroa、const_copy_elim、inline 各自的用途遍历；3152 → 3086 行）；53c5c4902 FuncAlias 看穿 select / 块参数；a49332442 上游 sroa 保持只认原始常量下标；f7481db8e / 37c89d26b 机器地址（`alias/machine.rs`：帧 sp_in、全局量、加减立即数）与 `sched.rs` 读写边改问别名层（至少一边写且不是 No 才加边）。上游同名的 cse / licm / affine_licm / canonicalize 保持上游语义（经 MemEffects），PtrDerive 不做（统筹定）。unotest b809bf3e、052efa7f、e5b9653e、3b6606c3、e83d2bb8、c37abd01、021c5883。

### 12.18 rustc 后端默认多线程、串行部分尽可能全部并行化（用户 2026-12-13 定；统筹 011c98）

用户原话："这个编译后端就应该是默认多线程"；"串行的部分尽可能全部并行化"。默认即多线程，不靠调用方开关、不加环境变量；单线程只作为对照（`ThreadSingle`）存在于测试里。

**现状（统筹 12-13 读代码）**：

| 环节 | 位置 | 现状 |
|---|---|---|
| 各 CGU 依次处理 | `exts/rustc_codegen_mliruno/src/lib.rs:127` `for cgu in codegen_units` | **串行**：一个 CGU 生成文本 → 读入 → pass → 发射完，才轮到下一个 |
| MIR → llvm 方言文本 | `module.rs:20` `codegen_cgu`，`for (item, data) in cgu.items_in_deterministic_order` | **串行**：逐函数 `FnCx::translate`，共享一个 `&mut Unit`（声明 / 全局量 / `defined` 集合） |
| 分配器垫片 | `lib.rs:155` | 串行，在所有 CGU 之后 |
| 文本 → SSA | `target.rs:201` `dialects.parse(&ctx, text, exec)` | 传了 `ThreadMulti`，实际并行度待测 |
| pass 流水线 | `target.rs:202` `self.passes().run(.., exec)` | 传了 `ThreadMulti`，哪些 pass 内部是串行的待测 |
| 发射 ELF | `target.rs:220` `target.emit(&mut out, exec)` | 传了 `ThreadMulti`，待测 |
| `ThreadMulti::default()` | `lib.rs:120`、`module.rs:91` | 每 CPU 一线程，**每次 codegen 新建一个池**（`module.rs:91` 的 validate 路径另建一个） |

**要做的**（每项配实测：同一 crate 的 CPU 时间 / 墙钟时间比，和改前对比；产物逐字节不变或校验和同 LLVM）：

1. **CGU 并行**：各 CGU 的"生成文本 → 读入 → pass → 发射"互不依赖，整体并行。`TyCtxt` 在当前 nightly 是 `DynSync`，
   照 `rustc_codegen_ssa::base::codegen_crate` 用 `rustc_data_structures::sync::par_map`（或 `FromDyn` 包一层后进 `ThreadMulti`）；结果按原 CGU 顺序收集，诊断顺序稳定。
   分配器垫片与 CGU 一起并行。整个后端只建**一个** `ThreadMulti`，各处共用。
2. **CGU 内逐函数并行翻译**：`FnCx::translate` 改成每个函数各自产出（函数文本 + 本函数用到的声明 / 全局量 / 定义集合），
   并行翻译后按 `items_in_deterministic_order` 的顺序合并、声明去重；`Unit` 不再以 `&mut` 共享。输出文本与改前逐字节相同。
3. **读入 / pass / 发射内部的串行段**：用 `sample`（macOS）或 Instruments 对编 serde_json / regex_lite / libm 的 rustc 进程采样，
   列出只有一个线程在跑的区段（哪个 pass、哪一步），逐个并行化：函数级 pass 按函数并行（`FuncOp` 之间无依赖）；
   模块级 pass（inline、symbol-dce、全局量处理）里能按函数拆的拆开；发射阶段各函数的编码并行、最后按序拼节。
   结论（各区段并行前后的占比）写回本节。
4. **验收**：`codegen-units = 1` 时，编最慢的三个 crate 的 CPU / 墙钟比 ≥ 机器核数的一半（负载空闲时测）；`codegen-units = 16` 时墙钟时间明显低于 1 的；
   run-{riscv,aarch64,x86}.sh、probe、rustc 对比（`~/.cache/mliruno-bench/work`，21 项校验和同 LLVM）全过——这些由统筹跑。

**进展**：1、2 已交（73，2ed83121c）：生成文本走 `par_map`，读入→pass→发射与分配器垫片同一个 `ThreadMulti`，逐函数局部 `Unit` + `absorb` 合并。
限制：rustc 默认单线程模式下 `TyCtxt` 不能跨线程，`par_map` 退化为依次执行，第一段（MIR→文本）只有 `-Zthreads=N>1` 才并行——是否在调用方默认加 `-Zthreads` 待用户定。
"先取齐查询结果再并行"评估后否决（约 200 处链式 tcx 查询，等于重写后端前端）；改做 **5. 两段重叠**：主线程依次生成 CGU 文本、生成一个交一个给池，
并发 CGU 数上限 = 池线程数，墙钟 ≈ max(第一段, 第二段/核数)；codegen-units = 1 时无收益（靠 -Zthreads 或第 3 项）。统筹测量第一段占总编译时间的比例。

**分工**：

| 会话 | 份额 |
|---|---|
| 12.11 x86 [3fe3bb]（73，rustc 后端负责人） | 1、2（`exts/rustc_codegen_mliruno/src/` 内）；做完 transform 收尾与 nvgpu / xegpu 误报后立即开始，先于 regalloc 队列 |
| indvars 续做 [a00e77]（42） | 3（mlirformat 读入、mlirpass 流水线与各 pass、mlirtarget 发射内部的串行段）；12.17.2 收尾后开始 |
| 统筹 011c98 | 每步实测 CPU / 墙钟比与 rustc 对比，结果写回本节 |

### 12.19 产物速度第一（用户 2026-12-13 定；统筹 011c98）

用户原话："我要的除了调试速度，还有编译速度，编译产物的速度，**产物速度是第一位的，否则这个编译器是失败的**，其次是编译速度"。
优先级：**产物速度 > 编译速度 > 调试（dev）速度**。12.17 的 verify / 冗余压缩照做，但排在本节之后；任何提交让产物变慢都算退步，派回作者。

**验收门槛（用户 2026-12-14 加码："产物不变或者更快，速度要求提升"）**：每个提交的产物只许 ① 逐字节不变，或 ② 量出来更快。
- 重构类（RV<> / FpWidth / HighBits / 泛型 InstructionSelect / 并入 Select / 冗余合并）：必须逐字节不变。
- 优化类：提交信息写明变在哪、预期哪些内核 / 小算子更快；统筹用 objcmp（两轮冻结产物逐 .o 比对：rustc 后端 tests × aarch64/x86/riscv64 × O0/-O，RV32 progs 两条线）+ 精确计时核。
- 修正确性的提交允许产物变，但不许顺带变慢。变了又没量出更快 = 退步，打回作者。

**基线**（统筹 12-13 23:10，后端 c7c83e92d release，`~/.cache/mliruno-bench/work`，aarch64-linux 原生，交替 5 轮取最小，21 项校验和全同 LLVM）：
几何平均 **2.12×** LLVM。逐项：xxh3 28.4×、map 10.3×、rand 3.23×、hex 2.72×、crc32 2.65×、sha1 2.35×、regex 2.34×、b64 1.97×、json 1.98×、sha256 1.95×、
itoa 1.73×、ryu 1.72×、adler32 1.70×、libm 1.65×、deflate 1.36×、sha512 1.25×、sort 1.18×、sea 1.12×、sip 1.15×、fnv 1.08×、xxh64 1.07×。
.text：mliruno 1.58 MB / LLVM 0.86 MB。编译（release，多线程）：25.1 s / 5.7 s；最慢 regex_lite 24 s、serde_json 20.5 s、kern 18 s（LLVM 各 1–2 s）。

**目标**（用户 12-14 上调，取代原"每项 ≤ 1.5×、几何平均 ≤ 1.2×"）：release 产物要求**快于 LLVM**，至少**每项 ≤ 1.1×**（mliruno ÷ LLVM）。
现状 m16（统筹 12-15 23:59，后端 f65c7e85a，口径同 h31；同事编译降级，后端指纹前后一致，57 项校验和全同 LLVM）：几何平均 **0.976×**（空对照 0.985，误差约 1%；同场重跑 h31 0.980、5e703634b 0.976，当天的重构产物速度持平）。**超 1.1×（6 项）**：op_struct_aos 1.70（5e703634b 为 1.06，当晚新退化，疑 1e7f838c2，已让 1f 撤）、regex 1.58、json 1.31、op_sdiv_const 1.20、sha1 1.18、deflate 1.15；ryu 1.10、sort 1.10、map 1.09（空对照 1.17，抖动大）。
编译时间 m16（逐个配置顺序跑、交替 3 轮取最小，`-p kern` 连依赖冷编，cargo 并行 + -Zthreads=18）：release 3.5 s / LLVM 3.1 s（1.14×），单 crate 几何平均 1.3×，最差 regex_lite 2.2 / 0.8；dev 4.7 s / 2.5 s（1.8×），单 crate 几何平均 2.9×，最差 sha2 1.5 / 0.06、kern 2.2 / 0.12、regex_lite 3.0 / 0.35。LLVM 侧绝对值也和 h31 差很多，绝对秒数不能跨次比。
编 mliruno 自身 m16（12-16 00:00，f65c7e85a，空目标目录冷编整个 rustc 后端，-Zthreads=18，同事编译降到能效核）：墙钟 **4 分 06 秒**，CPU 1230 s，内存峰值 26 GB；其中 release mlirformat **2 分 09 秒**、mlirpass 41 s、后端本体（含单态化与链接）1 分 52 秒。此前 release mlirformat 33 分（1f674eed5）/ 47 分是同事满载、未降级时测的，条件不同，倍数只作参考；之后落地的有 sdm（a9691b064）、J23 试点、X47–49。

现状 h31（统筹 12-14 21:50，HEAD c217e42ca，aarch64 release，21 个 crate 内核 + 36 个 k_ops，交替 5 轮取最小；57 项校验和全同 LLVM）：几何平均 **0.978×**（h30 同口径 1.038×；此前报的 h30 0.912 是取中位数，作废，一律取最小）。**超 1.1×（10 项）**：regex 1.57、json 1.36、map 1.22、op_sdiv_const 1.19、sha1 1.19、deflate 1.17、op_sum_u8 1.16、hex 1.14、sort 1.13、ryu 1.11。1.0–1.1×：libm 1.07、rand 1.06、op_struct_aos 1.06、op_mulhi64 1.06、op_stride_load 1.06、b64 1.06、op_bsearch 1.05、sip 1.05、op_dyn_calls 1.05、crc32 1.04、op_udiv_const 1.03、op_switch_table 1.01、adler32 1.01、itoa 1.01、op_fmul_div 1.01、op_bswap 1.00、fnv 1.00、xxh64 1.00、op_fconv 1.00、op_f32ops 1.00。≤1.0×：op_calls 1.00、sea 1.00、op_div32_const 1.00、op_fcmp 1.00、op_mul32 0.99、op_matmul4 0.99、op_mul128 0.99、op_mul64 0.99、op_memcpy_big 0.99、op_saturate 0.99、op_switch_dense 0.98、op_add64 0.98、op_memset 0.98、op_bitcount 0.97、op_rotate32 0.97、op_rotate 0.97、sha256 0.96、sha512 0.96、op_fadd 0.95、op_shift_var 0.93、xxh3 0.92、op_bounds 0.87、op_sext_zext 0.84、op_branchy 0.68、op_minmax 0.53、op_memcpy_small 0.36、op_udiv_var 0.36。注意单项轮间抖动大（regex mliruno 五轮 65–84 ms），判断改动以成对 A/B 为准：h30→h31 同机成对 8 轮 mliruno 自比 0.963，sha1 0.72、hex 0.81、json 0.81、deflate 0.97、regex 0.98。历史：h17（12-14 07:06）1.36×。
编译时间 h31（同一轮，cargo 并行 + -Zthreads；release 口径同 h2b）：release 整个 kern **20.5 s / LLVM 19.6 s（1.05×）**（h2b 15.5 / 11.9）；dev（-j1）50.8 s / 29.9 s（1.70×）。单 crate（mliruno / LLVM，秒）release：regex_lite 19.6 / 1.1、miniz_oxide 10.5 / 0.7、memchr 2.3 / 0.4、typenum 2.3 / 0.5、base64 2.0 / 0.2、hashbrown 1.9 / 0.3，serde_json 1.8 / 3.5、libm 1.7 / 3.0 反而更快；dev：regex_lite 11.3 / 0.4、miniz_oxide 4.1 / 0.3、kern 3.0 / 0.2、sha2 2.3 / 0.1、serde_json 2.3 / 0.5。总耗时被 regex_lite、miniz_oxide 两个长尾决定。产物体积 release 1.15 MB / 0.93 MB。

**方法**（每个内核）：`objdump -d` 对比 mliruno 与 LLVM 产物里该内核的热循环（bench 入口按 `k_*` feature 选），数指令、看缺了什么
（没内联、没展开 / 向量化、i128 乘法没用 umulh、溢出检查没消掉、多余的栈往返 / 复制、边界检查没消、调用约定差、选指令差）；
把缺的优化做成普通 pass / 选指令规则 / 寄存器分配改进。各会话只编译 + objdump 对比（用户「只有统筹跑测试」的规矩照旧，hook 拦 bench），改好提交后报统筹，倍数由统筹交替 5 轮测。
每项把"原因 → 修法 → 前后倍数"记回本节。

**分工**（按内核；做完自己的找统筹要下一个）：

| 会话 | 内核（12-14 07:10 统筹重派；e7、42 已不在） |
|---|---|
| jw238-43 [1d8e41]（中端） | xxh3（accumulate_512 最内层 2 圈没完全展开）→ regex → hex → json → sort；已交 matmul4、stride_load、div32_const、bswap/mulhi64/mul128/sext_zext 读合并 |
| jw238-1f [f201c8]（中端 / 前端） | map（中端部分）→ ryu → sip → libm → itoa；已交 sdiv 除常数、bsearch 选择化、运行时展开、mul32、switch_table、gep 标志、协程聚合 |
| jw238-5b [c05196]（选指令） | saturate → map 的 dup / 移位操作数 → 标志复用（ryu）→ adler32 → op_bounds → sha1；已交 bitcount、fconv |
| 12.11 x86 [3fe3bb]（73，后端 / 寄存器分配 / 展开） | 12.22 展开收尾 → map 循环内向量溢出 → 拷贝合并（ryu 91 条 add #0）→ 编译速度（regex_lite 177×） |
- 43（sha1 / sha256 / sha512 / b64）静态对比 objdump（基线 22:37 产物）：
  - sha1 `Sha1State::process` 1401 条 vs LLVM 1016；sha256 `compress256` 2824 行 vs LLVM 约 2000。
  - 原因 1：i32 旋转选成 `lsl x,#32` + `extr x` 两条（sha1 224、sha256 385 条多余 lsl）→ 修法：32 位 `extr w` / `rorv w` 一条（cc4c9e151）。
  - 原因 2：sha256 热循环 15 次 `memcpy@plt`（`[u32; 4]` 按值传参的 16 字节复制）→ 修法：常量长度 ≤64、8 的倍数的 memcpy / memmove 用 64 位读写就地展开（cc4c9e151）。
  - 原因 3：b64 encode 逐字节边界检查没消（57 个 brk，LLVM 4）：切片 `out[i..i + 32]` 的长度 `(i + 32) - i` 没折成常量 → 修法：instcombine `(x + y) - x → y`（f7a77f1af）；`i > i + 32` 的检查还要 nuw / 约束消除，待看 IR。
  - 原因 4（未改，待统筹定）：sha256 的 `soft::schedule`（约 110 条）超过后端 `INLINE_LIMIT = 50`，热循环里 12 次调用；LLVM 内联。建议提到 150 左右或认 `inlinehint`，牵涉全部内核的编译时间与体积。
  - 原因 5：sha1 每块的取数据：16 字的清零循环 + 逐字节 `ldrb` 拼大端字（各带边界检查）没展开、没合成 `ldr` + `rev`。修法（部分）：
    读合并——instcombine 把 or 树里相邻字节的 `zext(load i8) << 8j` 换成一次宽读、大端再 `bswap`（eb26debb5）；
    约束消除认 `add` / `shl` / `mul` 的上界事实 v ≤ 线性式，由 i < 16 推出 4i + 3 < 64（a9cecd5f6），边界检查消掉后读合并才生效。
    出口只比指针（chunks_exact + enumerate）所以没有 i < 16 → llvm-indvars 加 LFTR，指针出口换成同步计数器比较（9f3c9dbd6，设计同 42，42 已复核）。
    待续：16 次常量循环为何没展开（可用 73 的 MLIRUNO_DUMP_DIR 逐 pass 看，由统筹跑）。
  - 原因 4 进展：统筹同意 INLINE_LIMIT 150 + 认 `#[inline]`（×2）/ `#[inline(always)]`（不受限），补丁已备好，等 73 修内联放大后选指令留下 `unrealized_conversion_cast` 再提交。
- 5b（rand、hex、crc32、adler32 + 42 转来的浮点常量池 / switch）静态对比 objdump（基线 22:37 产物）：
  - rand `kern::rand` 540 字节 vs LLVM 252。原因 1：u64×u64→u128（fastrand wyrand）出 `mul` + `umulh` + 两条乘零寄存器的 `madd` 交叉积 →
    修法：i128 乘法里高半已知为 0（zext 自 ≤64 位、高半为 0 的常量）的不出交叉积（04278c5a7）。原因 2：`u128 >> 64` 走了变量移位
    （每轮 lsl / lsr / csel / and）：rustc 给移位量套的 `and 64, 127` LLVM 的 IRBuilder 当场折，我们 InstCombine 只折 ≤64 位 → 修法：补两个 i128 常量的折叠（04278c5a7）。
    待做（次要）：常量 999 物化两遍、u32×u32 没用 `umull`、`sxtw` + `ubfx` 成对。
  - 浮点常量池（42 查出 cos 92 条 movk）：新 pass `llvm-float-const-pool`，aarch64 上 0 与 `fmov #imm` 之外、x86 上 0 之外的 f32 / f64 常量进每函数一个 `private constant` 的 i64 池，
    `addressof` + `gep` + `load`（同块共用 addressof，选指令后 adrp + add + ldr [基址, #偏移]）；后端在模块层一组里跑（a9cecd5f6，混在 43 的提交里）。
  - switch（42 查出 inflate 312 cmp / 141 b.eq vs LLVM 156）：case 多于 3 个的非 i128 switch 按值二分（4fa9c6d67）。动态比较数 n/2 → log2 n + 3，静态条数不降；
    跳转表（分支表 adr + add + br，br 带后继、adr 认块偏移）等用户确认设计后做。

- 42（xxh3 ①②、regex、hex、卡死；统筹派）：
  - xxh3 ①：llvm-sroa 认固定长度向量（读写大小走 alias::size_of，LlvmLayout 补向量；分区有整向量读写就取该向量类型），
    u64x2 累加器能提升成 SSA 向量（21c15b8d3）。②：rustc 后端 neon_vector 放开 i64 / f64 的 128 位（04cf39ea1）。
    ③ NEON 选指令（ushll / umull / umlal / uzp / ext）与加宽 simd_cast 由 e7 做（9c399dae8）。
  - regex `epsilon_closure`（e7 查：前置块 13 个 cmp+cset 全溢出）：llvm-licm 不外提给循环内分支 / 随循环变的 select 用的比较（e85154b4e）；
    外提的同址读两份没合并 → licm 挪到 gvn 前（1f，7c428867d）。
  - regex_lite dev 卡死（采样九成多在 loops.rs:150）：loops() 只走各循环自己的块，加循环嵌套树 nest()，remat 沿嵌套树找；
    licm 插前置块一轮插完（47fb4462b）。
  - hex（5b 读反汇编）：①解码 Result 的 4 字节槽 i32 / i8 混合读写 + 部分 memcpy → llvm-sroa 整数加宽（同 LLVM，6837840cd）；
    3 字节槽之间的 memcpy 链已消失（12-14 5b 复查：hexrt 选指令前无 memcpy / memmove，CPYFWD2 / SROA16 开关与否相同）。②"两次的常量循环"实为 Result 判别值（前驱传 0 / -1，合流块
    add / icmp / select 后 switch）→ 跳转线程认 switch 型后继（thread_switch，含 ptrtoint null；同处修好 43 的 sha1 取数据循环出口，ad592466e）。
  - 中端 SwitchToLookupTable：`llvm-switch-to-table`（f02a9abb6；1f 接进管线 bc93ade93）。循环展开门限放宽为直接 200 / 试展开 ≤600（42 定数，43 改，87a505239）。

#### 12.18.1 pass 太多，折叠合并（用户 2026-12-13："pass有点多了，考虑折叠合并几个pass"）

现状（`exts/rustc_codegen_mliruno/src/target.rs:177`）：中端 26 个 pass 平铺在顶层——SROA ×3、Mem2Reg ×3、InstCombine ×9、GVN ×2、Inline、ConstantCopyElim、
TailCallElim、IndVarSimplify、ConstraintElimination、LoopUnroll、LoopHoist、CSE、DivByConstant、RematerializeConstants，之后选指令、调度、寄存器分配。
每个顶层 pass 都对整个模块逐函数 lend → 跑 → unlend 一遍；采样显示 unlend / absorb 占编译时间约九成（12.19），pass 越多这笔越大。

要做（先 1 后 2，每步统筹量编译时间与产物速度，**产物不许变慢**）：
1. **按函数成组**：用 `PassManager::nest("llvm.func", ..)`，把相邻的函数级 pass 收成一组，每个函数只借出一次、组内依次跑完再归还；
   只有真正跨函数的（Inline；选指令里改签名 / 全局量的部分）留在模块级。目标：顶层只剩 ≤ 4 段（前段函数组 → Inline → 后段函数组 → 选指令 + 调度 + 寄存器分配的函数组）。
2. **合并内容重复的 pass**：SROA 与 Mem2Reg 合成一个（拆聚合后直接提升，同 LLVM SROA）；InstCombine 不再夹在每个 pass 之间——
   各 pass 自己的局部化简走同一个 Rewriter 驱动，组尾统一跑一次 InstCombine；GVN 之后的 CSE 去掉（GVN 已覆盖）；RematerializeConstants 并进选指令前的那一组。
   每合并一处，量产物速度，变慢就不合。
分工：jw238-1f（与 unlend / absorb 热点同属编译速度，一起做）。

现状（2026-12-14，jw238-1f）：
- **定位手段**：`MLIRUNO_TIME_PASSES=1` 时 PassManager 每个 pass 跑完往 stderr 打一行 `MLIRUNO_TIME\t<pass>\t<µs>\t<op 数>\t<函数名>`
  （按函数的 pass 每个函数一行，3adfac265 / 2a2fdeb85）。h31 的 regex_lite / miniz_oxide 长尾按它量：时间八成在 instcombine，
  且集中在少数大函数（regex Parser::parse_inner 8642 op 一次 2 s）。之前"unlend / absorb 占九成"在这份数据里已不成立。
- **已修**：simplify_cfg 的线程化规则一上来就调 loop_header（每次从入口走一遍、建 HashSet），大函数上平方级；改成先做便宜的检查
  （1db195a65，纯判断换序，产物逐字节不变）。regex_lite 按 pass 累加 12.1 s → 4.5 s（instcombine 9.4 → 1.9），miniz_oxide 4.1 → 2.0 s。
  剩下没有集中的热点（instcombine 1.9 s、mem2reg 0.57 s、inline 0.37 s）。
- **环境变量读取**：试验开关改成建 pass / 登记规则时读一次存进结构体字段（不用 static）：instcombine a3b2ebde7、sroa d4a2c6c27、
  mem2reg + jump_threading bbbf63d1e、loop_rotate + indvars 0e65fb4cb、licm + div_const + memory 2057f91d0，产物不变。
  还剩 gvn / emit / aarch64_post_ra / aarch64_ext_elim / select/* / constraint_elim（工作区有同事未提交的改动或开关待定论），
  cf.rs 的 DEVIRT、loop_vectorize 的 ICEXT 等开关定论后一并改。
- 接着又修了三处（都是纯换序 / 等价改写，产物逐字节不变）：simplify_cfg 的 speculable_arm 建 CFG 前先排掉必败的臂（88ebec59f）；
  mem2reg 的 prune 只看加了参数的块的前驱（d3aa5b901）；重写驱动的支配关系缓存 DomMemo（behaviors/rewrite，canonicalize 每处改 IR
  后作废；规则用 `rw.dom_memo()`），loop_header 按支配树算（411eee13f，speculable_arm 7106a76d5）。regex_lite release 按 pass 累加：
  instcombine 9.4 s → 约 1.4 s，mem2reg 0.85 → 约 0.48 s；剩下没有单个大头（区域化简的活跃性不动点约占 instcombine 三成）。
- 上面 1、2（按函数成组、合并 pass）还没做：现在长尾在单个 pass 内部的算法上，先修算法；成组 / 合并等全量墙钟数据再定。

#### 12.17.4-1′ 选指令改为"基于行为的机器方言 transform"（用户 2026-12-13 定，取代 12.17.4-1 的做法）

用户原话："isel 本质上也是个 pass，相当于机器方言上的 transform，还是要基于 behavior 才能复用和通用"。

现状（12-13 统筹统计）：`conversions/isel` 2464 行（`IselTarget` / `Isel` / `FIsel` + `Rule<T: IselTarget>`）、`llvm_to_x86` 2950、`llvm_to_aarch64` 3359、`llvm_to_riscv` 6790、
`arith_to_riscv` 2432（与 `llvm_to_riscv` 的 int / float / wide / ctrl 又各写一份）。每个"源方言 × 目标"一套规则，源 op 的语义散在各目标里，换源方言（arith 直降）就再抄一遍。

做法（按 [`behaviors`] 的规矩："行为是 Rust trait、按具体 op 结构体实现、注册表由用它的 pass 保存"）：
1. **行为 `Select`**（`behaviors/select/{mod.rs, llvm.rs, arith.rs, ..}`）：源 op 的"这个 op 用哪些机器原语表达"，按具体 op 结构体实现一次，对目标泛型：
   `fn select<T: Isel>(&self, op: OpId, cx: &mut SelectCx<'_, '_, T>) -> bool`。`llvm.add` 与 `arith.addi` 都实现成 `cx.t.add(..)`，i128 拆分、饱和、漏斗移位、
   位计数、浮点 zero/poison 等与目标无关的展开都写在这里，一次。
2. **目标只实现机器原语**（现 `Isel` / `FIsel` 的那组方法：取值、常量物化、整数 / 浮点运算、移位、比较 + 条件码、条件选择、取存、调库函数、专门指令钩子），
   放在各目标目录（`x86`、`aarch64`、`riscv`）里，不再写按源 op 的规则。目标独有的专门指令（x86 lock、aarch64 outline atomics、riscv 软浮点）也是原语或原语的钩子。
3. **一个泛型 pass**：`InstructionSelect<T: Isel>`（位置：机器层 transform），遍历函数体，查 `SelectTable`（pass 保存，外部可登记）调行为；
   `LlvmToX86` / `LlvmToAarch64` / `LlvmToRiscv` / `ArithToRiscv` 退化为它的实例化（名字可保留为别名），不再各有规则表。
4. 选指令只做逐个翻译；窥孔、合并、调度、寄存器分配等优化是机器方言上的其它 transform（同 12-13 已定）。
迁移：先 int（llvm + arith 一起）→ float → mem / ctrl / call → intr / wide / atomic；每步旧规则删掉（顶替，不并存），**产物不许变慢、指令序列不变或更好**（统筹量）。
预计：五个目录合计 ~18000 行 → 明显下降（以 `arith_to_riscv` 整体消失、三目标的按 op 规则收进 `behaviors/select` 为主）。
分工：jw238-5b（原 isel 公共层负责人）；12.19 的产物速度内核照做，二者交替，产物速度优先。

**12.19 原因记录（统筹汇总，12-13 晚）**：
- xxh3 28×：core::arch NEON 内建被标量化（42 查明）→ e7：rustc 后端 SIMD 值表示 + aarch64 NEON 选指令。
- libm 1.65×：f64 常量 mov+3×movk+fmov 共 5 条，LLVM 常量池 adrp+ldr（cos 350 vs 214 条）→ 5b：浮点 / 宽常量进 .rodata 常量池。
- deflate 1.36×：① 稠密 switch 降成线性比较链（decompress 312 cmp vs 156）→ 5b：跳转表 / 二分；
  ② 窄整数扩展没消（decompress +124 ubfx +64 sxtw；compress_inner +71 ubfx +34 sxtw +29 sxth）→ 73：机器层 peephole / 已知位；
  ③ ldr/str 498 vs ~353，疑溢出 → 73：寄存器分配。
- 中端：SwitchToLookupTable（同 LLVM SimplifyCFG；atan2 象限、hex 字符分类）→ 42。
- regex 1.41×（43，12-14 晚查，h30 数据 regex2）：epsilon_closure 1056M vs 669M、search 425 vs 367M。① 热循环里的不变量（set / slots 的
  指针、长度、步长）已被 LICM 提到前置块，但分配器全溢到栈上、每圈重读重写（`ldr [sp,#..]` / `str x26,[sp,#0x40]`）→ 分配器（73，等用户定方向）；
  ② 中端剩余：`stack.len`（arg1[16]）、`set.len`（[0x30]）每圈写回后下一圈又从内存读，LLVM GVN 把它变成头参数、只写不读。循环头 24 个前驱
  中 21 个是 cond_br、没有一个直接写它（写在支配它们的块里），现有 phi_load_up 只沿单前驱链找、只在 br 边补读，扩展成"读在 H 里 + br 边全补读"
  试过（HDRLOAD）不生效且别处变大，已撤——需要按内存 SSA 的读转发 / PRE（大件，待排）；③ 剩下 1 次变长 copy_from_slice 同 LLVM 也调 memcpy。
  已交：swap 的 96 字节三次 memcpy → SROA16 + COPYQ（ed2cf2e0c，待 A/B）。
  读转发第一步 PROMOTE（33cfb56fc，LICM 里循环同址读换 SSA 值、写保留，剪枝 SSA）：epsilon_closure 循环内 len 读 10 → 6，静态混合，待 A/B。
- sha1 1.19×（43 汇总，h31）：process 静态 1069 vs LLVM 1018。Ch 的形状 d ^ (b & (c ^ d)) 多 40 条 eor、少 20 bic / 10 orr → 1f CHSEL；
  Maj 多 20 条 and → 1f XORFACT；11 对 orr lo, hi, lsl #32 + lsr #32 → 1f TRUNCPAIR；读消息块 16 ldr w vs 8 ldp → 5b PREPAIR / LDPW / LDPCOPY。
  全开后 1023 vs 1018，bic / orr / eor / and 与 LLVM 完全相同，只差 ldr +2 / ldp −1 / lsr +1；中端无剩余，余下（若仍 > 1.1）在调度 / 分配
  （开头存 6 对 callee-saved vs LLVM 4 对）。
- op_sdiv_const 1.19×（43，h31；成对没变）：每元素 x / 7、x % 3，我们 2 smulh + 1 msub（乘法器三次），LLVM 把 q·3 写成 add x, x, x, lsl #1
  只两次 smulh；另 LLVM 每圈 8 元素、累加走向量。→ REMSHL（9b28b82cc）：余数 q·(2^k ± 1) 写成 (q << k) ± q，msub 20 → 0，待 A/B。
- 12-13 23:5x e7 额度用完暂停：xxh3 ①SROA 认向量（sroa.rs 197/282/287/369 of_xlen 对向量返回 None；加 type_size、Kind::Vec、分区取向量类型、bitcast、LlvmLayout::scalar 补向量）→ ②u64x2 走 NEON（须在①后，否则慢 3.6×）→ ③aarch64 umull/umlal、ext、uzp 转 42；e7 的 regex / json / ryu 暂空缺。

**12.17.4-1′ 用户确认（2026-12-14）**：5b 的 Select 草案通过，唯一改动——**不要 `SelectCx` 之类的上下文类型**。
`Select::select` 直接拿目标的发射器（各目标现有的 `Emit`，已持有 `Rewriter` 与插入点，`Isel` 就实现在它上面）：`fn select<T: Isel>(&self, op: OpId, t: &mut T) -> bool`，不另造上下文结构。
取值 / 发指令 / 替换删除用 `Isel` 已有的方法；"只看低位""比较与分支融合""switch 用比较还是跳转表"等公共决策写成 `Isel` / `IselTarget` 的默认方法或 `behaviors/select/mod.rs` 里的私有辅助函数。
其余照草案：静态类型列表表、目标原语沿用 Isel / FIsel（Flags 关联类型、XLEN 常量）、泛型 InstructionSelect pass、迁移顺序 int → float → intr / rotate → ctrl → wide，每步删旧规则、产物不变。

**12.17.4-1′ 进展（5b，12-14）**：llvm 方言部分迁完，`conversions/isel/` 删除。行为在 `behaviors/select/`：`Select<'a>`（`fn select<E: Isel>(&self, op, e: &mut E) -> bool`）+ `SelectRule<T, O>`（静态类型列表登记），机器原语 `Isel` / `FIsel` / `IselTarget` 也在这里，目标在各自 `emit.rs` 的 `Emit` 上实现。
每个 op 只有一个 `Select`：i128 先试 `wide.rs` 的同名函数，浮点结果的 select / 常量 / zero 在同一实现里转 `fselect` / `fconst` / `fzero`（原来是同根多条规则先后试）。
新原语 `Isel::replace` / `replace_many` / `LOOSE` / `jump` / `cond_jump` / `cmp_at`（原 `IselTarget` 静态钩子 + `Cast` 直接调用）。提交：9f351a408 int、134eb44e2 float、1b5cfbc30 intr + rotate、76d34076c ctrl、6d4b1ec39 wide、312b5a5db 删转出层；产物应不变（统筹回归）。
待做：arith 直降（`arith_to_riscv`）与 riscv 并入（需 `Flags` 关联类型、`XLEN`）；泛型 `InstructionSelect<T>` pass 替换三个 `LlvmTo*` 的规则表；访存 / 调用 / 原子仍在各目标。

**Select 迁移第 4–6 步进展（5b，12-15；每步只过 cargo check，产物应逐字节不变，交统筹对拍）**：
- 第 4 步：`IntForm`（`Full` / `Word`）取代 aarch64 `X64` / `W32` 与 riscv `RvWidth`（bfbfd786a）。
- 第 5 步（访存 / 调用 / 原子提公共骨架，`behaviors/select/mem.rs`）：5a GEP 下标折叠（7add385c5）；5b load / store（e40b1f55f，
  `Isel::{mem_kind, addr, addr_imm, load, store, mem_fence}`，删 `load64` / `store64` / `load_n` / `store_n`）；5c addressof（354d32a00）；
  5e fence / atomicrmw / cmpxchg 外壳（5cde22167）；5d-1 `landing_info` / `field0_source`（973ad6310）。
  **Return / Call / Invoke / Resume / Unreachable / Trap 不公共化**：aarch64 的这几条依赖 `Abi` 类型参数（AAPCS64 / Darwin 决定返回值扩展与调用约定），
  公共 Select 经 `Isel`（`Emit`）看不到它；要么给 `Emit` 加类型参数（上百处），要么把 `Abi` 改成运行时值（违反静态派发），都远大于十几行外壳的收益。
  真正重复的部分（落地标记、结构体第 0 个字段）已由 5d-1 收掉。
- 第 6 步（`arith_to_riscv` 并入 `InstructionSelect`）：6a 驱动合一（19a649516）；6b 浮点（eb4c86d5e）、比较 / 选择 / 条件跳转（behavior
  `IntCompare` / `CondBranch` / `Choose`，15d2149ff、a0fcf0d15）、位宽转换 / 常量（0c713beca）；6c cf.br / switch（afee5327b）。
  剩 6d / 6e：arith 专有的规则（min / max / 取整除法、带溢出位、sizeof、cmpf / fmin / fmax、RV32 i64、memref）原样挪进 `llvm_to_riscv`，删目录。

**12.19 内核修正（5b，12-14；只过 cargo check，待统筹量）**：crc32 走 `llvm.aarch64.crc32*` 内建 + `crc32{b,h,w,x}` 指令（24c3736f4；bench 两边都跑查表 baseline，对它无效）；
adler32 `mul` 只有一个 `add` / `sub` 使用者时合成 `madd` / `msub`（4ef2918d6）；hex `select(icmp ..)` 直接 cmp + csel，不再 cset + cmp + csel（87fb0575f）；
rand / adler `trunc` 只被只看低位的使用者用时不补 sxtw、zext 算作只看低位的使用者（8f8aeccfb，91bae4d1b 修零扩展取数的边界）。
hex 剩余差距在中端（解码迭代器 `[u8; 2]` 临时留在栈上、常量计数的两次循环没展开折叠）→ 42。

**12.19 测量 h2b（统筹，12-14 00:28；后端 HEAD ba2322b98；aarch64 release，交替 5 轮取最小）**：21 项校验和全与 LLVM 一致；几何平均 **1.86×**（c7c83e92d 为 2.12×）。
xxh3 28.99、map 6.45、crc32 2.63、regex 2.57、hex 2.39、b64 1.92、json 1.79、rand 1.69、adler32 1.68、sha1 1.60、ryu 1.43、libm 1.38、itoa 1.38、deflate 1.36、sha512 1.25、sha256 1.23、sip 1.15、sort 1.15、sea 1.11、fnv 1.10、xxh64 1.04。
编译（release，cargo 并行 + -Zthreads）：kern 15.5 s / LLVM 11.9 s；regex_lite 1.2 s（c7c83e92d 为 24.2）、serde_json 0.7（20.5）、kern crate 0.7（18.0）。exe 1,587,664 / 862,784（不分节，61ee1bd29 已修待量）。
dev：regex_lite 卡死（RematerializeConstants → loops() 平方，转 42）；dev 档数字缺。

#### 12.17.4-1″ 算子功能的归属（用户 2026-12-14）

"单独算子功能就放到算子身上，一类算子的功能就提成 behavior"：
- 只属于某一个 op 的处理（选指令的特例、fold、规范化、校验之外的语义）写成该 op 结构体上的方法，impl 放在 op 旁；
- 多个 op 共有的语义（整数二元运算、比较、扩展 / 截断、访存、调用……）才抽成 `behaviors/` 下的 trait，由那一类 op 实现；
- 不在 behavior 或公共表里为单个 op 写分支（集中式大 match 即为违反）。Select 迁移、向量化的 VecOp、机器层窥孔都按此检查。

#### 12.20.1 32 位值的寄存器约定（用户 2026-12-14："学 LLVM"）

aarch64（及 riscv64、x86-64 同理）上 i32 及更窄的值照 LLVM：放在 W 寄存器（x86 为 32 位寄存器），**高位不定义**，不再约定"按符号扩展存放"。
真正需要 64 位值时才显式扩展（sxtw / uxtw / ubfx，或用带扩展的寻址 / 运算形式 `[x, w, sxtw]`、`add x, x, w, sxtw`）；32 位运算一律用 W 形式（aarch64 写 W 自动清高位，扩展可省时由已知位消掉）。
影响：选指令（各 Isel 的 i32 规则、比较、寻址、调用约定里的参数 / 返回值）与寄存器分配 / ext-elim（已知位）。分工：5b = 选指令侧，73 = ext-elim / 寄存器分配侧，riscv 的 `*w` 指令一并照此（riscv64 LLVM 实际约定 i32 为符号扩展，riscv 保持 LLVM 的做法，不照搬 aarch64）。产物逐项对 LLVM 的反汇编。

进展（5b，2026-12-14）：选指令侧 aarch64 已翻转（d1d610e34；准备 cb0a8ecbe、d467d1626、6dea2d913、b583314b4）。
- 开关：`Isel::ANYEXT`（缺省 false，x86 / riscv 仍为旧约定）；aarch64 只在 `llvm_to_aarch64/emit.rs` 的常量 `ANYEXT` 一处。W 形式由 `Isel::set_w32` 打开，整数原语（加减乘、按位、移位、除余、比较、csel / cset、常量）随之出 32 位指令。
- 显式扩展的地方：比 32 位窄的比较、sdiv / srem / ashr 先 sxt，lshr / udiv / urem 先 uxt；`sext` / `zext` 出 sbfm / ubfm（零扩展取数、`ldrs*` 来的不出）；`trunc` 不出指令。
- 带扩展的形式：`add` / `sub` / gep 遇到扩展来的操作数用 `add x, x, w, sxtw{ #n}`；寄存器偏移访存用 `[x, w, sxtw|uxtw]`。
- 取数：窄整数用 ldrb / ldrh / ldr w，只被 `sext` 用到时用 ldrs*。调用：入口参数、调用结果、asm 输出不补扩展（`i1` 仍 and #1）；Apple arm64 的 `zeroext` / `signext` 扩展到 32 位。
- 已知位 / 所需位与多余扩展的消除在 73 的 behaviors/bits + aarch64-ext-elim（c8d8dc468）；llvm 层不实现 Bits。
- aarch64 旧约定分支与 `low_bits_only` / `users_ok` 已删（5b，e5e0f8c64）；`ANYEXT` 现为公共 trait `HighBits` 的关联常量（aarch64 AnyExt，riscv / x86 SignExt），是机制本身。
- x86 的 32 位形式（5b，12-15 统筹批设计）：x86 换 AnyExt（同 LLVM：i8 / i16 / i32 高位不定义，算术统一 32 位形式）；三步：① Emit 加 Word 视图与 32 位指令选择（仍 SignExt，产物不变）→ ② 翻转 HighBits 为 AnyExt（产物变，按 kern x86 反汇编对 LLVM 判断；前提 73 确认 x86 ext-elim 认 32 位运算 / movzx 结果高位为 0）→ ③ 清 SignExt 旧分支。riscv 保持 SignExt（同 LLVM）。

#### 12.8.2 分工调整（2026-12-14 02:05，42、e7 会话结束，剩 4 个）

| 会话 | 接手 |
|---|---|
| jw238-43 | 原 42：中端（sroa / instcombine / gvn / licm / 内联）+ 12.20 向量化（llvm-loop-vectorize、llvm-slp-vectorize：matmul4 的 SLP、struct_aos 窄道运算 umlal） |
| jw238-5b | 原 e7 的向量 / NEON / SSE2 选指令（vector_op 回答、短向量运算、x86 道宽不同的整数⇄浮点）+ 自己的 Select 迁移（riscv 并入、泛型 InstructionSelect）+ 12.20.1 选指令侧收尾 |
| 12.11 x86（73） | 机器层（ext-elim 允许 X 读 W 值、cse / licm / post-ra）、寄存器分配、尾调用、rustc 后端 SIGBUS |
| jw238-1f | rustc 前端（exts/rustc_codegen_mliruno：crate 单测编不过的前端项）+ 原 e7 的 12.17.1 访存事实与 verify 余项 + gpu / transform 方言单测 |
统筹 011c98：只跑测试 / bench、归因、派活；各会话只 cargo check。

#### 12.20.2 riscv 按 XLEN 分开实现：RV<Rv32> / RV<Rv64>（用户 2026-12-14）

用户："差距大的话考虑用结构体泛型 RV<> 来进行分别实现，公共内容用 RV<_>"，"就这样，推进"。
- 现状：llvm_to_riscv 有 30 处运行时 `xlen == RV32` 分支（11 个文件），Emit 存的是运行时的 xlen。
- 做法：差异部分（存取宽度、常量物化、`*w`、调用约定里 RV32 的 f64 / i64 成对传递、双倍宽拆分、libcall 后缀 di / ti、double 与整数寄存器之间的搬运、原子 / 内建的零散几处）放进一个 trait，由 `RV<Rv32>`、`RV<Rv64>` 各自实现；公共部分在 `impl<X: Xlen> RV<X>`；Emit 不再存运行时的 xlen，运行时分支全部删掉；arith_to_riscv、riscv-regalloc 照此处理。
- 负责：5b；每步都要编得过、产物逐字节不变，统筹每步跑 RV64 和 RV32 的端到端对拍。
- 用户补充："包括后面会有类似 is_32 这种类似的 bool，我建议都内化到这种范型结构体里面"。凡是目标 / 变体差异的 bool 开关或运行时比较（is_32、`xlen == RV32`、x86 的 16 / 32 / 64 位模式、aarch64 Emit 的 `w32` 一类），一律改成类型参数，差异方法由各具体类型实现；新代码不得再加。

#### 12.20 自动向量化 + 小算子（用户 2026-12-14："这几个差距都出来了"）

小算子（bench `-F k_ops`，36 项，kern/src/ops.rs；h2b 后端初测，校验全一致）：32 位乘 84×、字节反转 84×、64 位加求和 57×、128 位乘取高 35×、浮点转换 37×、32 位除常量 26×、扩展 24×、64 位乘 24×、除常量 13×、浮点加 10×；switch / 分支 1.2–1.6×，大块拷贝 / 填充 ≈1×。
两个主因：
1. **没有循环向量化**：LLVM 把逐元素 / 归约循环向量化成 NEON（128 位）。mliruno 无此 pass。
   做法（照 LLVM LoopVectorize 的最小子集，llvm 方言上的中端 pass `llvm-loop-vectorize`）：内层单块 / 可合并成单块的计数循环；逐元素运算与可交换归约（add / mul / and / or / xor / min / max，整数；浮点仅在 fast-math 标志允许时）；连续访存（步长 1，含 chunks_exact + from_le_bytes 合成的宽读）；向量宽 128 位 ÷ 元素宽、交错 2 份；剩余部分走原标量循环；需要别名层证明读写不重叠（12.17.2 FuncAlias）。代价：目标给"向量宽度 / 是否有该向量指令"的查询（Isel 原语），没有就不向量化。
   选指令：aarch64 NEON（e7 已有 128 位向量后端与 umull / ext / uzp）、x86 SSE2；向量归约收尾（addv / uaddlv 等）。
2. **简单闭包没内联**：`chunks_exact(8).map(|c| from_le_bytes(..))` 的闭包每元素调用一次（h2b 内联门限 50）；h3 的 681c76a4e（150）+ 796f5072c（代价模型）应覆盖，统筹量后确认，不够再改代价模型。
分工：42 = llvm-loop-vectorize（中端，与别名层配合）；e7 = 向量 op 的 aarch64 / x86 选指令与向量归约收尾；73 = 闭包内联（代价模型若不够）；43 = 小算子里的标量项（32 位乘、字节反转、扩展、除常量、浮点转换，逐个看反汇编）。统筹：每轮跑小算子并逐项分派。

**llvm-loop-vectorize 设计**（42 起草，e7 对齐选指令接口，用户 2026-12-14 定；第 2、3 点用户原话"学习 LLVM"）：
- 按函数跑，放在 indvars / constraint-elim 之后、llvm-loop-unroll 之前（管线归 1f）。不原地改循环：前置块后新建"次数检查 → 向量循环 → 收尾"，
  原循环原样留作余数（标量尾）循环；不合法就什么都不建。
- 认的循环（v1）：最内层、有前置块、单回边单出口；次数在前置块算得出（整数计数 IV，或指针 IV 走到循环不变的 end——chunks_exact）；
  循环里无别的分支（不做 if-conversion）、无调用 / volatile / 原子；每个块参数能归类成归纳变量（整数步长常量 / 指针步长 = 元素字节）
  或归约（唯一的循环内更新：add / mul / and / or / xor / smin / smax / umin / umax，含 icmp + select 形式），归类不了就放弃。
- 访存：连续读（地址 = 指针 IV 或 base + IV·元素宽；LoadCombine 合出的宽读也算）、循环不变读（铺满）；连续写。写与其余读写用别名层
  FuncAlias 证明整个迭代范围不重叠，v1 证不出就放弃（v2 加运行时检查）。
- VF = 128 / 循环里最宽的道宽（同 LLVM 默认），窄的值用短向量（只做读写与 zext / sext / trunc，选指令放 q 低半）；交错 IC = 2。
  归约：向量累加器初值 = 单位元向量（第 0 道放原初值），收尾 `llvm.intr.vector.reduce.*`；余数循环从 IV = start + n_vec·step、累加器 = 归约值接着跑。
- 没有向量指令时（i64 mul、u128 乘法高半）照 LLVM 只交错不向量化：VF = 1、多个标量累加器。
- 浮点照 LLVM 的有序归约（rustc 不给 reassoc）：读 / 转换 / 逐元素运算走向量，累加在收尾逐道 extractelement 按原序 fadd，不重排。
- 目标查询（e7 写，behaviors/select）：`IselTarget::VECTOR_BITS`（aarch64 / x86 128，riscv 0）+ `fn vector_op(VecOp, 道宽, 浮点) -> bool`
  （VecOp 枚举：算术 / 位运算 / 移位 / min / max / 比较 / select / 扩展 / 截断 / shuffle / Load / Store / Splat / Reduce(种类)），无字符串；
  pass 带类型参数 `LoopVectorize<T: IselTarget>` 静态派发，不进全局。循环里有一个 op 回答"没有"就不向量化（v1 无代价模型）。
- 计划：v1 只读归约 + 逐元素整数 → v2 写 + 运行时别名检查 → v3 只交错 + 浮点。每步单测 + unotest `llvm-loop-vectorize`（期望输出手写）。
- 进度（42，均只 cargo check，倍数待统筹量）：v1 只读整数归约 9c9ce67cd（管线 1f 19cb197c2）；只交错 + 浮点有序归约 72f98a24f；
  转换类 VecOp 71a489366（等 e7 答"是"）；补前置块 cc8da10a6；整数下标 base[i + c] 8272f45cb；只交错照抄无 VecOp 的纯运算（除法 / ctpop / bswap / i128）10b83622f；
  整向量读写明元素对齐 cb631202c。v2（写）因小算子几乎全是只读归约，排后。
  覆盖不到（需新机制）：累加器上两步以上的递推（rotate / saturate / fmul_div / f32ops）、归约互相引用（minmax）、非连续读（sext_zext / stride_load）、
  循环内分支（branchy / switch / bsearch / fcmp，需 if-conversion）；sum_u8 等 e7 的短向量扩展。

### 12.21 shard-partition（用户 2026-12-14 批："就这么弄，开始，trait Partition"；追加"往里塞"：第二期也做；1f 负责）

上游 `-shard-partition`（`Shard/Transforms/Partition.cpp`）：按 `shard.shard` 标注把函数改写成单设备上的 SPMD 形式。

- pass：`mlirpass/src/passes/dialects/shard/partition.rs`，锚在 `func.func`，不按函数借出（要往上查模块顶层的 `shard.grid`）。
  做法同上游：先查是否全标注（`checkFullyAnnotated`）；新建块，块参数换成分片后的类型（`shardShapedType`），按映射逐个 op 分区，删掉旧块；
  函数类型改成新块参数与 `return` 操作数的类型。`shard.sharding` 不复制；`shard.get_sharding` 复制其分片定义；`shard.shard` 链上做重分片。
- 分片的值：`behaviors/partition/` 下的 `Sharding`（grid 符号、split_axes、partial 轴与归约种类、halo、sharded_dims_offsets），由 `shard.sharding` 读出；
  `shard_type(ty, grid)` 照上游 `shardShape`。纯数据，没有行为。
- 行为：`behaviors/partition/` 下的 trait `Partition<'a>: Op<'a>`（上游 `ShardingInterface` 的分区部分：`loop_iterators`、`indexing_maps`、`partition`），
  各 op 在 `behaviors/partition/<方言>.rs` 自己实现，静态类型表登记（同 `FoldTable`）。
  - `partition` 拿到的写入口 `Partitioner` 只开放三件事：建 op（含按映射克隆）、查 grid、重分片（reshard）；op 不直接碰 `SsaCfg` 的可变接口。
  - 上游的两种通用实现（`IndependentParallelIteratorDomainShardingInterface`、`ElementwiseShardingInterface`）是一类 op 共有的做法，做成两个函数，
    op 的实现里一行转调；不做 blanket impl、不做缺省方法兜底。
  - 没登记 `Partition` 的 op：pass 照上游 `partitionFullyReplicatedOperation` 全复制（按映射克隆）。这是 pass 的规则，不是 trait 的缺省。
  - 上游的 `getShardingOption` / `getShardingAnnotations` / `addShardingAnnotations` 属 sharding-propagation，不在本 trait 里；以后另开 trait。
- 第一期：骨架 + `Sharding` + `arith.constant`、`bufferization.alloc_tensor` / `dealloc_tensor` / `materialize_in_destination`、`func.return`、`shard.shard`
  （mlir23 的 4 条：Arith、Bufferization 各 1，`test/pass/shard-partition` 2）；重分片只做源与目标相同 / 都全复制时的直通。
- 第二期：重分片四种模式（update_halo、move_last_split_axis = all_to_all、split_last_axis = all_slice、unsplit_last_axes = all_gather），
  linalg / tosa / tensor 的 `Partition` 实现，照上游全部做。

### 12.22 panic 展开支持（用户 2026-12-14 批："做"；统筹分工）

起因：crate 测试（12.19 的 19 个 crate）里 libtest 用 catch_unwind 包每个测试；mliruno 编的帧没有展开信息，任一测试 panic 即 `fatal runtime error: failed to initiate panic` 整个二进制 abort，消息被吞，`should_panic` 用例必挂。照 LLVM / cranelift 的做法补全：
- 前端（exts/rustc_codegen_mliruno，**1f**）：`invoke` / 清理块 / `landingpad`（`llvm.landingpad` + personality `rust_eh_personality`），catch_unwind 不再恒返回 0；`-Cpanic=abort` 时照旧不生成。
- 后端 CFI（**73**）：寄存器分配 / 分配后按最终帧布局给出每个函数的 CFI（CFA 规则、被调者保存寄存器的存放位置、prologue/epilogue 处的变化），mlirtarget 写 ELF `.eh_frame`（CIE + FDE，带 LSDA 指针）和 `.gcc_except_table`（调用点表，照 LLVM 的 EHStreamer）；先 aarch64-linux，再 x86-64、riscv64。
- 验收：19 个 crate 的测试 mliruno 侧与 LLVM 侧结果一致（含 should_panic）；产物在不 panic 的路径上逐字节不变或更快（`.eh_frame` 是只读数据，不进热路径）。统计在完成前把 should_panic 用例单列。

### 12.23 代码质量待办（bc9850 清单，2026-12-15；全文 A–P 节存于 ~/.cache/mliruno-share/quality.md）
- **12-15 夜进度（统筹）**：U8b 按名字判 op 51→5（5b 24febc02f，剩 transform 约束里 5 处判 transform / pdl 名字，方言不做了就留着）；J24 按地址宽拆的 12 对合成一个 IR op 名（73 d2eee5990，按模式注册，同 Riscv<X>）；J26 顶层手写 op（73）：ALU 44 个交生成器（37fc1671f + 49d31f964），call / push / pop 去 Fields（60bdf86d3），mov 与跳转一族在做（跳转带块后继，生成器不支持，保留手写、只去影子结构体）。
- **缺口**：sparse_tensor 方言缺 sparse_tensor.coiterate（多 region 共迭代，上游 33 个 op 里唯一没做的）。

- J23（用户 12-15 定）：同一族指令按宽度拆成多个 op 的，宽度做成 op 结构体的枚举参数（字段），不按 8/16/32/64 后缀拆 op；`scripts/x86/gen_simd.py` 生成的 369 族 1248 个 op 照此合并，顶层手写 `x86.adc_rr` 那种一 op 管四宽度的做法为准；汇编 / 机器码逐字节不变（mc 对拍）。待派（m5 判完后）。
- J24：按地址宽 `_32/_64` 拆、格式相同的 12 对（invlpgb、vmrun、vmload、monitor[x]、clzero、invlpga、maskmovdqu）进类型参数 `X86<Bits..>`；J25：simd/ 里约 2188 个标量 / APX / 系统指令挪出；J26：顶层 alu/jump/mov/stack/ctrl 手写 Fields 影子结构体交宏生成；K27：gpu_type!/shape_type!/tosa_type!、any_of_tuple! 重复宏体去重。待派。
- E16（用户派 bc9850）：支配树在 moremath 里实现成独立数据结构，替换各套；E15 块序号线性查找 → 1f / 73 / 43 / 5b；E17、F18/F19、G20 → 43（先出方案）；H21 → 5b；I22 单测稍后点名。
- `src/main/uno-opt.rs` 帮助文本里 3 处"（regalloc2）"改 unoalloc（原主人 d7 已不在，随下一次改该文件的人顺手做）。
- W1 禁止使用锁（用户 12-15，可用原子量）：`migration_check.py` W1 数 Mutex / RwLock / Condvar，基线 3，全在 exts/rustc_codegen_mliruno/src/lib.rs:38/164/165（CGU 消费线程取任务 / 收结果）→ 73，改成原子量（例如原子下标分派 + 按序号写回的结果槽），归 0。
- unoalloc 清理（用户 12-15 允许）：unoalloc 是 regalloc2 的 fork，允许大规模删除其中没用的功能、fuzzing / checker / serialize、上游残留的抽象；产物逐字节不变或量出更快。→ 6e0c4d。
  - 12-15 本轮完成：九刀累计约 −3420 行（末两刀 543f31c72 支配树只在 debug 校验里算、f3438b5fb 删空 std feature），unoalloc 零警告，产物不变。保留不删：Stack / Any 约束、Limit、Reuse、固定寄存器（通用分配库应有的能力，fastalloc 内部也生成 Stack 约束，删了与"动态寄存器数 / 长度 / 类型"通用化相反）；trace! / trace-log（调试用、默认关）；ion / fastalloc 主体（mlirpass 全会走到）。
- mlirtarget（M–P 节）：完成 M28（73，6eca5af12 节名 / 符号名哈希表；6d81fc77d COMDAT 节组签名改按名查）、M29 + RODATAALIGN 建时读一次（73，c649f9b53）。M30 fixup 直转 r_type、O32 EM_* 收到架构、O33 去 dyn、P35 收 pub 字段、P36 module.rs 改名 → 73（12-15 晚派）；P34 Cargo description 随手改。
- E15 余项：选指令中途调用的 next_block（select/ctrl.rs、llvm_to_riscv/ctrl.rs）和 conversions/mod.rs index_of 要 O(1) 只能由 mlirformat 的 region 自己维护块序号（选指令一直在拆块 / 插块，外建的表会过期）；不是瓶颈（6 万 op 的函数整个 convert-llvm-to-aarch64 约 1 s），mlirformat 暂无主人，待派。

- Q37 完成（1f，394e3d45c，48 个文件 85 处：get::<T>().is_some() → is::<T>()、op(..).get::<T>().is_none() → !is::<T>()；is_some_and 的 90 处用到了结构体，不动）。Q38 并入 T45 S6（计划里本就是"用已有 kind、U8a 改 kind 区间"），不单独做；设计点：is::<T>() 取 T 的编号——统筹倾向宏生成编译期常量 ID（方言名 + op 名的 64 位哈希，注册时校验不撞），不依赖 Dialects 实例，S6 时与 6e0c4d 定。
- U1 + F18 / F19 改派 1f（43 在 op 宏瘦身 / T43 第 4 步）：instcombine 被当工具库的 cint / width / mask / compare 挪到 llvm 方言公共层；width 7 份、konst 8 份、int_width 3 份、各后端 const_int 收一份；U1 27 → 0。
  - 完成：F18（1f）：instcombine 不再被当工具库——cint → ConstQuery::const_u64（9df69cba5）、width → Type::scalar_int_width（8d989398d + 补漏 3f2be4158）、llvm_int_const / konst / konst_i1 合并为 IrBuild::llvm_const_bits（f5107f807）、mask → ApInt::low_bits、compare → ICmpPredicate::holds（9f35e600a）；除 InstCombine 本身已无文件 import instcombine。U1 27 → 24。进行中：int_width 3 份、读常量的 konst 收进 ConstQuery、后端 const_int。
  - 完成：F19 续（1f）：1f674eed5 int_width 三份 → Type 方法；acbff221f Isel 加只读 ir()，const_int / value_width 改默认实现，删 aarch64 / x86 const_int 与三个后端 value_width（riscv 语义更宽，保留覆盖）；e1c4e98bf 内联三个一行别名。U1 剩余命中（读常量 konst、arith 建常量 konst、sparse_tensor / xevm const_int 等"名字像、语义不同"）收还是排除，待用户定。
  - 完成：E17（1f，9da6e354a）：regalloc natural_loops 改用 llvm/loops.rs 的 Cfg + loops（加 Loop::latch_body 保留逐回边语义）；mem2reg loop_header 早已不在；simplify_cfg 的 loop_header 是带 MAX_WALK 上限的"是不是循环头"查询，不是找循环，不并（统筹同意划掉）。
  - 完成：H21 前半（1f，7e523672a + 69bc21874：9 处文本判类型改结构化，llvm 方言 LlvmType trait（Type 不认识方言类型，解释在方言层）、Attribute::enum_word）；K27（1f，b08696bcd：四份逐字相同的类型约束宏收成 constraint/types.rs 的 type_constraint!，any_of_tuple! 两份是两个 trait 的不同实现，不动）。
  - G20 方案（1f，统筹批）：instcombine ICmp::rewrite 拆 15 条 Root=ICmpOp 规则，显式递减 BENEFIT 16..2 表达原先后；开关改为决定是否登记；第一提交复刻 SelectSplit 的"截断整链"保证逐字节不变，第二提交去掉截断、对拍按热函数判去留。
- **op 宏瘦身（用户 12-15 定，最高优先级，与 T43 / T45 同级，立即落地）**：op 宏只保留用户设计的 format、verify、asmfmt、mc 四块；其余冗余移出，不再往 op 宏加东西。
  1. 钩子有无：不走宏参数、不用 CUSTOM_* bool 常量。钩子 trait 关联常量 `const RESULT_NAMES: Option<fn(&Self, &SsaCfg<'_>) -> ..> = None;`（ARG_NAMES / SHADOW_ARGS / 自定义 PRINT 同理），op 作者在自己的 impl 里写 `Some(Self::xxx)`；registry 的 IrFns 对应格子改 `Option<fn>`，OF 里 `T::XXX.map(..)`，None 的 op 不实例化包装（统筹按 rlib 符号数核对：改前各 2628 份）；OpRecord 加方法统一调用（None → 默认），调用方不分 custom / 非 custom；宏里 has_names 检测、CUSTOM_RESULT_NAMES 与 debug_assert 同提交删。→ 73。
  2. OpRecord::accepts（registry.rs:228）用 restate 整个解码再重建只为 is_some，改为只检查不重建。→ 73。
  - 完成（一）：1 + 2（73，e3a599686，26 个文件 +156 / −111，顶替 b9f5e433b 的 bool 常量版）：IRPrint 钩子 PRINT / RESULT_NAMES / ARG_NAMES / SHADOW_ARGS 为 Option<fn(&Self, ..)> 关联常量，手写的 19 个 op 写 Some(Self::xxx)；IrFns 对应格子 Option<fn>，None 不实例化包装；OpRecord::print / result_names / arg_names / shadow_args 统一调用；删 Op::CUSTOM_RESULT_NAMES、宏 has_names、generic_only 的 custom 恒假；accepts 只 from_op 检查。rlib 符号数 / 编译时间待快照。
  3. sdm.rs（868 行，x86 专用 SDM 编码串解析）移出通用 op 宏：编码串原样作 op 常量，由 x86 方言自己的 sdm 模块解析 / 查表。→ 73。
     - 落法（统筹 12-15 定）：注册时计算。op 宏只生成 SDM_SRC / EN / ASM 原串常量；x86 方言 sdm 模块用普通函数解析，注册 x86 方言时每个 op 解析一次，Row 表 / MATCH / MNEMONICS 存进注册表该 op 的记录（随 Context，无全局、无 'static）；编解码查表不重解析。不用 const fn 解析（编译期求值解释执行，一千多个 op 会让编译更慢，违背本项目的），不搬进生成脚本（不符合"原串作常量"）。
     - op 宏瘦身四件均已落地（e3a599686 钩子 / accepts，f0ac0df60 + 5f1ae7c6b 访存，a9691b064 sdm）；op 宏现只剩 format / verify / asmfmt / mc 与 sdm 原串。编译时间：release mlirformat @1f674eed5（含前三件，不含 sdm）墙钟 33 分（负载约 36），此前 47 分；含 sdm 的一份在编。
     - 完成（三）：73，a9691b064（5101 个文件 +11333 / −11229）：宏 op/sdm.rs 868 → 约 30 行只生成 SDM_SRC 原串；x86/sdm_parse.rs 注册时解析，X86::register_sdm 把表存进 OpTable → Dialects（Arc 共享，原子计数无锁）；Dialects 分派时把表设到 AsmCursor / AsmPrinter / McCursor / McOut，x86 经 p.sdm_rows() 取，没表直接报错（无测试专用兜底）；测试先注册只含被测 op 的 x86 方言。x86 单测 / uno-mc 对拍 / 编译时间待统筹。
  4. mem_access.rs（187 行）移出 op 宏：访存事实由 trait / 槽位数据 + 共享函数给出，少数 op 手写 impl。→ 43（T43 第 3 步收尾后）。
  - 完成（二）：4（43，f0ac0df60，4 个文件）：宏侧只把字段名换成槽位下标，生成 `const ITEMS: &[MemItem]`，编译期查错留在宏里（条件字段按类型分 Flag / Present / Value，AliasScopes 要求 Option<Attribute>）；运行时 MemItem::accesses 按槽位直接从 op 读（属性经字段类型的 PropValue::from_attr），访问先后不变；registry 在 ITEMS 非空时走共享方法，CustomMemAccess 手写的照旧；OrderedFlag 不再导出。产物待对拍。续：5f1ae7c6b（43）宏侧只把字段名换成槽位下标（op/mem_access.rs 187 → 39 行），类型 / 角色判断移到 MemItem 的 const fn check 与运行时。
  - 分界：op 宏 / registry 由 73、43、6e0c4d（S3b 末步删 ResultTy::Type）按提交先后串行改；动手前互相告知。每步产物逐字节不变，量 mlirformat release 编译时间与 rlib 函数数。

### 12.24 常量存数值（T43）与 Context 驻留（T45）（用户 2026-12-15 定：旧迁移没做完，统筹负责完成，正则校验是否迁完）

#### 12.24.1 来龙去脉

- §5 "Context 持有类型、属性等需要唯一化的对象"是 12-06 立骨架时定的方向，之后一直没派、没开始：现在 `Context`（mlircontext/src/context.rs:14）只有 trait 位图，没有类型 / 属性 / 名字表。
- 12.17.4-2 "常量一律经 `ConstQuery::const_int → ApInt`" 只做了第一步 b6d27efbf（ConstQuery 现有 37 个文件在用）；原验收正则 `^fn (ty_of|const_int|konst|cint|…)\b` 仍有约 25 处（U1），这部分是没落地。
- "常量改存数值"（Attribute 里不再存字面量文本）是这次新加的一步，旧计划里没有。
- 问题清单原文：~/.cache/mliruno-share/quality.md 的 T、U 节。

#### 12.24.2 校验门槛

- `python3 scripts/quality/migration_check.py`（U1–U8 b0a1e09fb，V1–V9 c9f1428b4），基线 scripts/quality/baseline.json。
- 每批迁移提交报脚本数字；任一项不许比基线多（`--gate`）；迁完的项为 0 或进脚本白名单；变少后 `--update` 写回基线。
- 基线（HEAD 8a3745af3 前后）：U1 27、U2 214、U3 13 / 49 / 29 / 66、U4 99、U5 4、U6 314 / 340、U7 148、U8 1 / 54。

#### 12.24.3 T43 常量存数值（→ 43，排在 Q37 → Q38 → S41/S42/T44 之后；统筹 12-15 批）

原则：先收口、后换表示。表示没变之前每一步产物逐字节不变；最后一步只动 mlircontext / mlirformat 的解析和打印。

- **第 0 步 接口**：读写方法挂在 mlircontext 的 `Attribute` 上（不另起自由函数或包装类型）：读整数（按位宽给 ApInt）、读浮点位型、读 DenseArray 元素（数值）；建整数 / 浮点 / 稠密数组常量。先按文本实现，`ConstQuery` 与 `IrBuild::int_const` 改由它们实现。
- **第 1 步 读（U2 / U3）**：pass 层所有 `Attribute::Int { lit, .. }` 拆字面量、`parse_int`、`lit.trim` / `lit.parse`、`.int().ok()` 改走 ConstQuery 或第 0 步的读接口。按目录分批：llvm 方言（instcombine 等，占大头）→ conversions → transforms → 其余。
- **第 2 步 建（U4）**：pass 层 `Attribute::Int { lit: format!(..) }` 改用 `IrBuild::int_const` 或第 0 步的构造接口，同样按目录分批。
- **第 3 步 小工具（U1）**：删掉 cint / konst / const_int / int_attr / width 等，调用处换公共接口；与 F18/F19（instcombine 被当工具库用）合并做。
- **第 4 步 换表示（U5）**：data.rs 里 `Int / Float` 改存数值（整数存位型 + 位宽，超过 128 位另议；浮点存位型），`DenseArray.values` 存数值；文本只在 parse / print 转换。打印完全复现原写法（十进制、负数、i1 的 true / false、浮点十六进制 / 十进制形式），用 unotest 往返 + kern objdump 一起验。第 4 步提交前后统筹各量一次 mlirformat release 编译时间。
- 每步：check、编后端、编 kern（release + dev）比 objdump、`migration_check --gate`，提交报号报数字。验收：U1–U5 归 0。

#### 12.24.4 T45 Context 驻留（→ 6e0c4d；用户 12-15 已批（驻留表无锁、原子量），严格按 S0–S7 落地：不跳步、不合并步、不加方案外的东西）

**现状**

- `Type<'a>` / `Attribute<'a>` 是结构化 enum（Box 嵌套），`Str<'a>` 借源文本，这就是 `'a` 的来源。
- `ValueData.ty`、`Operation.result_types` / `props` / `attrs` / `name` / `loc` 都存结构化的 `Type<'a>` / `Str<'a>`。
- `Operation.kind` 已是注册表稠密编号，op 名字的句柄现成。
- HEAD 里没有以 Type 为 key 的 Hash / BTree 容器，句柄编号不进产物顺序。
- `<'static>` 约 5664 处（mlirformat 1873，主要是各方言 constraints.rs 与 op 宏生成的字段）。

**设计**

1. 句柄（mlircontext）：`Ty(u32)`、`Attr(u32)`、`Sym(u32)`（符号名、字符串属性、loc 文件名），都是 `Copy + Eq + Hash`，**不实现 Ord**（防止按编号排序进产物）。op 名不另设句柄，用已有的 `kind`。
2. 驻留表 `Interner`（mlircontext，普通值，不是全局）：
   - `Context` 持 `Arc<Interner>`；`SsaCfg::new(&ctx)` 克隆这个 `Arc`，`fork()` 共享同一个，并行 fork 建的句柄天然一致，absorb 不用重映射。
   - 并发：用户 12-15：**禁止使用锁，可用原子量**。写入（查重 + 分配编号）也不用 Mutex / RwLock，只用原子量做无锁结构（例如开放寻址哈希表，槽位 AtomicU32 / AtomicU64 CAS 占位；数据放只追加、不搬家的分块数组，块指针 AtomicPtr 发布、长度原子计数）；读不加锁。unsafe 只在这一个文件。细节（6e0c4d 12-15）：
     - 分块数组（存数据，下标即编号）：目录定长 `[AtomicPtr<Chunk>; 32]`，第 k 块容量 1024<<k，目录不扩容、块不搬家，`&T` 一直有效；编号 `len.fetch_add(1, Relaxed)`；块按需 CAS(null → 新块, AcqRel) 建，输的一方释放自己那块；每槽 `{ ready: AtomicBool, data }`，先写数据再 `ready.store(Release)`，析构只析构 ready 的槽。
     - 开放寻址哈希表（查重）：槽是 `AtomicU64`（高 32 位哈希标签，低 32 位编号 + 1，0 为空），线性探测，FxHash。驻留：只读探测（Acquire）命中即返回；未命中先在数组分配编号 i 并写数据，再对空槽 CAS(0 → tag|i+1)（成功 Release、失败 Acquire）。
     - 同时驻留同一类型：先 CAS 占住空槽的一方胜出；另一方 CAS 失败后比结构，相同就改用胜者编号，自己那一槽作废（数据留在数组里，析构照常释放），不同就继续探测。
     - 内存序：写数据 → 槽 CAS Release，探测读 Acquire；块指针读 Acquire；编号分配 Relaxed；句柄跨线程靠 Exec 的 join 建立先后，同 ValueId。编号受调度影响不确定，所以句柄不实现 Ord。
     - 泛型 `Interner<T>`，Type / Attribute / Sym 共用；Sym 的 `Box<str>` 经全局分配器（其内部不归我们管）。
     - 扩容（用户 12-15 定）：**无锁 CAS 自动扩容、顺序 id、扩容时不拷贝**（不要分段搬迁，也不要固定上限）。数据 = 只追加分块数组 + 顺序 id；查重 = 表链：表过半满时 CAS 挂上两倍大的新表，旧项留在原表不搬，探测从旧表往新表走（只有确认旧表没有该值且旧表已封存，才往新表插；早驻留的常用类型在第一张表，一次命中）；看到"已挂下一张表"的线程**自己**把旧表剩下的空槽逐个 CAS(0 → SEALED)（帮助式，CAS 幂等，不等任何别的线程），封完重查这一张，重查停在封存槽才去下一张（防同一值落进两张表）；先取编号、写好值，再 CAS 发布，没有待发布状态，代码中无自旋 / 等待循环；第一张表 2^12 槽，过半即扩；防同一值并发落进两张表产生重复（例如封存旧表空槽）；**用户 12-15 定：允许编号空洞（单线程连续）**。两个线程同时驻留同一个新值时，输的一方事先取的编号作废，编号可能有空洞（单线程时连续）；要无空洞就得先占槽，后到线程需等占槽者写完才能比较（等待）。6e0c4d 实现为允许空洞；并发单测为"每值一个编号、编号互不相同、作废数不超过撞车次数"。
   - 预置常用类型到固定编号：`Ty::NONE`=0（op 结构体 `Default` 照旧能用）、`I1 / I8 / I16 / I32 / I64 / INDEX / F16 / BF16 / F32 / F64`。
   - 接口：`ctx.ty(TypeData) -> Ty`（驻留）、`ctx.ty_data(Ty) -> &TypeData`（查）；`SsaCfg` 转调同名方法，pass 不用多传参数。
3. 数据：现在的 `Type<'a>` 改名 `TypeData`，子类型存 `Ty`、字符串存 `Sym`，不再有 `'a`；Attribute 同理（`AttrData`，T43 之后）。
4. 比较：句柄相等 ⇔ 结构相等；U7 变成比句柄，U6 的深拷贝变成复制 4 字节。

**分步**（每步产物逐字节不变 + release 编译时间不慢于前一步，统筹量，慢了就撤）

- **S0** mlircontext 加句柄、`Interner`、预置常量，无使用方。
- **S1** `SsaCfg` 持 `Arc<Interner>`，`new / fork` 接上；解析器与 `PassManager` 建 SsaCfg 时传 ctx。不改存储。
- **S2** `ValueData.ty`、`Operation.result_types` 内部改存 `Ty`；`ValueRef::ty()` 先保留旧签名，使用方一行不改。
- **S3** `#[mlir::op]` 字段 `Type<'static>` → `Ty`，按方言一个一个迁，constraints.rs 跟着改。宏同时接受两种写法只是过渡：最后一个方言迁完的同一提交里删掉旧写法（替换不新增）。
- **S4** pass 层按目录分批消 U6 / U7（`v.ty().clone()` → 句柄，`==` 比句柄），每批 `--gate` / `--update`；S2 留下的旧 `ty()` 签名在 U6 / U7 归 0 的那一提交里删。
- **S5** Attribute 驻留，排在 T43 完成之后（免得同一个 enum 迁两次）。
- **S6** op 名：U8b `name() == "x.y"` 改按类型化 op / kind 比较，U8a `strip_prefix(T::DIALECT)` 改方言的 kind 区间；删掉 `Operation.name`，打印按 kind 取名字。
- **S7** 剩下的 `Str<'a>`（loc、符号名）→ `Sym`，然后脚本批量删 `'a` / `<'static>`（T46），纯机械，产物不变。

**和 T43 的先后**：S0–S4 只碰 Type 与 SsaCfg 存储，可与 T43 并行；S5 排在 T43 后；唯一冲突文件 mlircontext/src/data.rs，6e0c4d 与 43 按提交先后串行改。

**风险**

- 编译时间（J23 曾让 mlirformat release 单核 80 分钟）：句柄是 Copy，drop / clone 代码变少，预期不慢；每步统筹量。
- 产物顺序：句柄不实现 Ord；新增的有序容器按 `TypeData` 结构比较。
- 跨 Context 混用句柄：debug 下句柄带 Context 编号断言（release 不带）。
- serde：句柄序列化时解析成 `TypeData` 再写，读时驻留。

**验收**：U6–U8 归 0 或白名单；`<'static>` 只剩白名单。

#### 12.24.5 落地记录（唯一记录处；统筹维护）

格式：`完成：第 N 步 / Sx（谁，提交号，脚本数字 前→后，mlirformat release 编译时间 前→后）`；未完成的写当前状态与卡点。数字取 `python3 scripts/quality/migration_check.py`。

**先落地、不 check（用户 12-15 后定）**：同事写好就直接提交报号，不再等 cargo check；check / build / test 只由统筹在 HEAD 上统一跑，编不过就把错误和提交号发给主人当场修（修复同样直接提交）。统筹每个快照前对 HEAD 跑一次 check 汇总分派。

**build / test 只由统筹跑（用户 12-15）**：后端快照（release mlirformat / rustc 后端）、kern 编译与 objdump 对拍、单测、unotest、bench、采样一律只由统筹跑；43 / 1f / 5b / 73 / 6e0c4d 只跑 `cargo check`，check 过即按规矩提交，把要核对的提交号报统筹排队。统筹的顺序：T45 / T43 每步 > 查 mlirformat release 超大函数（73 看代码，采样数据由统筹出）> 其余。

**优先级（用户 12-15）**：mlircontext 落地（T45 S0–S7 + T43 第 0–4 步）最高优先级，影响编译与调试速度。6e0c4d 专做 T45（块频率、json 溢出等让路）；43 收完 E16 第二批即转 T43（排在 Q37/Q38、S41/S42/T44 之前）；data.rs 两人按提交先后串行改；统筹每步优先量编译时间（mlirformat release + dev check）与产物逐字节，排在 m4/m5 之前。扩容 A/B 定之前 S0 按固定上限、不扩容做。

起点（12-15，HEAD 54d6db89c）：U1 27、U2 214、U3 13/49/29/66、U4 99、U5 4、U6 314/340、U7 148、U8 1/54；V1 77、V2 87、V3 40、V4 4、V5 2、V6 53、V7 5、V8 12、V9 5；W1 3。

- **T43 常量存数值**（43）：
  - 完成：第 0 步（43，cf86db823，mlircontext values/attr_num.rs：Attribute 上 int_at / int_own / float_at / dense_ints / dense_floats / from_int / from_float，按文本实现；ConstQuery::const_int 改用 int_at；U3a 13 → 11，其余不变；产物对拍待 cur7）。
  - 完成：llvm 方言两批（43）：79c862253 第 2 步建常量（17 个文件 52 处 `Attribute::Int { lit: format!(..) }` → `Attribute::of_int(X as i128, T)`）；04b8ed42d 第 1 步读常量（cint / cint128 → int_at，no_wrap_flags 与对齐 6 处 → as_i64，remat cheap_int / small_int）。U2 214 → 153、U3a 13 → 8、U3b 49 → 42、U3d 66 → 65、U4 99 → 55。未 check 直接落地，check / 产物待 HEAD 统一跑。llvm 目录剩 3 处留后：switch_table literal、float_pool 浮点位型、constraint_elim 的 .int()（要不截断原值）。
  - 完成：第 2 步第二批（43，1ea93b659：conversions / transforms / behaviors / mlirformat 33 个文件 44 处 → Attribute::of_int；U2 153 → 109、U4 55 → 19；跳过 6 个有同事未提交改动的文件：select/wide.rs、三个后端 mem.rs、aarch64 / x86 emit.rs）。
  - 完成：U3d（43，53a467006 + 90ac765d7 一组：Attribute 加 int_value()，45 个文件 65 处 `.int().ok()` → `.int_value()`，U3d 65 → 0；53a467006 误带同事工作区 dialect_macro.rs 的 39 行删除，90ac765d7 恢复原样）。统筹要求：读接口第 3 步收尾时收敛为最少一组（int_at + as_i64 类），int() / int_value 等别名删除，不靠换名字归零。
  - 完成：pass 层 U3a/b/c 一批（43，b14e53e1b + a2aa958d8 一组：22 个文件读小整数改 Attribute::as_i64 + try_from；U2 109 → 81、U3a 8 → 6、U3b 42 → 30、U3c 29 → 15；a2aa958d8 补回被 5b safe_edit 还原到 HEAD 抹掉的三个 mem.rs 各 1 行）。留第 3 步：三个后端 const_int / const_wide（按位宽核对）、select wide u128、llvm_lower case_values、select/mem.rs DenseArray、index_to_llvm 截断改写、浮点几处。
  - 完成：mlirformat A、B（43，6fd6cbf7a，22 个文件：arith / index.constant 名字提示、affine.prefetch hint 改由 int_at(结果类型) 的有符号值生成（0x10 → c16、4294967295 : i32 → c-1_i32，与上游一致，unotest 名字差异待看）；寄存器号 / 步长 / 维度 / 标志改 as_i64 + try_from；U2 81 → 54、U3b 30 → 11、U3c 15 → 7）。留第 3 步：machine.rs 整数 PropValue 的 u64 读取（大于 i64::MAX 时需无符号读入口）。
  - 完成：后端选指令一批（43，d55e9a3fc，8 个文件：三个后端 const_int → int_at(i64).signed()、const_wide → int_at(i128).signed()；select wide u128 → int_at(i128)；GEP raw_constant_indices 与 case_values → dense_ints；parse_int 收为 llvm_lower 私有；U2 54 → 46、U3a 6 → 1、U3b 11 → 6、U3c 7 → 6）。剩余 U3：浮点 literal_bits 三处（f32 舍入路径需核对，等 5b）、index_to_llvm 截断改写、switch_table literal、complex / linalg_morph 浮点、case_values dense 原文（第 4 步再定白名单）。
  - 完成：第 3 步（一）（43，0efd7ca45，113 个文件：新增 Attribute::ints() 合并 int_values / dense_values，任一元素读不出整体 None（顺带修 T44）；int_value 按语义改 as_i64 / int_at(i128) / int_at(Type::int(w))；删 linalg broadcast / transpose 自带的 dense_values 小工具；旧接口暂留；U3e 242 → 6（口径排除选指令自己的 self.int_value）。剩：llvm_to_x86/ctrl.rs 3 处（73 S3b 顺手）、mma_sync.rs / shape/const_size.rs（6e0c4d 批次后）、types.rs 的 int() 定义）。
  - 完成：第 3 步（二）（43，9dc23c3bd，17 个文件：外部 20 处 Attribute::int() 迁到 as_i64 / as_bool；U3e → 3）。
  - 完成：第 3 步收尾（43，94c7b04f3，4 个文件：删 int_value / int_values / dense_values；Attribute::int() 收为 mlircontext 私有的 Option<i128>，只给 as_bool / as_i64 用；mma_sync、shape.const_size 迁完；U3e 3 → 0，全仓库含 src/、mlirtarget、rustc 后端无剩余调用）。第 3 步 = 0efd7ca45 + 9dc23c3bd + 94c7b04f3。Attribute 读整数接口收敛为 int_at / int_own / as_i64 / as_bool + 数组 ints / dense_ints。
  - 第 4 步设计（统筹 12-15 批）：Int { value: IntBits(Small(i64) | Big(Box<ApInt>)), ty }、Float 存 ApFloat 位（宽浮点装箱）、DenseArray 存 Box<[i64]>；带类型的打印逐字节不变；不带类型的十六进制 / 前导零整数改打十进制（同上游）；>64 位数组元素直接报错，不留原文旁路。
  - 完成：第 4 步 DenseArray（43，8a0aaaadc 准备：31 处手拼改 Attribute::dense_array；041954aa0 换存储：values → Box<[i64]>，40 个文件，无符号存无符号值、i1 true 存 1、浮点存位；array<T> 读入按类型读数值、读不出即解析错误；pass 层 40 处读元素直接用数值，GEP / shuffle 热路径不再解析字符串）。会变的打印：原文十六进制 / 前导零 / i1 写成 1/0 的改规范写法。
  - 进行中：第 4 步 Int / Float（先迁 lit 构造与读取，再换存储）。
- **T45 Context 驻留**（6e0c4d）：方案用户 12-15 已批；无锁细节已写入 12.24.4（2babda29d），扩容已定（无锁 CAS 表链、顺序 id、不拷贝），S0 按此修改中。
  - 完成：S0（6e0c4d，6c50f873f，+462 行：interner.rs 无锁驻留表固定 2^24 槽 / interned.rs 句柄与预置类型；无使用方，产物不变；U6–U8 314/340/148/1/54 不变，W1 0；mlircontext 单测 7/7 过（debug），interner 4/4 过（release），统筹跑；编译时间不涉及 mlirformat）。
  - 完成：S0 改版（6e0c4d，55d498755：表链无锁驻留表、CAS 扩容不搬旧项、允许空洞、帮助式封存、无等待循环；mlircontext 单测 debug / release 各 7/7 过，含 concurrent_one_id_per_value、grows_without_moving，统筹跑）。
  - 完成：S1（6e0c4d，3ad3b2669：Context 持 Interners（类型 / 字符串，Arc），SsaCfg::new(&ctx)，fork / lend 共享，删 impl Default for SsaCfg，98 处调用点；存储不变；U6–U8 不变；产物与编译时间待 cur8）。
  - 完成：S2（6e0c4d，6a2a2a5e1：ValueData.ty 存过渡表 Interners::legacy_types 的编号（S4 删），ValueRef::ty() 旧签名保留；Interner 加 intern_by（按借来的键查）；Type 补 Hash / Eq；result_types 留给 S3；U6–U8 不变；未 check 直接落地，check / 产物 / 编译时间待统筹）。
  - S3 实现必需的接口调整（统筹 12-15 同意，报用户）：Op trait 两个入口带驻留表——`from_op(&Operation, &Interners)` 顶替 `TryFrom<&Operation>`（同提交删）、`state(&self, &Interners)`；Operation / OperationState 结果类型同提交改存 Ty。分 S3a（签名 + 存储，字段仍是 Type）→ S3b…（按方言把字段改 Ty，最后一个方言迁完同提交删宏对 Type 字段的支持）。Q37 / Q38（43）在新签名上做。
  - S3a 拆成两步（6e0c4d，各自单独提交、单独可回退）：**S3a** from_op 顶替 TryFrom（同提交删宏生成与手写约 40 处）、Operation.result_types 与 ValueData.ty 改存 Ty（过渡期 Ty 指向 S2 的 legacy 表，预置 NONE / I1…F64 同编号），建 op 时驻留结果类型，OperationState 结果仍是 Type；**S3a'**（12-15 改为更小做法，统筹同意）：state(&self) 签名不动；OperationState.results 过渡期收 `ResultTy { Ty(Ty), Type(Type<'a>) }`（加 `.result_ty(Ty)`），ssa.create 时 Ty 直接用、Type 驻留一次；只动 mlircontext 的 OperationState 与 ssa.create / clone_tree，产物不变。Type 分支在最后一批手写表单推 Ty 的同一提交删，最迟 S4 收尾（U6 / U7 归 0）那一提交；寄存器类型预置固定编号 S4 时定。这两步全仓动，6e0c4d 自跑 cargo check（只 check）。S3a' 后通知 43 做 Q37。
  - 完成：S3a（6e0c4d，a9d0b7c01，340 个文件 +1130 / −2139：from_op 取代 TryFrom，宏生成与 262 处手写同提交删；Operation.result_types、ValueData.ty 存 Ty，建 op 时结果类型只驻留一次；registry restate / props / ir_props / accepts 带 &Interners；IR 读入即驻留；check workspace --all-targets 0 错；U6a 314 → 313，其余不变；产物 / 编译时间待 cur7）。
  - 完成：S3a'（6e0c4d，d68b29521，10 个文件 +82 / −18：OperationState.results 存 ResultTy，加 result_ty(Ty)；ssa.create 遇 Ty 直接用；clone_tree 复制结果句柄；宏生成 state() 推 ResultTy::from(字段)；check 0 错；U6b 340 → 339；产物 / 编译时间待 cur7）。
  - 完成：S3b 宏 + mpi（6e0c4d，d783bb841，22 个文件：宏支持结果字段写 Ty（单个 / Option / Vec），from_op 直接复制句柄、读入时驻留、打印 / verify / TypesMatch / OpTypes / AccessSize 经驻留表取结构；mpi 17 个 op 改 Ty；宏重新生成所有 op 代码；U6 / U7 不变；编译时间 / 产物待快照）。
  - 完成：S3b quant（6e0c4d，ae170c1f8，6 个文件；U6 / U7 不变）。
  - 分工（统筹 12-15）：x86 / aarch64 / riscv 三个机器方言的 S3b 交 73，其余方言 6e0c4d。
  - 完成：S3b sparse_tensor（6e0c4d，a6b643dcc，32 个文件 +67 / −56；宏修正：自定义约束参数里只有单个句柄结果字段转 &Type，变长 / 可选原样传 &Vec<Ty> / &Option<Ty>；U6 / U7 不变）。
  - 完成：S3b ml_program（6e0c4d，e2d6bf294，8 个文件）。
  - 编译时间（统筹 20:16）：release mlirformat 墙钟 47 分钟（与 3 个检查窗口重叠）；最后 25 分钟只剩 cgu.02 单核：7519 个函数全是 `slice::sort::stable::drift::sort<NamedAttr, 闭包>`——宏每个 op 生成 `sort_by(|a, b| a.name.cmp(&b.name))`，闭包类型各异，每个 op 单态化一整套稳定排序。修法：mlircontext 一个非泛型排序函数，宏统一调用（op/mod.rs:776、:913，op/format.rs:1384、:1452，linalg_named.rs:235），派 6e0c4d。
  - 完成：排序收一份（6e0c4d，ad77ba8bc，4 个文件 +12 / −5：mlircontext NamedAttr::sort_by_name（#[inline(never)]），宏 5 处改调；比较与稳定排序不变；编译时间待 cur7）。
  - 完成：S41 读试验开关挪到建 pass 时（1f 统一改，不改语义、不删开关）：0a45f4614 constraint_elim、0029ac034 gvn、ba473d9f3 aarch64_post_ra + machine 冗余栈槽、722ee751b DEVIRT（逐块调的最热处）、dcfe18199 loop_vectorize、145adf53c sched / regalloc。剩 alias LOADPTR / FRESHBASE 等 m5 定去留；instcombine / loop_rotate 的命中是 #[test] 里按开关跳过、memory.rs CPY* 在 register 建表时读、riscv_pool POOLNEAR 每模块一次，不在热路径。
  - 新规（用户 12-15，经 bc9850）：宏生成代码里每个 op 各单态化一份的闭包 / 泛型调用只许变少；migration_check 加 X1（宏源码给重泛型算法传闭包，基线 2，均为宏自身运行时用）。
  - 已交待核（1f 12-15 晚）：X 节 47–49 = b0b08c61e（IRVerify 钩子常量 VERIFY / PROPS）+ 51da7f6de（声明访存在 IrFns 直接存 ITEMS，手写的挂 MemAccess::ACCESS；7ffe45bef 编译期断言手写必挂）+ 472a2e136（from_op #[inline(never)]）；registry.rs 无条件每 op 包装余 8 处（migration_check X2 = 8，只许变少）。统筹下一轮用 rlib 符号数核份数、量 release mlirformat 时间。
  - 待做（bc9850 quality.md X 节 47–49，统筹 rlib 核对）：registry.rs 每 op 包装——20:16 的 rlib 里 ir_parse / ir_print / ir_verify / ir_props / ir_default_state / ir_result_names / ir_arg_names / ir_shadow_args / ir_restate / ir_mem_access 各 2628 份，asm / mc 读写各 578 份，共约 2.86 万个函数。多数 op 不覆盖 arg_names（5 个）/ shadow_args（2）/ custom print（2）/ result_names（18），却照样单态化并在运行时物化 op 再返回空。修法：仿 CUSTOM_RESULT_NAMES 加 CUSTOM_ARG_NAMES / CUSTOM_SHADOW_ARGS / CUSTOM_PRINT，宏覆盖时置 true，FnSetOf 按常量选，false 填一个非泛型共享空函数；debug_assert 移进单测；宏生成的 from_op 视情况 #[inline(never)]。派 73（x86 S3b 之后；registry / op 宏 6e0c4d 正在改，先对分界）。
  - 完成：S3b complex（6e0c4d，ca80c3042，34 个文件 +86 / −63；complex.constant 字段暂留 Type，S4 改 Materialize 时一起换）；S3b aarch64（73，4f7edde5a，asm_blob / svc 的 defs → Vec<Ty>；aarch64 / riscv 其余结果字段已无 Type）。U6 / U7 各批均不变（这几项数的是类型深拷贝与结构化比较，S3b 只改字段，预计 S4 起下降）。
  - 完成：S3b nvgpu（6e0c4d，932d488bb，20 个文件）；S3b x86（73，4711a9d3d，31 个文件 +145 / −140，含 43 托付的 ctrl.rs ints）。至此 x86 / aarch64 / riscv 三个机器方言 S3b 完成（寄存器 #[dtype] 字段留给 S4）。U6a 313 / U6b 339 / U7 148 不变。
  - 完成：S3b shape（6e0c4d，0580dd48b，38 个文件 +56 / −51）。
  - 完成：S3b mpi / quant / sparse_tensor / ml_program / bufferization / affine / scf / func / tensor / memref / math / xevm / shard / amdgpu / emitc / arm（60e526237 + eb1d0f7d0）/ xegpu（f6dfde296）（6e0c4d）。进行中：6e0c4d async → gpu → vector → linalg → tosa → transform → nvvm → rocdl；43 并行 llvm、arith（统筹 12-15 23:5x 拆）；末步删 Field.handle 的 Type 分支与 ResultTy::Type（排在 73 / 43 的 op 宏瘦身之后）。
- **Q37 / Q38 OpRef get→is、is 比编号**：Q37 完成（1f，余 2 处在单测里）；Q38（is 比编号）并入 T45 S6。
- **R39 rustc 前端直接建 SsaCfg**（1f）：完成：A1 第一段（1f，b0b14dc57：build.rs 临时 SsaCfg、只收 OperationState；globals.rs 的 llvm.mlir.global 与初值 region 改 #[mlir::op] 结构体建；.o 对拍待快照；已知 section 名带 \ 或 " 时双重转义，修正待提交）。切法改为以全局量 / 声明 / 函数为粒度（统筹 12-15 定）。完成：修编译错 c4b2a5ebe；A1 第二段 992dfe60a（entry wrapper）；第三段 771b12104（cx 的 imm_ty / mem_ty / isize_ty / lower_sig 返回 Type，function.rs 33 处过渡 to_string 随旧文本路径删）。之后改为直接写按函数建 op 的新翻译器（function.rs 旁新文件，值 ValueId、类型 Type、op 经 `.state()` 建在临时 Built 再打印拼入）；函数碰到未覆盖的 MIR 构造整函数退回旧文本；覆盖率开关 MLIRUNO_R39_STATS（codegen_cgu 建时读一次）；全部覆盖时同一提交删 function.rs 文本路径、临时 Built 打印、target.rs parse 与该开关。分段计划已批（A1–A6 换接口仍出文本 → B 一次切到 SsaCfg::create、删整 CGU parse；构建器只收 OperationState，不做 `<T: Op>` 泛型）；等 gvn 收尾后从 A1 开始。门槛 V3 / V4 / V5 → 0。**R40**（标量局部直接 SSA）在 R39 后。
- **S41 热路径读开关**：constraint_elim / alias → 1f，behaviors/rewrite/cf.rs:107 → 43；新开关一律建 pass 时读一次。V6 现 53（比交接时 51 多 2，含 73 的 REMATHOIST，已提醒）。
- **S42 开关没开就跳过的单测**：完成，V7 = 0。
- **T44 dense_values 解析失败静默变 0 / 丢元素**（43）：完成（随 0efd7ca45 / 041954aa0 修掉）。
- **E16 统一支配树**（43 牵头）：第一批 414148647（cse / verifier / block_dominance / mem2reg，产物不变：唯一差异经逐步导出确认来自 rustc 前端 ZST 修复 e68b9978b）；第二批（loops / simplify_cfg / lift_cf_to_scf / block_freq）实测中；gvn → 1f；73 的部分 c328c314c。V9 → 0。
  - 完成：第二批（43，c3cb1bbda：loops / simplify_cfg / lift_cf_to_scf / block_freq，moremath DomTree 加 preorder；产物对拍待 cur7）；gvn 收尾（1f，5e703634b，含 E15 块序号表、phi_load "做不成"记忆；对拍 + gvn 耗时待 cur7）。
- **unoalloc 清理**（6e0c4d）：本轮完成，见 12.23（九刀约 −3420 行，零警告）。
- **块频率 / 溢出代价**（73 接手，6e0c4d 半成品在 ~/.cache/mliruno-share/blockfreq/）：先比 LOOPSPLIT 关 / 开，再 BLOCKFREQ；目标 regex search 环不变末指针、json BTreeMap::insert 跨 memcmp 的键长回寄存器。
- **W1 禁止锁**（73）：完成：lib.rs CGU 分派改原子量（73，b243cf9d1，W1 3 → 0；多线程编译正确性待 cur8 crate 测试确认）。
- **S41（73 部分）**：完成：remat_constants 的 REMATNCD / REMATHOIST 改建 pass 时读一次（73，d0143dbb5，V6 53 → 51）。
