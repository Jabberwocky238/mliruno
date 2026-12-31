# mliruno SPEC

## 1. 项目形态

- mliruno 是一个多 crate 项目（cargo workspace）。
- 根包 `mliruno` 是**聚合导出包**：自身不写实现，只用 `pub use` 汇总导出各成员 crate 的公开接口。
  使用方只依赖 `mliruno` 一个包。
- 聚合导出的写法：每个成员 crate 整体以**短名**导出，例如 `pub use mlirformat as format;`，
  使用方写 `mliruno::format::X`。不用 `pub mod` 包装，也不用 `pub use xxx::*` 摊平到根下。
  短名：`context`、`format`、`pass`、`target`。
- 所有 crate 之间（包括 `mliruno` 对成员 crate、成员 crate 彼此之间）的依赖一律用**发布版本号**，
  不使用 `path = ...`，也不使用 `workspace = true`。
  这条同样适用于主包与它自己的宏子 crate，例如 `mlirformat` 依赖 `mlirformat-macros = "=x.y.z"`。
- 版本号一律**精确锁定**：`foo = "=x.y.z"`。
- 目录：成员 crate 放在 `crates/<name>/`，根目录是 `mliruno` 聚合包。
- 这些 crate 名在 crates.io 上已有旧 mliruno 的发布版本，所以本地开发时由根 `Cargo.toml` 的
  `[patch.crates-io]` 把它们替换为 `crates/` 下的本地代码；各 crate 的依赖声明本身仍只写 `"=x.y.z"`。
- 成员 crate：
  - `mlircontext`
  - `mlirformat`
  - `mlirpass`
  - `mlirtarget`
  - `unoalloc`（寄存器分配器，fork 自 regalloc2 0.15.2；只给 mlirpass 用，不经 `mliruno` 导出）
- `exts/` 放**不算 mliruno 成员 crate** 的外部扩展，各自独立 workspace：`exts/rustc_codegen_mliruno`（rustc 后端，见第 10 节）。

## 2. 与 MLIR / LLVM 的关系

- mliruno 只是**借鉴** MLIR 的格式和思路，是独立项目。
- 对 MLIR / LLVM 没有任何兼容性要求：不要求文本格式、方言、op 语义、pass 行为或输出结果与上游一致，
  也不以 mlir-opt / opt / clang 的输出作为正确性基准。

## 3. 并行计算优先

- 整个 mliruno 是**并行计算优先**的架构。
- 性能要求：单线程不要求比谁快；**多线程必须快于所有编译器**。
- 所有的解析过程、翻译过程和 pass 都必须兼容 functable 的 execute 架构：接口都接收执行器参数 `exec: &impl functable::Executor`
  （任务里还要用它的加 `+ Sync`），写 trait，不写具体的执行器类型，放在第一个；同时要 `Context` 的，两个打包成第一个参数
  `(exec, ctx): (&impl Executor, &Context)`。直接在原签名上加这个参数，不另开 `_in` 之类的并行版本。要做成 `dyn` 的 trait 把执行器的类型放在
  trait 上：`Pass<E>`、`Target<E>`；实现写成 `impl<E: Executor + Sync> Pass<E> for ..`。
- 只有入口（如命令行工具的 `main`）才建执行器，一路传下去；只要一个线程就 `MultiThreadExecutor::from(NonZeroUsize::MIN)`，它不起池线程。
- 池线程的栈是 4 MiB：会随输入长度加深的递归改用堆上的待办表。
- 例外（用户批准）：mlirformat 的六个格式 trait 不带执行器，以便做成 `dyn`；格式层的并行放在 `SsaCfg` 层的入口函数，由它接收执行器（见 6.2）。
- 全仓库使用 **std**（unoalloc 自身可以不带 std 编译，别处不要求）。
- **禁止使用锁**（`Mutex`、`RwLock`、`Condvar`）；并发共享只用原子量，且尽可能少用。现有的：`SsaCfg` 的 id 段计数器、驻留表（12.24.4）、rustc 后端的任务分派。
- **库不读环境变量来决定行为**。例外只有诊断，在建 pass 时读一次（计时、逐 pass 写 IR，见 12.18.1）。
- 允许 `unsafe`；目标是**极致速度**。

## 4. 依赖关系

| crate | 依赖 |
|---|---|
| `unoalloc` | 无 |
| `mlircontext` | 无 |
| `mlirformat` | `mlircontext`、functable |
| `mlirpass` | `mlirformat`、`mlircontext`、`unoalloc`、functable |
| `mlirtarget` | `mlirformat`、`mlircontext`、functable（与 `mlirpass` 同层，**不依赖** `mlirpass`） |
| `mliruno` | 除 `unoalloc` 外的以上各 crate（聚合导出）；命令行工具另用 functable |

functable 是仓库外的库（crates.io），提供执行器与函数指针表。这里只列架构上要紧的依赖，不列其他第三方库。

## 5. mlircontext

- 提供 `Context` 结构体，对应 MLIR 的 `MLIRContext`：持有各 op 的 trait 位图，以及类型、属性、字符串的内容、方言类型与属性的写法。没有单独的驻留表类型：存取都是 `Context` 的方法，图带着它，`ssa.ctx()` 可取。方言要在建图之前登记。
  已注册的方言与 op 不在这里，在 mlirformat 的 `Dialects`。
- `Context` **不是全局单例，而是相对单例**：只为避免重复构建、让同一对象（类型、属性等）在一个 `Context`
  内唯一可匹配。它是普通值，显式创建并传递 / 借用，不做成 `static`（全局规则禁止全局变量）。
- 类型、属性、字符串在 `Context` 的驻留表里各存一份，用 4 字节的句柄 `Ty` / `Attr` / `Sym` 引用；由它建出的 `SsaCfg`（及 fork、借出的子 IR）共享同一张表。
  `Operation` 里的属性已存句柄，op 结构体的字段还是结构化的 `Attribute`（12.24.4 的 S5c、S5d）。
- 常量存数值，不存字面量文本（12.24.3）。
- 提供基础 trait：`Op`、`TypeTrait`、`AttrTrait` 等。op trait 定义在 mlircontext；dialect trait 在 mlirformat（见 6.3）。
- IR 的原始数据也在 mlircontext（借鉴旧 mlircontext；`src/` 是平的，不分子目录）：id（`OpId`、`ValueId`、`BlockId`、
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
并行放在 `SsaCfg` 层的入口函数（`Dialects::parse` / `Dialects::print`）：它接收执行器（见 7.1），把 op 分批并行，每个 op 调用已注册的单 op 格式实现。

IR 文字模式（用户 2026-12-06 定：传 `ctx` + `ssa` + 游标）：

```rust
pub trait IRParse<'a> {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> where Self: Sized;
}
pub trait IRPrint {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String;
    // 钩子都是关联常量 Option<fn(&Self, ..)>：PRINT 缺省 Some(Self::ir_print)，只写通用格式的 op 为 None；
    // RESULT_NAMES、ARG_NAMES、SHADOW_ARGS 缺省 None，有自定义的 op 写 Some(Self::xxx)
}
```

- `Cursor`：文本位置、名字作用域（`%x` → `ValueId`、先用后定义的占位）、正在读的 op 的 region 帧；`SsaCfg` 不存名字。
- `Printer`：值 / 块的名字（照 MLIR `SSANameState`）、region 打印、缩进。
- op 读写的是 op 名之后的 custom 形式。
- 入口是 `Dialects` 的方法：`dialects.parse((exec, &ctx), src)`、`dialects.print((exec, &ctx), &ssa, generic)`（mlirformat 不导出自由函数）。
- **解析必须落到具体 op 结构体**：custom 形式经结构体 `IRParse` 读出再经 `Op::state` 写回；通用格式读成 `Operation` 后也必须能
  经 `from_op` 转成已注册结构体。未注册的 op 是解析错误。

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

- 代码在 `mlircontext`：图 `ControlFlowGraph`（`cfg.rs`）、use-def `StaticSingleAssignment`（`ssa.rs`）、`DominatorTree`（`dt.rs`）。下文的 `SsaCfg` 即图与 use-def 两者合称。
- 支配树同 SSA 的写法：结构体只拿着 IR 的 `&mut`，树存在图里、记着控制流版本，没有或版本变了才重建。`ssa.dominators(region)` / `rw.dominators(region)` 给出；
  树在时不能改 IR，经 `ir()` 照常读。所以 pass **先把要用的答案查好，再改 IR**，不留整张图的旧快照。全仓只此一份支配树。
- operation / value / block / region 各存一张按段分配 id 的表（`Slab`），互相用 id（`OpId`、`ValueId`、`BlockId`、
  `RegionId`）引用。
- **use-def 存在 `SsaCfg` 里、由 `SsaCfg` 维护**：
  - 每个值（`ValueData`）存 `Def`（`Result(op, i)` / `Arg(block, i)` / 解析时先用后定义的占位 `Forward`）与使用表
    `uses: [Use { op, index }]`（按使用的先后）。
  - 每个块（`BlockData`）存前驱表 `preds: [Use]`（哪个终结符的第几个 successor 指向它）。
  - 所有改 IR 的操作（建 op、改 operand / successor、替换使用、克隆、删除）同步维护这两张表；删除仍被使用的值直接 `assert`。
- op 节点（`OpNode`）存无类型的 `Operation`（名字、平铺的 operand / result / successor / region、各分组大小、属性、loc）
  加上它在 block 中的前后链接（`Links`）。
- **访问一律经句柄（Ref）**：`ssa.op(id)` / `ssa.value(v)` / `ssa.block(b)` / `ssa.region(r)`
  返回持有借用的 `OpRef` / `ValueRef` / `BlockRef` / `RegionRef`，修改用 `op_mut` / `value_mut` / `block_mut` / `region_mut`；查询与修改都是句柄的方法，
  不另设 `OpMut` 之类的类型，读写冲突由借用检查保证；
  `SsaCfg` 自身只留整份 IR 层面的操作（新建、整体遍历、`fork` / `absorb`、`lend` / `unlend`、resources）。
- 新 op 由 `create(name, OperationState)` 建立；结构化 op 用 `OpRef::get::<T>()`（经 `Op::from_op`）取得，
  只判种类用 `is::<T>()`，不为判类型物化整个 op。
- 块在 region 里的序号由 `SsaCfg` 维护（`BlockRef::index`，O(1)）。
- 符号表 `SymbolTable` / `SymbolTables`：按符号表 op 建一次哈希表并缓存，由用它的 pass 持有，不存进 `SsaCfg`；符号名、可见性、链接属性由带符号的 op 实现 `Symbol` 给出（`Linkage` 同 LLVM）。
- 并行基础：每个 `SsaCfg` 在自己的段里分配新 id；`fork` / `absorb`、`lend` / `unlend` 让 IR 分开构建、
  分开修改（可在不同线程），合回时 id 不变。

#### 别名（照 mlir-opt）

- 解析：别名定义（`#map = ..`、`!t = ..`）只在读入时有效，引用处展开成定义（方言 body、`loc(..)` 里的文字引用也展开），
  `SsaCfg` 中不保留别名。
- 打印：照 MLIR `AliasInitializer` 重新取别名。哪些属性取别名由**方言提供**（同 MLIR 的 `OpAsmDialectInterface::getAlias`）：
  `#[mlir::dialect("ns", aliases(loop_unroll, encoding = "sparse"))]` 列出属性名，短名与属性名不同时才写 `= ".."`；登记在 `Context` 里，不用全局表，打印时按属性句柄取别名、不扫描文本。builtin 给 `affine_map`、`affine_set`、
  属性值 `loc(..)`，sparse_tensor 给 `#sparse_tensor.encoding`，llvm 给若干 `#llvm.*`。可取别名的属性按（嵌套深度、基础名、首次出现）排序，同名依次编号 `map`、`map1`、..，
  定义写在最前。mlir-opt 不统计别名的位置（如 custom 形式下带函数体的 `func.func` 的参数属性）由 `Printer::unvisited` 标出。

#### 方言与 op：运行时注册

- **`Operation` 是通用结构，存放所有 op 的通用数据**；写入和写出 `SsaCfg`（解析 / 打印）的过程都只操作 `Operation`。
  结构化的 op 结构体服务于后续的 mlirpass。
- `Dialect` trait 在 mlirformat（用户 2026-12-06 定，与原 `DialectRegistry` 合并）：带 `NAMESPACE`，提供 `register_op` / `lookup`。
- **注册表是函数指针表，不用 `dyn`**：
  - 通用设施在 functable：`FnSet`、`FnSetOf<T>`（关联常量 `OF` 为类型 `T` 填好，编译期算好，无全局变量）、`FnTable<K, V>`（保持插入次序、位置编号稳定）。
  - 每个 op 一条编译期造好的静态记录 `OpRecord`：`Op` 的常量存成字段，要按类型执行的代码是函数指针组 `IrFns`；汇编 / 机器码是可选的 `AsmFns` / `McFns`。
    没有自定义的钩子填 `None`，不为它单态化包装（12.23 的 X2）。
  - 注册仍是运行时动态的：`register_op::<T>()` 只把 `const { &OpRecord::of::<T>() }` 挂进表，不拼字符串、不分配。按需注册（riscv 扩展、x86 模式）照此。
  - 键是 `(DIALECT, NAME)`，**op 编号（kind）就是位置编号**。op 结构体本身不存进表，只在 pass 需要字段时经 `from_op` 取出。
  - 这是注册表的读写派发；pass / pattern / interface 的行为派发见第 11 节。
- 方言通过**运行时**的 `register_op` 操作注册 op，而不是编译期固定。注册的是**类型**：`dialect.register_op::<AddOp>()`。
- 方言实现 dialect trait；op trait 只能注册给 dialect trait（op 只能注册到某个方言里，不存在脱离方言的注册）。
- **operation 是 op 的原始状态，没有类型可言**：`SsaCfg` 中存放的是无类型的 operation。
  `Operation` 定义在 mlircontext。
- 注册进方言的 op 结构体**不带生命周期参数**（类型、属性存 `'static`），同一张注册表可用于任意来源的文本。
- `Operation` 也存结果类型（`Ty` 句柄，与 `SsaCfg` 值表同步）。
- 所有结构化的 op 结构体都实现 `Op`：`from_op(&Operation, &Context)` 从无类型的 operation 取出结构体，不匹配则失败；`to_op(&Context)` 反向生成 `Operation`。
- `register_op` 注册给方言的内容是 **op 结构体本身**。op 结构体 `#[derive(Default)]`，内部字段 `pub`，
  通过 `Default` 加字段赋值来构造、修改和拷贝。
- 结构化 op 修改后写回 `SsaCfg`（`OpRef` 的方法）：
  - `update(&t)`：原地写回，同名 op。OpId、结果 ValueId、region 都不变；改 operand（同步 use 链）、successor（同步前驱）、属性、props、loc（给了才改）、结果类型（同 `set_value_type`）。名字、结果组数、region 组数对不上返回 `SsaError::Mismatch`，不做任何改动。
  - `rewrite(&t, kind) -> Result<OpId, SsaError>`：换成另一个 op（A→B，也可同名）。`kind` 是新 op 的登记编号（调用方传 `dialects.kind_of(名字)`，trait 位要靠它查）；传 `None` 时同名沿用旧编号。在原 op 前新建，旧 region 按序整体搬过去，旧结果的使用全部改指新结果，删掉旧 op，返回新 OpId。结果个数、region 组数对不上返回 `Mismatch`。
  - 两者只校验个数：泛型 `T` 里拿不到 region id，region 内容不经结构体改，用 `BlockRef` / `RegionRef` 的接口。

#### affine map / affine set

- affine map、affine set 是多方言共用的内建属性（linalg 的 `indexing_maps`、vector 的 `permutation_map`、memref 布局、affine 方言）。
  结构化形式在 mlircontext：`AffineMap`、`AffineSet`（实现 `AttrTrait`，与 `Attribute` 经 `TryFrom` / `From` 互转）。
- 常量用宏写：`mlir::affine_map!("(d0, d1) -> (d1)")`、`mlir::affine_set!("(d0)[s0] : (d0 - s0 >= 0)")`，
  编译期解析（复用 mlircontext 的解析器），生成直接构造的代码；写错编译不过，运行时不解析。

### 6.4 校验：op 自己的约束进 op 定义，全局约束单独做

- **op 局部的约束全部写在 op 定义里**：`#[mlir::op(.., traits(..), verify(..))]`，由宏生成检查；不另开字段标记、
  不另写一份行为表、不开手写的 `impl Check` 旁路。
- **分界（用户 2026-12-28 定）**：`traits(..)` 放静态约束，只凭结构体就能判断，类型约束一律在这里（操作数由宏换成它的类型，约束拿不到
  `ssa`）；`verify(..)` 放动态约束，要上下文才能判断（父 op、region、操作数由谁定义）。放错地方编译不过。
- `traits(..)` 里的约束有三类项：
  - 无参 trait 位（`SameOperandsAndResultType`、`SameOperandsAndResultShape`、`Elementwise` 等）：生成对 `mlirformat::OpTypes` 上
    同名检查的调用；
  - 类型 / 属性约束项 `约束名(字段, ..)`：名字与报错文字同 ODS，词汇与写法见 12.17.3；
  - 带参数的结构约束（已有 `AllTypesMatch(a, b)`；`scf.if` 有结果须有 else、region 终结 op 的类型、subview 的偏移个数 = 秩、
    shuffle 下标、cast 位宽等写成带参数的 trait 项，通用的放 mlirformat 公共层，只一个方言用的放该方言）。
- 分段属性（`AttrSizedOperandSegments` / `AttrSizedResultSegments`）由宏按可变组的个数自动加，不写。
- 校验是 mlirformat `ir.rs` 里与 `IRParse` / `IRPrint` 同层的 **`IRVerify`**，`#[mlir::op]` 按这两处生成实现；没有约束的 op 不生成、不占代码。
  带参数的结构约束是零大小的标记结构体：`traits(..)` 里的实现 `mlirformat::Constraint<A>`（`A` 是类型与字段引用的元组），`verify(..)` 里的实现
  `mlirformat::ContextConstraint<A>`（另给 `ctx`、`ssa`、`op`）。次序：先属性、后类型、再 `traits(..)` 其余的、最后 `verify(..)`，各按写的次序。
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
  存到帧顶，`va_list` 是指针。f128 与宽于 2×XLEN 的整数（`_BitInt`）不做。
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
  - **asm**（文本：汇编 `.s`、`.ll`、C 源码等）：IR 里所有 op 都登记了汇编读写（`register_asm`）。
  - **mc**（二进制：`.o`、ELF、SPIR-V 等）：IR 里所有 op 都登记了机器码读写（`register_mc`）。
  - A 类 op 两者都没有，必须在上游换掉。前提不满足时报错并指出 op 名（`print_asm` / `print_mc` 报"没有汇编形式" / "没有机器码形式"），
    不静默跳过；未分配寄存器的 C 类 op 由其 `AsmPrint` / `MCPrint` 报错。

### 6.6 方言的代码组织

- 所有方言（包括 aarch64 等目标方言）都放在 **mlirformat**。
- **一个方言一个文件夹**，**一个 op 一个文件**；类型、属性同 op：`#[mlir::op]`、`#[mlir::ty]`、`#[mlir::attr]` 合起来每个文件只能出现一个，由 `scripts/quality/one_macro_per_file.js` 检查。
- **上游 MLIR 方言**（builtin、func、arith、linalg、gpu 等，自旧 mliruno 搬入）用 `#[mlir::op]` / `#[mlir::dialect]` 宏定义：
  按格式字符串生成解析 / 打印逻辑的 op 宏是本库的核心；每个 op 仍一个文件，宏调用逐个手写（不套 `macro_rules!`）。
- aarch64、riscv 的机器指令 op 每个文件手写一个 `#[mlir::op]`：IR 文字由 `format` 生成；汇编、机器码能写成 `asmfmt` / `mcfmt` 的也生成，其余（别名、RVC 压缩、符号偏移等）按 trait 手写。x86 的机器指令同样每个文件一个 `#[mlir::op]`，`asmfmt` / `mcfmt` 用 Intel SDM 的写法、操作数位置上写字段名（宏的 `varlen.rs`），按类分目录（simd / apx / scalar / system / x87）；带块后继的跳转与调用、
  栈和传送一族手写，公共读写放在方言内的接口上，不设来回拷贝字段的中间结构体。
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
- 已有整数、访存、跳转、系统指令、标量浮点与后端用到的 NEON；SVE 未做。

### 6.8 op 宏 `#[mlir::op]`

op 宏是本库的核心：**在编译期**解析格式字符串，直接生成该 op 的读写代码（类似 MLIR 的 tblgen），不在运行时解释格式。
宏与 `#[mlir::dialect]` 放在 mlirformat 自己的宏子 crate `mlirformat-macros`，经 mlirformat 导出、只经 mlirformat 引用。
生成代码里的根路径按调用方的依赖选（`macros/src/root.rs`）：依赖了 mlirformat 的写 `::mlirformat::..`，只依赖 `mliruno` 的写 `::mliruno::format::..`；
mlircontext 的东西也经 mlirformat 引用。mlirformat 自身以 `extern crate self as mlirformat;` 让同一路径在本 crate 内可解析。
宏的冒烟测试在 crate 内的 `src/test_macro.rs`。

**参数排版由宏强制**（用户 2026-12-06 定，`macros/src/layout.rs`，不合规即编译错误）：`#[mlir::op(..)]` / `#[mlir::dialect(..)]`
有两个以上参数时，每个参数单独一行、比 `#` 多缩进 4 格，`)]` 单独一行、与 `#` 对齐；参数里嵌套的括号组（`traits(..)`、
`aliases(..)` 等）要么开闭在同一行，要么每项单独一行、多缩进一级、闭括号单独一行；只有一个参数时可以整个写在一行。

**宏参数固定**（用户 2026-12-29 定）：下表就是三个定义宏的全部参数，是本库的核心，不再增加，也不再删除。表达不了的不加参数，
在 op 旁边用普通 Rust 写：关联常量、字段类型，或手写 `IRParse` / `IRPrint`。

| 宏 | 参数 |
| --- | --- |
| `#[mlir::op]` | `format`、`asmfmt`、`mcfmt`、`traits(..)`、`verify(..)` |
| `#[mlir::ty]` | `format` |
| `#[mlir::attr]` | `format`、`bits` |

- `traits(..)` 放静态约束，`verify(..)` 放要看上下文的约束（分界见 6.4）。
- `bits = "|"` 表示枚举属性是可以组合的标志（MLIR 的 `BitEnumAttr`），引号里是打印时的分隔符。

其中三个格式参数**不写就不实现**对应的 trait：

| 参数 | 定义 | 生成 |
|---|---|---|
| `format = "..."` | IR 文字格式（MLIR 声明式 assembly format 语法） | `IRParse` / `IRPrint` |
| `asmfmt = "..."` | 汇编格式 | `AsmParse` / `AsmPrint` |
| `mcfmt = "..."` | 机器码格式 | `MCParse` / `MCPrint` |

```rust
#[mlir::op(
    "arith.addi",
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($result)",
    traits(Pure, Elementwise, IsCommutative, SameOperandsAndResultType)
)]
pub struct AddI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "overflowFlags"]
    #[attr(default = "none")]
    pub overflow_flags: IntegerOverflowFlags,
    pub result: Ty,
}
```

- 字段的角色按**字段类型**定：`ValueId` / `Vec<ValueId>` 是 operand（组），`Ty` / `Vec<Ty>` 是结果类型（组），
  `RegionId` 是 region，`BlockId` 是 successor，其余（`bool`、整数、`Attribute`、`Option<..>` 等）是属性 / property。
  结构体不带生命周期（见 6.3）。
- 字段标记：`#[name = ".."]` 给出 MLIR 里的名字（缺省同字段名）；`#[attr(..)]` 属性的取值方式（`default`、`int`、`dense`）；写成 `@name` 的符号名字段用类型 `SymbolName`；
  `#[dtype(is = "..")]` 固定的值类型；`#[dtype(reg = R)]` operand 的寄存器类型；`#[dtype] pub rd: R` 寄存器结果，也可以是 `Option<R>` / `Vec<R>`（隐式写的寄存器；见 6.8.1）。
- 只写类型的可选组（`` (`,` type($x)^)? ``，`$x` 是前面已读过的可选 / 变长 operand）读的时候按 `$x` 有没有值决定，不看后面的文字：几个这样的组可以相邻。
- 类型约束写进 `traits(..)`，如 `AllTypesMatch(lower_bound, upper_bound, step)`。
- 不经宏参数的：region 里 op 的默认方言写成 `IRPrint::DEFAULT_DIALECT`；隐式终结符由手写的读写调 `Cursor::close_region` / `Printer::region_eliding`；
  没有专门写法的结果类型用 `#[dtype(map(x, f))]` 推出，`f: fn(Ty, &Context) -> Ty`。结果名写成 op 结构体上的常量 `NAMES`，不写时多个结果用字段名、结果全是寄存器的不起名。机器指令（有 `asmfmt` / `mcfmt`）不写 `format` 就没有 custom 形式；别的 op 没有 custom 形式时手写 `IRPrint::PRINT = None`。
- 宏还生成：`Op` 的 `NAME` / `DIALECT` / `state()`、`from_op`（按字段的个数把平铺的 operand / result 分组，
  必要时读 `operandSegmentSizes` / `resultSegmentSizes`）、`ISOLATED_FROM_ABOVE`。
- 宏只管 format、verify、asmfmt、mcfmt 与访存数据（12.17.1）四块加 op 的构造 / 取出，不再往里加东西：x86 的 SDM 编码串在宏展开时解析成常量（宏的 `x86_table.rs`），注册表与游标不认识具体 target；
  打印钩子是关联常量，不加宏参数。
- **traits 是位图**（用户 2026-12-06 定）：不再对应一堆 Rust trait。trait 名是 `mlircontext::Traits` 上的字符串常量
  （`Traits::IS_TERMINATOR = "IsTerminator"`，编译期常量、不是全局变量）；`traits(IsTerminator, ..)` 生成 `Op::TRAITS`，
  写错名字编译不过。`Context` 维护位图表：每个 trait 名一个位、每个 op 编号一张位图（`Dialects::declare(&mut ctx)` 灌入），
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
  改写归 mlirpass，没有各目标通用的 pass，现状：
  - riscv：`riscv-regalloc` 分配之后把可能超出 ±4 KiB 的条件跳转改成反条件跳过一条 `j`（`relax_branches`）；
  - x86：选指令固定用 rel32，不会超范围；缩成 rel8 没做；
  - aarch64：没做。`tbz` / `tbnz`（±32 KiB）只在不超过 3000 个 llvm op 的函数里用，`b.cond` / `cbz` 超出 ±1 MiB 时报错。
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
pub trait Pass<E: Executor + Sync>: Send + Sync {
    fn name(&self) -> &str;
    fn anchor(&self) -> Option<&str> { None }          // 只能跑在这个完整名字的 op 上，如 "func.func"
    fn run(&self, exec: &E, rw: &mut PassRewriter<'_, '_>, op: OpId) -> Result<(), PassError>;
}
exec.scope(|s| for p in parts.iter_mut() { s.execute(move || work(p), None); });   // 同 thread::scope：返回时全部完成

let pm = PassManager::on("func.func").add(Canonicalize).add(CommonSubexpressionElimination::new());   // 或 PassManager::new().nest("func.func", ..)
let behaviors = Behaviors::upstream(&dialects);
pm.run(&MultiThreadExecutor::default(), &dialects, &behaviors, &mut ssa)?;
```

- 并行一律经 `scope`（`functable::Executor::scope`，作用如 `std::thread::scope`）：闭包里 `s.execute(任务, None)` 加任务，任务可借用调用方的东西，
  加入后随时可能开始跑，`scope` 返回时全部完成；任务里还可以再 `scope`（嵌套并行）。结果写进各任务自己的格子，返回后按次序取，
  任何线程数产物都相同。某个任务 panic 时其余的照样跑完，再在 `scope` 处抛出。
- **改 IR 只有一条路：`Rewriter<'s, 'a, L>`**（`src/rewriter.rs`）。读用 `rw.ssa()`，改用它的方法；没有 `ssa_mut()` 一类后门，缺什么操作就补什么。
  `L` 是改动的监听者（`Listen`），`Rewriter` 自己不知道有行为表和分析：
  - `PassRewriter`（监听者 `Shared`，在 `analysis/`）：`Pass::run` 拿到的；不记改动，带着行为表与分析缓存。
  - `RuleRewriter`（监听者 `Tracked`，在 `behaviors/`）：规则和行为方法拿到的；记改动给驱动看。pass 用 `rw.tracked()` 借出。
  - 借出子 IR 时子 IR 有自己的缓存。
- `PassManager` 存 `Vec<Box<dyn Pass>>`，可在运行时按名字组装流水线。
- `PassManager` 按顺序在同一个 op 上跑各 pass；pass 的锚点与当前 op 对不上时报错，不静默跳过。
- `nest(anchor, inner)`：对当前 op 的**直接子 op** 中名为 `anchor` 的每一个运行 `inner`。入口 `run` 把顶层块看作根，
  对其中符合本管线锚点的每个 op 运行。
- 并行方式：这些 op 各自 `SsaCfg::lend` 借出成独立的 IR，交给执行器并行处理，完成后 `unlend` 归还，id 不变。
  被并行处理的 op 必须与外界隔离（没有 operand / result / successor，内部不引用外部的值，同 MLIR 的 `IsolatedFromAbove`），
  否则报错。只有一个 op 时不借出，原地运行（借出 / 归还有 O(函数大小) 的开销）；借不借与线程数无关，任何线程数产物相同。
- 成批借出（12.25）：一批 op 的"能不能借出"与遍历只读父 IR，分给各线程同时做（`SsaCfg::lend_plan`）；搬进子 IR 也由各线程同时做
  （`SsaCfg::lend_many`，子 IR 先按次序建好，段号与依次借出相同，产物逐字节不变）。这批 op 有重复或互相包含时退回依次借出。

### 7.2 行为（用户 2026-12-06 定）

- **trait 位只回答"有没有"**（`traits(..)`，`Context::has_trait`），不承载行为。不照搬 MLIR 的 interface，不用 dyn_cast 式分派。
- **行为在 mlirpass 里定义和实现**，按行为组织，不按 op 组织：
  - 每个行为是一个 Rust trait（如 `Fold`、`Branch`、`RegionBranch`、`Allocation`、`Bufferize`、`Select`、`Partition`、`Rule`），按具体 op 结构体实现；
    op 结构体（mlirformat）不知道自己有哪些行为。
  - **op 的事实在一张表 `Behaviors` 里**：行是 op，列是行为，每列一个固定字段。注册时就知道具体类型 `T`，查询时取出 `T` 再调 `T` 的实现，
    没有向下转型。按 op 编号查，编号来自建表用的 `Dialects`，只能配它用（流水线入口核对）；没有编号的 op 一律答"不知道"。
    各列的查询方法在 `Copy` 的视图上（`behaviors.fold()` 给 `Folds`，依此类推）。
  - 整条流水线共用一份 `Behaviors`，pass 只借用，不自己存。外部扩展在这一份上登记一次，所有 pass 都看得到。
  - **注册只是一个操作**：`behaviors.op::<T>().fold().int_range()`，不为登记写自由函数。
  - **改写规则归 pass**：`RuleTable` 由用规则的 pass 自带。目标的机器参数（调度的 `Model`、写入清高位、类型按几位整数推导）由目标给出，不进这张表。
  - `Rewriter` 不转手代理行为查询（如"这个值是不是常量"归 fold 行为）。
- 命名：结构体用全称（`DeadCodeElimination`、`CommonSubexpressionElimination`），文件名保留缩写（`dce.rs`、`cse.rs`）。
- 副作用不是行为：由 op 定义声明的访存事实给出（12.17.1）。单个 op 独有的处理挂在 op 上，不做成行为（12.17.4-1″）。

```
mlirpass/src/
  rewriter.rs、consts.rs、ptr_width.rs      底层：改 IR 的唯一途径、建常量、指针宽度；不引用下面三层
  behaviors/<行为>/{mod.rs, <方言>.rs}      行为的定义、按方言的实现
  analysis/                                 分析：从 IR 算出事实供 pass 查询（7.3）；别名层在 analysis/alias/（12.17.2）
  passes/manager.rs                         PassManager
  passes/transforms/                        通用变换；调度、寄存器分配、分配后窥孔
  passes/conversions/<源>_to_<目标>         方言转换；选指令 llvm_to_{riscv,aarch64,x86}
  passes/dialects/<方言>/                   方言专属的 pass（llvm 中端优化在这里）
```

### 7.3 分析（用户 2026-12-28 定）

- `analysis/` 给出各种分析结构体，只读 IR，不改 IR。**一个分析一个文件夹**（`analysis/<分析>/mod.rs`，大的再拆文件），清单见 `analysis/mod.rs` 开头。
- **依赖单向**：`src/*.rs` ← `behaviors` ← `analysis` ← `passes`，下层不引用上层（`tests/layers.rs` 扫描源码守着；`lib.rs`、`pass.rs` 是对外接口，不受此限）；按 op 不同的部分写成行为，分析只查行为表。
- 从 IR 算出事实的都放这里，只有一个 pass 用的也一样；"打算怎么改"的计划、改写过程中的状态留在那个 pass 里。
- **结果跨 pass 复用**：每份借出的子 IR（通常是一个函数）一份 `Analyses`，相邻的按函数 pass 共用，跑完就丢，不跨线程、不加锁。
  - `rw.loops(region)`：有效就给现成的，失效才重算；支配树不在这里，它存在图里（`rw.dominators(region)`）。交出 `Rc`，pass 拿着旧结果继续改 IR 与自己在开头算一次相同。
  - 按版本号判断失效，pass 不声明"保留了哪些分析"：比 `ssa.cfg().version()`，所以只收只看控制流的分析。
    debug 构建命中时重算一遍比对，不一致就 panic。
  - 每种分析一个固定字段；加一种之前先量编译速度，没变快的不加（别名试过：七成重复，但算一次很便宜，缓存后没有变快）。只被一个 pass 用一次的不进缓存，跨函数的（调用图、符号）由模块级 pass 自己算。
- pass 自己的工作表、计划仍归 pass；不在每个 op / 调用点上重搜图。三层怎么配合见 `crates/mlirpass/README.zh-CN.md`。
- 行为自己要用的留在 `behaviors`：副作用查询 `MemEffects`、缓冲化分析 `BufferAnalysis`、已知位 `KnownMap`、机器指令的角色 `MachineOp` / `Roles`。

## 8. mlirtarget

mlirtarget 负责**输出**：通过 trait 和目标约束条件，把 IR 输出为目标内容，例如：

- ELF 可执行文件
- `.o` 目标文件
- EmitC（C 源码）
- SPIR-V（spirv 方言直接序列化，B 类，见 6.5）
- x86、aarch64、riscv 等平台机器码（目标方言的机器指令 op，C 类，见 6.5）

### 8.1 分工：只做容器

- **单条指令的编码全部交给各 op 自己的 `MCPrint` / `AsmPrint`**，mlirtarget 不参与指令编码。
- **两种输出方案**：asm 与 mc，前提由上游保证（见 6.5「目标即方言」）；mlirtarget 不负责下降或补转换。
  asm 输出由 `AsmText`（8.4）做，uno-opt / uno-mc 经它写出。
- mlirtarget 只做**容器层**：节 / 段布局、符号表、重定位、文件头、模块头、文件组织等指令之上的结构。
- 容器输出应尽可能做成**流式**，并与并行（第 3 节 execute 架构）配合。
- 输出端**可回头改写（seek）**：先写占位的文件头，各块编码完成即按顺序写出，最后回头修正文件头等全局字段。
- 分批并行、按顺序写出：编完一批写一批，不必把整个输出留在内存。
- 切块粒度：**按函数切**，每个函数是一个任务；函数内部还可以再派发子任务（见第 9 节）。
- 已实现（ELF）：`ElfObject`（8.4）——`.text` 紧跟文件头，各函数分批并行编码（一批是线程数的若干倍），
  一批编好按顺序写出再编下一批；数据节、重定位、符号表、节头表写在后面，最后回头改写文件头；REL 格式的 addend 回头 seek 改进 `.text`。
  输出与先建 `Object` 再 `write` 逐字节相同（单元测试 `test_stream`）。

### 8.2 目标文件（用户 2026-12-06 定；已实现 ELF）

- 三层：
  - `Object`：与文件格式无关的模型——节（代码 / 数据 / 只读 / bss）、符号（局部 / 全局 / 弱，函数 / 对象 / 无类型）、重定位。
    重定位用方言给出的 **fixup 名字**描述（`Fixups::name`），目标是符号，或"某节某处"（写出时生成局部标签，如 RISC-V `pcrel_lo12`）。
  - `ObjectBuilder`：模块 → `Object`。每个有函数体的 `func.func` 用 `print_mc` 编码进 `.text`，成为函数符号；只有声明的成为未定义符号；
    `sym_visibility = "private"` 为局部。指向符号的 fixup 一律成为重定位（第一版不在本文件内解析）。
    定义全局数据的 op 经行为 `GlobalData`（按具体 op 实现的 Rust trait，注册表 `DataTable` 归 `ObjectBuilder` 保存，外部可再登记，`Global::new` 等构造方法供外部 crate 用）
    给出 `Global`：名字、绑定、初值（外部声明 / 全零 / 字节 + 其中的地址）、对齐、只读、可选节名。
    只读进 `.rodata`，可写全零进 `.bss`，其余进 `.data`（与 LLVM 一致：常量不进 `.bss`）；数据里的地址成为 `abs64` / `abs32` 重定位。
    位置无关时（`ObjectBuilder::position_independent`，rustc 后端按 `-Crelocation-model` 开）只读数据里有地址的进 `.data.rel.ro`，静态时仍在 `.rodata`（同 LLVM）。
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
- 输出：静态 `ET_EXEC`（PIE、动态链接未做，见 12.4）。三个 `PT_LOAD`：只读（含文件头与程序头，供 musl 经 `AT_PHDR` 读取）、可执行、可写（`.bss` 在末尾），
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
- x86-64 GOT 松弛（`linker/got_relax.rs`，同 lld 的 `adjustGotPcExpr` / `relaxGot`）：`(REX_)GOTPCRELX`、addend −4、符号本模块定义且非绝对 / TLS / ifunc 时，
  `mov` → `lea`、`call` / `jmp *` → 直接调用，带 REX 的 `test` / 算术改立即数；松弛掉的不占 GOT 槽。aarch64 ADRP 松弛（`linker/adrp_relax.rs`，同 `AArch64Relaxer`）：
  `adrp + ldr :got:` → `adrp + add`，`adrp + add` → `nop + adr`，套用时做、不改布局。
- 同 lld 的细节：`.got` 开头保留槽按架构（RISC-V 1、其余 0）、x86 的 `_GLOBAL_OFFSET_TABLE_` 在 `.got.plt`（3 个头槽）；可执行节空隙填陷阱指令（x86 `0xcc`）；
  输出节标志取各输入节的按位或、`sh_entsize` 相同才保留；`.note.gnu.property` 不照搬（lld 在全部输入都带同一特性时另合成，这里未合成）；`.riscv.attributes` 合并
  （`linker/riscv_attrs.rs`，同 `mergeAttributesSection`，不推导隐含扩展）；每个文件先登记定义再处理引用（修掉 i386 musl 因 COMDAT 里的 `__x86.get_pc_thunk.*` 多拉 100 多个成员）。
- 比对工具 `scripts/link-cmp.py`：同一组参数分别交给 ld.lld 与 uno-ld，比入口、程序头、分配地址的节（类型、标志、地址、大小、对齐、entsize、偏移、内容）。
  四架构的 musl `main` × 三个脚本（含 `SIZEOF_HEADERS`、只读节在前）× 开 / 关松弛全部相同；riscv64 不丢调试节时 `PT_RISCV_ATTRIBUTES` 的偏移不同（调试节没带进产物，见 12.4 DWARF）。
  缺省布局（不给脚本）不对齐 lld 的布局。
- TLS（静态可执行文件，同 lld）：`.tdata` / `.tbss` 归进线程局部的输出节，排在可写段最前（lld 的 RF_NOT_TLS）；`.tbss` 不占后面节的地址
  （脚本里同 lld 的 `tbssAddr`），不进任何 `PT_LOAD`，由 `PT_TLS` 管（在各 `PT_LOAD` 之后）；节头表按输出次序（`.tbss` 的地址可在后面的节之后）。
  线程局部符号的值是它在 `PT_TLS` 里的偏移（同 lld 的 `getVA`），相对线程指针的偏移由 [`LinkArch::tp_offset`] 给（x86 Variant 2、aarch64 Variant 1 带
  16 字节间隙、RISC-V Variant 1）。x86-64 / i386 / aarch64 的 GD、LD、IE、TLSDESC 都同 lld 改写成 LE（x86 的 GD / LD 连同紧跟的 `__tls_get_addr`
  调用一起改写，那条调用不再套用、也不占 GOT 槽）；RISC-V 的 IE / GD 不松弛，用 GOT 项（IE 放线程指针偏移，GD 放 1 与 DTPREL），TLSDESC 改写成 LE；
  RISC-V 开松弛时 `TPREL_*` 值小的删掉 `lui` / `add`、TLSDESC 删掉 `auipc` / `ld`（同 lld 的 `relaxTlsLe`）。`_TLS_MODULE_BASE_` 被引用时补上（偏移 0）。
  `.eh_frame` 同 lld 的合成节输出为 `SHT_PROGBITS`（llc 在 x86-64 上给 `SHT_X86_64_UNWIND`）。
  验证 `scripts/link-tls.sh`（`scripts/link-tls/tls.ll` 用 llc 编出四架构 × pic / static / TLSDESC / RISC-V 开松弛共 14 个目标文件）：与 ld.lld
  四个链接脚本 × 开 / 关松弛 112 组逐项相同；uno-ld 的缺省布局与脚本布局各 14 个在 qemu 里都打印 hi、以 42 退出。
  未做：PIE / 共享库下的 GD / LD / TLSDESC（要动态重定位，见 12.4）、aarch64 的 TLSGD_* / TLSLD_* 重定位（LLVM 不生成）、`TLSLE_ADD_TPREL_LO12`（无 NC，lld 也不支持）。
- `LinkArch`：页大小、缺省装载地址、哪些重定位用 GOT、REL 的隐式 addend、配对的高 / 低位部分（RISC-V `pcrel_hi20` / `pcrel_lo12`），以及
  `apply`（算值、查范围、填进指令 / 数据）。已覆盖 musl 静态链接用到的全部类型（aarch64 含 GOT 与 MOVW，x86-64 含 GOTPCREL，
  i386 含 GOTOFF / GOTPC / GOT32X，RISC-V 含 CALL / BRANCH / RVC / ADD / SUB / SET）。
- 验证：`scripts/link-check.sh` 同时跑 ld.lld 与 `Linker` 的产物（裸 `_start`、与 musl 的 `crt1.o crti.o libc.a crtn.o` 链接的 `main`），
  四架构在 qemu-user 里运行，aarch64 另在真内核上直接跑；单元测试读回可执行文件核对重定位填写的值与符号解析。

### 8.4 `Target` 与 `TargetEmitter`（用户 2026-12-09 定）

mlirtarget 的输出拆成两个正交的 trait：**输出什么**与**输出到哪**。

- `Target`：**输出类型**。每一种产物是一个实现 `Target` 的结构体，例如：
  - 已有：ELF 目标文件（`ElfObject`）、ELF 可执行文件（`Linker`）、汇编 `.s`（`AsmText`）；
  - 以后的 `.ll`、EmitC、Mach-O / COFF、SPIR-V 二进制等（12.4、12.14），都并列成新的 `Target`。
  `Target` 只负责把 IR（或已建好的 `Object`）按自己的格式写进一个 `TargetEmitter`，不关心写到文件还是内存；
  仍守 8.1：只做容器，单条指令的编码交给 op 的 `MCPrint` / `AsmPrint`，接收执行器，按函数并行、流式写出。
- `TargetEmitter`：**输出器**，即产物写到哪。可 `dyn`，提供顺序写入与回头改写（seek，见 8.1）。两种实现：
  - `OsFile`：写到操作系统文件（命令行工具与 rustc 后端写出的 `.o`）。
  - `Memory`：写到进程内存，产物留在内存里供调用方取用；**JIT（8.5）经 `Memory` 拿到产物**，不落盘。
- 任一 `Target` 可以配任一 `TargetEmitter`（如 ELF `.o` 写到 `Memory` 再交给 JIT，`.ll` 写到 `OsFile`）。
- 接口：

```rust
// mlirtarget/src/emit/：target_emitter.rs、os_file.rs、memory.rs
pub trait TargetEmitter: Write + Seek {}                 // 可 dyn
pub struct OsFile { .. }    // OsFile::create(path)；内部带缓冲
pub struct Memory { .. }    // Memory::new()；bytes() / into_bytes()
// mlirtarget/src/target/：target.rs、module.rs、asm_text.rs
pub trait Target<E: Executor> { fn emit(&self, exec: &E, out: &mut dyn TargetEmitter) -> Result<(), TargetError>; }  // 可 dyn
pub struct Module<'i, 'a> { dialects, ctx, ssa, body }   // 一个模块的输入（原 module.rs 私有的 Input）
```

  - 输入在构造 `Target` 时给（结构体持有借用），`emit` 只管写：`ElfObject<'i, 'a>`（`.o`：`ElfObject::new(ElfWriter, &ObjectBuilder, Module)`，在 `elf/`）、
    `Linker`（可执行文件：输入经 `add_object` / `add_elf` / `add_archive` 先给，`Linker` 自身实现 `Target`）、`AsmText<'i, 'a>`（`.s`：`AsmText::new(Module)`）。
    两个生命周期同 `Module`：`'i` 是各项输入的借用，`'a` 是 `StaticSingleAssignment<'a>` 对图的借用。
  - `ElfWriter::write(obj, &mut dyn TargetEmitter)` 仍公开（写已建好的 `Object`）；流式写出只经 `ElfObject`；
    `ObjectBuilder::build(exec: &impl Executor, Module, &Layout)`。

### 8.5 JIT（用户 2026-12-09 定）

- 位置：`crates/mlirtarget/src/jit/`，**JIT 的所有事情都在这个文件夹里**，别处不写 JIT 逻辑（一个结构体一个文件）。
- 流程：IR 经某个机器码 `Target`（如 ELF 目标文件）写进 `Memory` 输出器 → `jit/` 从内存里取出产物，装进可执行内存 →
  解析符号、填重定位 → 按名字取函数地址调用。
- `jit/` 负责：
  - 可执行内存：申请、写入后改成可执行（W^X；Apple Silicon 上要 `MAP_JIT` 与写保护切换）、释放；
  - 进程内链接：节在内存里的布局，内部符号用装入地址，外部符号（libc、libm 等）在宿主进程里查找；重定位复用 `LinkArch::apply`
    （算值、查范围、填写），只是目标地址换成内存里的真实地址；超出跳转范围的（如 aarch64 `bl` 的 ±128MiB）生成跳板；
  - 调用入口：按名字取函数、按宿主调用约定调用（memref 参数经 `llvm-request-c-wrappers` 的 C 接口）；对应 mlir-runner 的命令行工具
    以及上游测试用到的 runtime 函数（`printMemref*` 等）也在这里或基于这里实现。
- 限制：守第 3 节——不用全局变量、不用锁、不读环境变量；JIT 的状态都放在 `jit/` 的结构体里，由调用方持有。
  宿主须是已有选指令与调用约定的架构（现状见 12.6）。

#### 8.5.1 定位与分阶段（2026-12-09 定）

- 对标：HotSpot / GraalVM / V8 TurboFan 是**为动态 / 托管语言做的自适应虚拟机**，大部分性能来自"画像 → 猜测 → 激进优化 → 猜错退回（deopt）"。
  mliruno 的前端是 rustc（静态类型、已单态化），能猜的东西少，猜测与退回的收益大致相当于 PGO。所以先对标 **LLVM ORC / wasmtime** 加分层编译，
  猜错退回只做与语言无关的部分（出口与自定义前提，8.5.4）；HotSpot / TurboFan 的其余部分只在接动态语言前端时做。
- 阶段：

| 阶段 | 内容 | 对标 |
|---|---|---|
| 0 | 整个模块一次编完，ELF `.o` 写进 `Memory` 再装入；aarch64 宿主；跑通 mlir-runner 类测试 | MLIR ExecutionEngine |
| 1 | 直接产出内存镜像的 `Target`（不经 ELF 序列化）；按函数懒编译 + 调用桩；后台并行编译（functable）；代码缓存（8.5.2）；宿主集成（8.5.3） | LLVM ORC lazy、wasmtime |
| 2 | 分层：O0 + Fastalloc（12.5）为基线层，插调用 / 回边计数；热函数后台以 O2 重编、换入口；旧代码按 8.5.2 失效、回收 | HotSpot C1→C2、V8 Sparkplug→TurboFan |
| 出口与前提 | 守卫失败把活值写进缓冲区、返回出口编号；使用者自定义的前提（8.5.4）。不依赖阶段 2 | Graal FrameState / Assumptions 中与语言无关的部分 |
| 3 | 画像进 IR、OSR、安全点 / GC 栈映射（分配器不给，需自己补）、内联缓存；Truffle 式部分求值（sccp + inline + canonicalize 已有雏形） | HotSpot C2、Graal、TurboFan |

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
  - **无锁并行装入**：编译任务（functable `scope` / `execute`）只在普通内存里产出"可重定位的代码块"（字节 + fixup + 元数据）；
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
  - 原因：被调函数重编（换层）、符号重定义（REPL 式重定义）、外部符号重绑定、使用者的猜测前提被打破。
  - 机制：函数间调用先一律经**间接槽**（每个函数一个入口槽，类似 PLT / GOT）；失效 = 改写一个槽，指向新代码或"解析 / 编译"桩，不改指令。
    以后热路径改成直接 `bl` 时，要记"谁调用了谁"的依赖表（同 HotSpot nmethod dependencies、Graal Assumptions），失效时改写所有调用点；
    运行中改指令要守各架构的交叉修改代码规则（aarch64 只能原子改 `B` / `BL` / `NOP` 等），所以优先改数据槽。
  - 状态机（同 HotSpot）：`Live` → `NotEntrant`（入口槽改指解析桩，新调用不再进来）→ `Retired`（没有执行中的了）→ `Freed`。
  - 依赖记录：`Dependency { code, on }`，`on` 为符号地址、被调函数的版本、使用者编号的前提（8.5.4）；某个前提变化时，把依赖它的代码全部转为 `NotEntrant`。
- **已实现（阶段 1）**：`CodeCache`（`jit/code_cache.rs`）与 `CodeBlock` / `CodeReloc` / `CodeTier` / `CodeState` / `Dependency` /
  `DependsOn` / `Exit` / `ExitValue` / `ExitType` / `Freed` / `JitFn`。
  - 可执行内存在 `jit/exec_memory.rs`（mlirtarget 里 `unsafe` 只在这个文件）：macOS `MAP_JIT` + `pthread_jit_write_protect_np`，Linux memfd 双映射，
    写完刷指令缓存（aarch64 `dc cvau` / `ic ivau`，RISC-V `riscv_flush_icache` 全核，x86 不刷）；数据区（普通读写）与代码区在同一次预留的一整块地址里、紧跟其后，放数据对象、GOT 槽与 `.eh_frame`。
  - 缺省 128MiB = 桩 8MiB + 基线 56MiB + 优化 64MiB，数据区 64MiB（`CodeCache::with_sizes` 可改）；段内顺序分配 + 大小分级空闲表（`jit/segment.rs`）。
  - `CodeBlock::new(字节, 对齐)` + `symbol` / `local` / `reloc` / `eh_frame` 直接构造（`CodeReloc::new`、`Dependency::new` 同样公开），机器码不必经 ELF；重定位种类是 ELF 类型号。
  - 装入 `install` / `install_data` / `install_module`（一个模块的代码块与数据块一次装入、可互相引用）分五步：① 分配地址、建入口桩（串行）；② 查符号（只读名字表，
    按 `exec` 并行；查不到的再由调用线程问宿主，每个名字一次）；③ 在普通内存里复制并填重定位（复用 `LinkArch::apply`，含 GOT 槽、RISC-V hi / lo 配对；各块并行）；
    ④ 开一次写窗口写进代码区，相邻的合并刷指令缓存；⑤ 发布。出错时本次的分配、新建的入口与 GOT 槽全部还回、什么也不发布。
  - GOT 槽按名字共用：对函数一律指入口桩（本块定义的也是）；名字换了地址（数据对象重定义、宿主的名字后来由 JIT 定义）时，下一次经 GOT 引用它的装入把槽改成新地址。
    只在块内用的名字各块各有自己的槽。
  - 每个函数一个**入口桩**（`ldr x16, #8; br x16; .quad 槽` 等，槽在桩里）：对函数的调用与取地址都指向桩，`JitFn::addr` 给桩地址；调宿主函数的调用经跳板（同样的桩）。
    懒编译用 `reserve(名字, 编译桩)` 先建桩。
  - 失效：`not_entrant` / `add_dependency` / `invalidate`；回收：`retire` → `collect`（填陷阱指令、还回空闲表、整段空了还页，返回 `Freed` 带 `.eh_frame` 供注销）。
  - `crates/mlirtarget/tests/code_cache.rs` 用手写机器码、不开任何方言，在 macOS aarch64 与 Linux x86-64 上真的执行装入的代码（换版本、跳板、数据、GOT、懒编译桩、失效、回收复用、成批并行装入）；
    Linux riscv64 只做了交叉 `cargo check`。基准：`cargo bench -p mlirtarget --bench jit_install`。
  - 未做：`.eh_frame` 注册与 perf map（宿主集成，8.5.3）；淘汰冷基线代码的策略；阶段 2 的原子改槽（见下"冲突"）。
- **冲突（待用户定）**：阶段 0、1 不碰；阶段 2 起，别的线程正在执行时改写入口槽要原子写（第 3 节：原子"尽可能不用、逐个讨论"），
  共享缓存的发布要同步（第 3 节：禁止锁），gdb / lldb 的 JIT 接口要求全局变量 `__jit_debug_descriptor`（第 3 节：禁止全局变量），
  用信号处理做隐式空指针检查 / 安全点轮询也要全局状态。做到阶段 2 之前要用户特批或另定方案。

#### 8.5.3 宿主集成

- 刷指令缓存、W^X 见 8.5.2。
- 展开信息：JIT 代码的 `.eh_frame` 注册给运行时（`__register_frame`），否则 Rust 的 panic 展开与栈回溯穿不过 JIT 代码。
- 性能分析：写 `/tmp/perf-<pid>.map`（perf）；调试器接口受第 3 节限制（8.5.2"冲突"）。
- 调用约定：本机 macOS arm64 与现用的 Linux AAPCS64 不同（变参全上栈、x18 保留、窄整数参数由调用方扩展等），用 Apple arm64 约定（12.12）；
  Linux x86-64 用 SysV。

#### 8.5.4 出口与前提：猜错后退回

编译出的代码可以假定某件事成立。守卫当场查得出的，用出口；编译时成立、以后可能不成立的，用前提。帧怎么重建、退回哪个解释器、
前提编号代表什么，都归使用者；语言语义不进 mliruno。

- **守卫与冷块**用现有的 op 写：条件（如 `llvm.intr.sadd.with.overflow` 的溢出标志）经 `llvm.cond_br` 跳到冷块；冷块把活着的值
  `llvm.store` 进调用方给的缓冲区，再返回出口编号。活值是冷块里普通的操作数，各 pass 与寄存器分配照常处理，不需要栈映射。
  缓冲区的布局、怎样把"正常返回"和出口编号分开，由使用者定。
- **出口表**：每个代码块一张，`CodeCache::add_exit(块, Exit)` 加，`CodeCache::exit(块, 编号)` 查。`Exit` 是编号加各活值在缓冲区里的
  位置和机器类型（`ExitValue` / `ExitType`）；编号由使用者定，同一块里不重复（重复时报错）。块释放前都查得到：已失效的代码可能还在执行，也会从出口出来。
- **前提**：`DependsOn::Premise(编号)`，编号由使用者定（形状、类型版本、全局变量版本等）。失效走 8.5.2 的流程：`invalidate` 把依赖它的块全部转为
  `NotEntrant`，再由使用者 `retire` / `collect`。
  - 失效只拦新的调用。已经在执行的旧代码会照常往下跑：它调出去的函数如果可能让前提失效，返回后要自己加守卫，从出口退出。
  - `invalidate` 只管已经登记的依赖。在别处编译的代码，装入前由使用者确认前提仍成立。
- 用例：根包 `tests/jit_exit.rs`（加法溢出、循环中途退出、前提失效；macOS aarch64、Linux x86-64 本机执行，
  Linux riscv64 在 qemu-user 里执行）与 `crates/mlirtarget/tests/code_cache.rs`。

## 9. functable

mliruno 不依赖 moremath（支配树在 mlircontext）。执行器 `MultiThreadExecutor`（用法见 7.1）与函数指针表（6.3）在 functable。

## 10. 命令行工具与 rustc 后端

- 命令行工具在根包 `src/main/`，每个文件一个，名字带 `uno` 前缀：`uno-opt`（对应 mlir-opt）、`uno-mc`（llvm-mc）、`uno-readelf`（llvm-readelf）、`uno-ld`（ld.lld）。
- `uno-opt` 的全局分配器是 mimalloc（根包特性 `mimalloc`，缺省开，12.27）；别的工具与库不受影响。
- **没有编译器驱动**，源语言前端不自己写：
  - `.rs`：`exts/rustc_codegen_mliruno`，用 rustc 做前端，直接写出 `.o`，链接由 rustc 驱动。
  - `.mlir` / `.s` / `.o` / `.a`：流水线用 `uno-opt -p` 写全（没有 `-O` 级别；`march` / `abi` 等是 pass 选项），`--target=<三元组> -march= -mabi=` 定目标机器，
    `-c` / `-S` 写出 `.o` / `.s`；`.s` → `.o` 用 `uno-mc`；链接用 `uno-ld`（`.o` / `.a`、`-T` 链接脚本、`-l` / `-L`、`-e`、`-o`、`-m`；不自动加 crt / libc）。
  - 例（riscv32，llvm 方言）：`uno-opt x.mlir --target=riscv32 -march=rv32imafdc -mabi=ilp32d -p 'builtin.module(llvm-sroa{ptr-bits=32},mem2reg,instcombine,cse,
    convert-llvm-to-riscv{march=rv32imafdc abi=ilp32d},riscv-regalloc{march=rv32imafdc})' -c -o x.o`；arith 等上游方言把前段换成
    `convert-scf-to-cf,convert-arith-to-riscv{..}`。
- **rustc 后端** `exts/rustc_codegen_mliruno`：
  - rustc 负责解析、类型检查、借用检查、单态化；后端把 MIR **直接建成 llvm 方言的 op**（不经文本），跑完流水线（12.3），经 `ElfObject` + `OsFile` 写出 `.o`。
    `--emit=llvm-ir` 输出的是 llvm 方言。只翻译单态化后可达的基本块。
  - 依赖 nightly（`rustc_private` + rustc-dev 组件），**不进主 workspace**：自带 `[workspace]` 与 `rust-toolchain.toml`，本地 `[patch.crates-io]` 指向仓库；
    `mliruno` 的精确版本要随根包一起升，否则 patch 不生效，用的是 crates.io 上的旧版。
  - 目标：riscv32、riscv64、aarch64（主力）、x86_64（还有缺口，12.11），都是 Linux ELF。
  - 寄存器分配（`unoalloc`，12.5）：寄存器类型的值是虚拟寄存器；物理寄存器的值（实参、返回值、调用的隐式结果）是固定约束，不可分配的寄存器（零寄存器、sp 等）不参与；
    读改写 op 的结果复用绑定的 operand；调用破坏调用者保存寄存器。多后继跳转里带实参的边与关键边先拆块，分配后删掉块参数。
    各目标只给：寄存器表 `RegFile`、op 角色表 `Roles`（op 结构体实现 `MachineOp`）、发射 `Isa`。
  - 窄整数在寄存器里的约定见 12.20.1；`i1` 为 0 / 1。
  - 调用约定：LP64D / ILP32D 等（psABI）、AAPCS64、SysV x86-64、Apple arm64（12.12）。调用方选指令时用"sp 加 0"标出调用时的 sp 并往它上面存实参，
    寄存器分配把它换成序言后的 sp、在帧底留出实参区；被调用方从进入时的 sp 读。
  - 语义验证：`tests/run-{riscv,aarch64,x86}.sh` 与 `tests/probe/`，与普通 rustc 的结果比对（12.9）。

## 11. 代码规矩

- **定义 = 一个结构体 + 一个 trait；注册只是一个操作**。按 op / 类型分派的做成注册表，查询做成持有借用的 `Ref` 句柄或类型视图。
- **方法写在定义该类型的 crate 里**，不给外部类型挂补丁式扩展 trait。pass 层查询 IR 的操作 trait（`ConstQuery`、`MemEffects` 等）是例外，只放公共查询。
- 一组函数总是传同样的借用时，把这些借用放进一个局部结构体，函数变成它的方法；不同情况各一个，不做大而全的工具类型。特殊结构体单独一个文件。
- 自由函数：重复的、跨文件用的一律收成方法；只在一个文件里用的私有辅助函数保留。mlirformat 不导出自由函数。
- **顶替，不新增**：新机制落地的同一提交删掉旧实现，不留两条路。行为只有一份答案：同一个问题不许各处各写一份。
- **算子功能的归属**见 12.17.4-1″；目标差异用类型参数见 12.20.2。
- 不开"视图"口子（见 6.4）。
- **分发按类型，不按字符串**：按 op、类型、种类选行为时用 op 类型、枚举、泛型或 trait，不写 `match` 名字、`name == ".."`、`starts_with`。
  读外部文本的入口可以认字符串，但只在入口转一次成类型或编号。做法按情况选，表用 functable 现成的：
  - 分支少，或编译期已知：枚举 `match`、泛型、trait；
  - 编号小而连续：每支一个类型用 `switch!`，每支一个函数或一项数据用 `JumpTable`（在 `const` 里建）；
  - 按 op 选行为：登记成表，用 op 编号取；
  - 不同类型放一个列表：`#[vtable]` + `Obj`。
- **改动的门槛**：代码质量类的改动（去重、整理）不许明显变慢；改分发方式以实测变快为准，没变快不提交。分发规则管新写的代码，已有的只改热的。
- 不用锁（见第 3 节）；不用 `'static` 能解决就不用；不用全局变量。
- 没有 `pub mod`（方言层例外，见 6.6）；`pub` 取最小一级；`macro_rules!` 不套属性宏 / 函数式过程宏。
- 不设试验开关：新做法直接写成唯一的路径，全部改动作为一个整体测；不好就改对或撤掉，不留开关。`scripts/quality/migration_check.py` 的 V6 数读取点，须为 0。

## 12. 现状与待办

只写现行设计、现状数字和没做完的事；做完的经过看 git 历史。章节号被代码注释引用，不重排。

### 12.1 op 源位置与报错

- `SsaCfg` 的 op 节点另存一个 `u32`：读入时 op 在源文本里的起点（字节偏移，同 `ParseError::offset`，起点含结果名）。不并进 `loc`：`loc` 是 IR 的一部分，
  源位置只是这次读入的事实；行列由工具按自己手里的源文本算。取用：`OpRef::source_offset()`。
- `PassError` 带一条或几条（出错的 op，原因）：`PassError::at(op)` / `also(op, 原因)` / `or_at(op)`（里层没指向 op 时才指向外层）。
  uno-opt 报 `file:line:col: error: <pass>: 原因`，`-verify-diagnostics` 逐条核对。
- 仍不指向 op 的：寄存器分配（错误来自 unoalloc）、规范化不收敛、与 op 无关的选项检查。

### 12.2 上游用例通过率

- 以 `~/unotest/run.py` 为准（上游 mlir23 / mlir22 用例与手写用例）。**2026-12-15，1c72f0a75：7621 / 9997**。
- 另有简易 lit `scripts/fixtures/upstream_run.py`（把上游 RUN 行里的 mlir-opt 换成 uno-opt）。
- 缺的大项：
  - 方言：spirv 未迁移（连带 `TosaToSPIRVTosa` 等）、smt；`sparse_tensor.coiterate`（上游 33 个 op 里唯一没做的）；
  - Presburger（IntegerRelation / Simplex / FM）：affine 的 fusion、tiling-validity、dma-generate 等依赖它；
  - `convert-gpu-to-nvvm` / `-rocdl` 的 all_reduce、`gpu-to-llvm` 的 sparse 运行时调用与 `async.execute`。
- **不做**（用户定）：PDL、OpenACC、OpenMP、transform 方言与 transform-interpreter（底层变换做成普通 pass）、mlir22 的旧格式、
  上游只为降到 llvm 而设的包装 op（`arm_sve.intr.*`，x86 IR op → `llvm.call_intrinsic`）。

### 12.3 中端优化（llvm 方言）

pass 在 `passes/dialects/llvm/`，流水线写在 `exts/rustc_codegen_mliruno/src/target.rs`。主要次序：

1. sroa → mem2reg → instcombine → 内联 → 常量拷贝消除，再清理、再内联一轮；
2. 函数属性推导 → 跳转穿透 → 浮点常量池 → switch 查表 → sroa / mem2reg / instcombine；
3. gvn → 尾递归消除 → 归纳变量 → 约束消除（越界检查）→ 范围检查拆分 → 完全展开 → 循环向量化（12.20）→ 展开与清理；
4. 重结合 → 循环判断外提（unswitch）→ licm → gvn → SLP → 循环旋转 → 除常数 → cse → 常量重算 → 栈着色；
5. 选指令（12.17.4-1′）→ 多余扩展消除（aarch64 / x86）→ 调度（12.10）→ 寄存器分配（12.5）→ 分配后窥孔（aarch64）。

约定：

- `llvm-sroa`（按字节切片，流水线用）与上游同名的 `sroa`（按类型字段拆）语义不同，并存，只共用布局 / 偏移 / 用途遍历（12.17.2）。
- `canonicalize` 保持上游语义；llvm 方言专有的化简登记在 `instcombine` 里。规则是独立的 `Rule<'a>` 单元（Root + BENEFIT），先后写在 BENEFIT 上，不写成长 if 链。
- 上游同名 pass（cse、licm、affine-licm、canonicalize）保持上游语义；更强的做法放在 `llvm-*` 专有 pass。
- 衡量与验收见 12.19。

### 12.4 目标文件与链接

已有：四架构 ELF、静态可执行文件、链接脚本、链接松弛、TLS（静态），见 8.2、8.3。没有：

- PIE（`ET_DYN`）、动态链接（`PT_INTERP`、`.dynamic`、PLT / GOT 动态重定位）、共享库的输出与读入，以及它们需要的 TLS 模型；
- DWARF：不生成 `.debug_*`，源位置（12.1）没有传到产物；链接器丢掉 `.comment`、`.debug_*`；
- Mach-O、COFF。rustc 后端因此不支持 `aarch64-apple-darwin`；

### 12.5 寄存器分配

- 分配器是 `unoalloc`（fork 自 regalloc2 0.15.2，魔改只在这里）：`Ion` 为缺省，`Fastalloc` 为 pass 选项 `fast`。目标是通用分配器：
  寄存器个数、长度、类型都动态，描述走 trait；接到 functable 并行的方向已定，还没做。
- O0 也用 Ion：2026-12-11 实测（sort O0 复制 200 份、约 3.6 万个函数，只跑寄存器分配），Fastalloc 墙钟 2.94–2.97 s，不比 Ion 的 2.82–2.90 s 快，产物多 63%。
  分配之后改 IR（建溢出读写、克隆类型）的开销抵掉了它的优势。
  2026-12-16 在 debug 短流水线上重测（9839ce9a6，已撤）：单 crate 编译合计 7.32 → 7.63 s，debug 产物慢一倍（对 LLVM 0.50 → 1.03）。
- 待做：拷贝两端的寄存器偏好（copy hint）。全量 kern 里寄存器搬运 10251 条，LLVM 6369 条；最简单的 `fn f(p) { *p }` 也多一条（710d0a8f4 之后入口拷贝没合并）。→ 5b。
- 待做：跨调用 / 按循环切分活跃区间、按块频率算溢出代价；目标是 regex 与 json 热循环里的栈读写（12.19）。

### 12.6 JIT

- 已有：代码缓存（8.5.2）、`JitEngine`（把任意 `Target` 写进 `Memory` 再装入）、出口与自定义前提（8.5.4），macOS aarch64 与 Linux x86-64 本机执行，Apple arm64 调用约定（12.12）。
- 待做：uno-runner（对应 mlir-runner）与运行时函数、宿主集成（8.5.3）、直接产出内存镜像的 `Target`。
- 待做：选指令前的排块（`llvm_lower.rs` 的 `layout_blocks`）只把以 `llvm.unreachable` 结尾的块当冷块，不看分支权重。出口的冷块因此夹在热路中间，
  快路每次都要跳过它。复现：`llvm.cond_br %溢出 weights([1, 2000]), ^exit, ^done`，两个后继都以 `llvm.return` 结尾，`^exit` 仍排在 `^done` 前，
  加不加权重产物都一样（三种 64 位架构）。改它会变动所有前端的产物，要单独跑分。
- 阶段 2 起与第 3 节冲突（8.5.2"冲突"），动手前要用户定。

### 12.9 测试与回归

- **build、test、bench、unotest、采样只由统筹跑**，其他会话只 `cargo check`；rustc 后端是独立 workspace，改它的人要自己在那里 check。
  写好直接提交报号，编不过由统筹发回主人修。测试命令由 `~/.claude/hooks/no-test.sh` 拦截。
- 回归项：四个成员 crate 的单测（`--no-fail-fast`）、unotest 全量、21 个 crate 的测试、算子集逐函数反汇编对拍、
  `exts/rustc_codegen_mliruno/tests/run-{riscv,aarch64,x86}.sh` 与 `probe/`、`scripts/link-check.sh`、`scripts/link-cmp.py`、`scripts/mc/compare.py`。
- unotest 用例随改动同时写：行为变化配 `test/pass/<pass>/` 一对用例，新校验配 `verify/` 下至少一个报错用例。上游同名 pass 的期望取自上游 mlir-opt，
  mliruno 专有 pass 手写，不许用自己编的 uno-opt 生成。
- 现状（2026-12-15）：21 个 crate 与基准提交 5e703634b 一致；hashbrown、libm 的测试中止（rc=134）、sha1_smol 因 openssl 构建脚本编不过，三个都是旧问题，未解决。

### 12.10 指令调度

- 寄存器分配前的块内表调度：`riscv-sched`、`aarch64-sched`、`x86-sched`（`transforms/{sched,riscv_sched,aarch64_sched,x86_sched}.rs`）。自底向上；
  到压力阈值时先挑降压最多的，再按原次序；延迟只决定可排时机，x86 标成乱序核、不看延迟。
- 调度表按 op 登记类别（纯运算 / 读 / 写 / 屏障）与延迟，**没登记的 op 报错**。延迟照 LLVM 里 rustc 缺省 CPU 的模型：riscv64 = SpacemitX60，aarch64 = Cortex-A510 + 读内存固定 4 拍，x86-64 = SandyBridge 一档。
- 读写边问别名层（12.17.2）：至少一边写、且不能证明不重叠才加边。
- 待做：分配后调度（LLVM generic 开了 PostRA）。

### 12.11 x86 后端

- `convert-llvm-to-x86` + `x86-regalloc`，SysV x86-64，只用基线指令。标志不进寄存器分配：读标志的 `cmov` / `setcc` / `jcc` 与产生它的比较之间只放 `mov`。
- **还没有达到可用**：x86_64 编 21 个 crate 的依赖，b1aff09f5 上还有 6 个编不过（crc32fast、foldhash、kern、libm、sha2、zmij）。
  内联汇编、TLS（Local Exec）、pause、pshufb 等之后已补，待核；sha256 一族没做。能编的 crate 用 qemu 跑自带单测：adler2、fnv、memchr、miniz_oxide、siphasher 与 LLVM 一致。
- 128 位向量内建按目标的 `vector_op` 查询出向量形式（5d5fcb11f）：memchr 59536 → 11671 条（LLVM 4989）。比目标宽的向量按目标宽度分段、固定移位在做。
- 另缺：`maxnum` / `minnum`、`atomicrmw` 的 and / or / xor / nand / 最值、被调方 `va_start` / `va_arg`。
- 32 位值的约定见 12.20.1。

### 12.12 Apple arm64 调用约定

- `LlvmToAarch64::darwin()`（`convert-llvm-to-aarch64{darwin=true}`），差别只在 `Conv`：栈上实参按自身大小紧挨着放；变参一律上栈（每个 8 字节，`i128` 16）；
  带 `zeroext` / `signext` 的窄整数实参由调用方扩展到 32 位，收到时不依赖对方扩展过；`x18` 不分配。测试：`tests/jit_darwin_abi.rs`。
- 待做：`x29` 始终指向有效帧记录（影响栈回溯）；Mach-O（12.4）。

### 12.13 校验

写法见 6.4。上游带校验的 1735 个 op（能导出 td 的 1855 个里）只缺 **transform 2 个**（不做，见 12.2；`scripts/verify/gap.py`，2026-12-16）。

- 已知没搬全的：`vector.contract` 只有 `ContractionOp::verify` 的前半（元素类型、索引映射、至少一对收缩维），收缩 / 批维映射配对、
  acc 与结果形状、组合方式与元素类型的搭配还没有；affine 的下标"是合法的维 / 符号"（要看 affine 作用域）各 op 都不查。
- 跨 op 的检查（ml_program 引用全局量的 undefined / 可变性 / 类型）归全局校验，不写进 op 约束。
- 上游 td 导不出的手工对照：linalg 具名结构化 op 已由 `#[mlir::linalg_named]` 统一生成；ArmSME 未逐个核对。

### 12.14 文字与二进制输出

`AsmText`（机器指令方言的 `.s`）与 ELF 已有。`.ll`（llvm 方言的 asm 形式）、emitc 的 C 源码、SPIR-V 二进制都还没有对应的 `Target`。emitc 方言与到 emitc 的转换已有。

### 12.15 llvm-mc 对照

`scripts/mc/compare.py --arch <x86|aarch64|riscv>`。x86 99.98%（apx 100%，2026-12）。aarch64 / riscv 的数字停在 2026-12-06（11.8% / 11.5%，
主要是系统寄存器 / CSR 名读不进），之后补过名字，没有重跑。

### 12.16 rustc 后端覆盖面

- MIR 直接建 SsaCfg op（`fnbuild.rs`），不经文本。缺的构造报"还不支持…"，要写明缺什么。
- 探测程序 `tests/probe/`（17 个，O0 / -O）在 riscv64、aarch64、x86_64 上与普通 rustc 结果一致（2026-12-11）。
- 待查：Rust ABI 里 ≤16 字节的聚合实参按指针传，与 LLVM 编的非泛型 core 函数互调时会错位；aarch64 的 `nand` / 最值 / 浮点 `atomicrmw`；
  标量局部直接用 SSA 值、不经栈槽（R40）。

### 12.17 访存事实、别名层、冗余

#### 12.17.1 访存事实

- **只有一套**：op 定义里声明的访存事实。`traits(..)` 里写 `Reads(地址, 值)`、`Writes`、`ReadsBytes(地址, 长度)`、`WritesBytes`、`Allocates` / `AllocatesScoped`、`Frees`、
  `ReadsAny` / `WritesAny`、`VolatileRead` / `VolatileWrite`、`Ordered(..)`、`AliasScopes(..)`；宏只生成数据 `MemAccess::ITEMS`，运行时由 `MemItem::accesses` 读字段。
- 表达不了的手写 `impl MemAccess` 并挂 `const ACCESS: Option<..> = Some(Self::mem_access)`；声明了 `CustomMemAccess` 却没挂，编译不过。
- 单参数的 `Reads(x)` / `Writes(x)` 只在 `x` 是缓冲区（memref / `!llvm.ptr`）时生效，张量自动跳过。
- 查询：`Dialects` 的 `MemEffects`。`NoMemoryEffect` → 空；声明了 → 声明的；`HasRecursiveMemoryEffects` → 并上内部；都没有 → 未知，按最坏情况。
- riscv / aarch64 的访存指令也声明（基址 + 字节偏移），供调度用。x86 未声明，`x86-sched` 因此把读写都当作可能重叠。

#### 12.17.2 地址模型与别名层

`mlirpass/src/analysis/alias/`，全仓库只此一份：

- 布局在 mlirformat 的 llvm 方言：trait `DataLayout`，实现 `LlvmLayout`（按指针位数）与 `MlirDefaultLayout`（上游 `sroa` 用）；字段偏移问 `LlvmStruct`，
  字节偏移问 `GEPOp`。目标的指针宽度是 mlirpass 的 `PtrWidth`。
- 地址分解、底层对象、用途遍历（`uses_of` / `root_alloca`）：看得穿 select 与块参数；偏移一律 `checked_*`，溢出即"不知道"。
- 机器层地址 `machine.rs`：帧对象、全局量、加减立即数。
- mliruno 专有 pass（`llvm-licm`、`gvn`、调度、向量化）读写之间问 `FuncAlias`；上游同名 pass 只读访存事实（12.3）。

#### 12.17.3 约束词汇

写在 `#[mlir::op(.., traits(..))]` 里（要上下文的写在 `verify(..)` 里，分界见 6.4），定义在 `mlirformat/src/traits/` 与 `src/verifys/`，一类一个文件；只一个方言用的在两者的 `dialects/<方言>.rs`，跨方言重名的加方言名作前缀。名字同 ODS，报错文字逐字照上游。

- 类型约束（`TypeConstraint`）：`I32(x)`、`I<32>`、`AnyMemRef(m)`、`VectorOfLengthAndType<3, I32>`、`LLVM_PointerInAddressSpace<3>`；ODS 的类型列表写成元组：`AnyTypeOf<(I32, F32)>(x)`。
  报错 "operand #k must be [variadic of ]…, but got '…'"，k 是全部 operand 平铺后的位置。
- 属性约束（`AttrConstraint`）：`I32Attr(m)`、`ConfinedAttr<I64Attr, (IntMinValue<0>, IntMaxValue<15>)>(x)`（元组 = 全都满足）、`AnyAttrOf<(I32Attr, I64Attr)>(y)`。先于类型查。
- 多字段：`AllTypesMatch` / `AllElementTypesMatch` / `AllShapesMatch` / `AllRanksMatch(a, b)`、`TypesMatchWith<X>(from, to)`。
- `verify(..)`：`HasParent` / `ParentOneOf(A, B)`、`SuccessorOperands(dest, args)` 等。
- 方言专有的写标记类型实现对应 trait；单独用时写 `AnyTypeOf<X>(..)` / `AnyAttrOf<(X,)>(..)`（带 `<..>` 的项宏才认作约束）。
- hasVerifier 的逻辑照上游 `verify()` 逐条写成 `Constraint`；每个方言一个 `test_verify.rs`。

#### 12.17.4-1′ 选指令：行为 `Select`

选指令是机器方言上的变换，只做逐个翻译；窥孔、合并、调度、分配是别的 pass。

- **行为 `Select<'a>`**（`behaviors/select/`）：源 op 用哪些机器原语表达，按具体 op 结构体实现一次，对目标泛型：`fn select<E: ISel>(&self, op, e: &mut E) -> bool`。
  直接拿目标的发射器，不另造上下文类型。`i128` 拆分、饱和、漏斗移位等与目标无关的展开都在这里。
- **目标只实现机器原语**（`ISel` / `FISel` / `ISelTarget`，在各自 `emit.rs` 的 `Emit` 上）。一个泛型驱动 `InstructionSelect` 按静态类型列表派发。
- Return / Call / Invoke / Resume / Unreachable / Trap 留在各目标：它们依赖 `Abi` 类型参数，公共层看不到；改成运行时值违反静态派发。
- riscv 的 arith 直降共用同一驱动（`ArithToRiscv`）。

#### 12.17.4-1″ 算子功能的归属

- 只属于某一个 op 的处理（选指令特例、fold、规范化）写成该 op 结构体上的方法，impl 放在 op 旁；
- 多个 op 共有的语义才抽成 `behaviors/` 下的 trait，由那一类 op 实现；
- 不在 behavior 或公共表里为单个 op 写分支（集中式大 match 即为违反）。

### 12.18 rustc 后端并行

后端缺省就是多线程，整个后端共用一个 `MultiThreadExecutor`（`MLIRUNO_THREADS` 只用于对比）。各 CGU 的 pass 与发射并行，本线程生成 IR、生成一个交一个；
CGU 内逐函数并行翻译，再按原顺序合并。rustc 缺省单线程模式下 `TyCtxt` 不能跨线程，翻译那一段只有 `-Zthreads=N>1` 时才并行。任务分派用原子量，不用锁。

#### 12.18.1 编译时间

- 相邻的按函数 pass（`Pass::per_function`）成组：每个函数只借出一次，组内依次跑完再归还。
- 定位手段：`MLIRUNO_TIME_PASSES=1` 每个 pass 打一行 `MLIRUNO_TIME\t<pass>\t<µs>\t<op 数>\t<函数名>`；
  `MLIRUNO_DUMP_DIR` / `_FILTER` / `_PASSES` 逐 pass 写 IR，`MLIRUNO_SKIP_PASS` 二分。
- debug（opt-level 0）走单独的短流水线（`passes_debug`）：只内联 alwaysinline，sroa / mem2reg / instcombine 各一次，再选指令、分配。
  2026-12-16 实测（7c2f45a46）：单 crate 编译用时合计 18.4 → 8.2 s（LLVM 5.0 s），sha2 1.34 → 0.31 s；debug 产物比原来慢 3.6 倍，仍比 LLVM 的 debug 快一倍。剩下的大头是 mem2reg 与寄存器分配。
- 待做：合并内容重复的 pass（release 里 instcombine 现跑十余次）；uno-opt 启动登记方言的耗时重新量（x86 编码串改在编译期解析之前约 19 ms，→ 73）。
- mliruno 自身的编译时间：op 宏只生成 format / verify / asmfmt / mcfmt 与访存数据，宏生成代码里每个 op 各单态化一份的东西只许变少（`migration_check.py` 的 X1、X2）。

### 12.19 产物速度

**优先级：产物速度 > 编译速度 > 调试速度**（用户定）。目标：release 产物快于 LLVM，**每项 ≤ 1.1×**（mliruno ÷ LLVM，小于 1 为更快）。

每个提交的产物只许 ① 逐字节不变，或 ② 量出来更快；修正确性的允许变，但不许顺带变慢。重构必须逐字节不变。代价模型、阈值类改动先实测再落地。

口径（数字与复现步骤见 `docs/zh-CN/src/benchmark.md`）：21 个 crate 的热点内核 + 36 个小算子，aarch64-linux 原生，和 LLVM 交替跑 5 轮取最小，带同一二进制的空对照；
同事的编译降级，后端文件前后指纹一致；校验和必须同 LLVM。

**现状（2026-12-16 00:47，7c2f45a46）**：几何平均 **0.964×**（同场 d30937e51 为 0.972）；同一对二进制 01:07 另一场为 0.985，跨场差约 2%，判断改动只看同场成对。全量 kern 里 2% 以内的差别可能只是布局位移，用单个 feature 重编排除。历史：12-13 2.12× → 12-14 凌晨 1.86× → 12-14 21:50 0.978×。超 1.1× 的：

| 项 | 倍数 | 原因与下一步 |
|---|---|---|
| regex | 1.54 | `epsilon_closure` 里执行过百万次的栈读写 81 条，LLVM 29 条：读出又原样写回、跨调用的值整段占寄存器或溢出（12.5）；常量标志没线程化（d30937e51，待测）；`set.len` 一类要按内存 SSA 的部分冗余消除 |
| json | 1.30 | `BTreeMap::insert`：入口整块复制 Value（memcpy 转发链开关 CPY*）、栈帧是 LLVM 两倍、溢出槽约 380 字节；实参拷贝被地址折叠绕过（710d0a8f4，待测） |
| op_sdiv_const | 1.21 | LLVM 每圈 8 个元素、累加走向量。试过把乘 3 拆成移位加减（07d93fa75），本机慢 6%，已撤（c2548c189）：M5 上乘法不是瓶颈 |
| sha1 | 1.18 | Ch / Maj 的位运算形状、取消息块的 ldp（开关 CHSEL、XORFACT、TRUNCPAIR、PREPAIR、LDPW） |
| deflate | 1.14 | `compress_inner` 还留着 19 处越界检查（LLVM 一处没有）；栈读写 175 处，LLVM 42 处 |
| map | 1.14 | hashbrown 插入环；开关 LOADPTR、JT2 等待测 |
| sort | 1.12 | 分区循环的后变址（开关 POSTREB、PHITR） |
| ryu | 1.11 | 常量物化、同一比较重复测（开关 REMATNCD、CSETRT） |

另：逐道拼的向量化比只交错 ×4 慢约 60%，代价模型低估了拼道的代价（op_struct_aos 1.70，已撤 d66dbd036）。编译速度（7c2f45a46，7 轮，最快 / 中位）：21 个 crate release 1.03× / 1.02×，debug 1.12× / 1.28×；单 crate 几何平均 release 1.3×、debug 1.6×。编 mliruno 自身见 `docs/zh-CN/src/benchmark.md`。


待办：小于 8 字节的常量长度复制（3 / 5 / 6 / 7 字节）在 x86 / riscv 仍调库函数——中端不再拆成不重叠的段（7a46cadc6 照 LLVM 删 ODDCPY），
选指令按重叠读写展开要目标提供窄读写（`ISelTarget::narrow_kind`），目前只有 aarch64 实现。

### 12.20 自动向量化

`llvm-loop-vectorize` 与 `llvm-slp-vectorize`，目标 aarch64（NEON）与 x86（SSE2），riscv 不加（rv64gc 无 V）。做法照 LLVM：

- 放在归纳变量、约束消除、完全展开之后，普通展开之前。不原地改循环：前置块后新建"次数检查 → 向量循环 → 收尾"，原循环留作余数；不合法就什么都不建。
- 读写用 `FuncAlias` 证明不重叠；宽度 = 128 ÷ 最宽道宽，窄值用短向量；交错份数按道宽算。没有对应向量指令（i64 mul、u128 高半）时只交错。
- 浮点做有序归约，不重排（rustc 不给 reassoc）。
- 目标查询：`ISelTarget::VECTOR_BITS` 与 `vector_op(VecOp, 道宽, 浮点) -> bool`，静态派发。
- 中端新产出的 IR 形状，先确认选指令认得。
- 没做：if-conversion、宽于 128 位、动态下标。

#### 12.20.1 32 位值的寄存器约定

照 LLVM：aarch64 上 i32 及更窄的值放 W 寄存器，**高位不定义**；真正需要 64 位时才显式扩展，或用带扩展的寻址 / 运算形式（`[x, w, sxtw]`、`add x, x, w, sxtw`）。
riscv 保持符号扩展（LLVM 在 riscv64 上也是如此）。

- 由公共 trait `HighBits` 的关联常量表示：aarch64、x86 为 AnyExt，riscv 为 SignExt。
- 比 32 位窄的比较、除、算术右移先扩展；`trunc` 不出指令；窄取数用零扩展，只被 `sext` 用到时用符号扩展。
- 多余扩展由 `behaviors/bits` 的已知位 + `aarch64-ext-elim` / `x86-ext-elim` 消掉；llvm 层不做。
- x86 已翻转（3eb42f5b2、ab01f8a16、7307e95fa）：14 个能编的 crate 总指令数 −2.4%，没有新增编不过的。8 / 16 位比较直接用 `cmp r8, r8`。

#### 12.20.2 目标差异用类型参数

目标 / 变体的差异（XLEN、x86 的 16 / 32 / 64 位模式、指针宽度）一律做成类型参数：`Riscv<Rv32>` / `Riscv<Rv64>`、`X86<Bits64>`、`P32` / `P64`。
差异方法由各具体类型实现，公共部分写一次；不新增 `is_32`、`xlen == ..` 这类运行时开关。op 结构体本身不带类型参数：由方言按模式注册各自的 op 集合，IR 名只有一个。

### 12.21 shard-partition

上游 `-shard-partition`：按 `shard.shard` 标注把函数改写成单设备上的 SPMD 形式。`passes/dialects/shard/partition.rs`，锚在 `func.func`。

- 行为 `Partition<'a>: Op<'a>`（`behaviors/partition/`）：各 op 自己实现，静态登记。写入口 `Partitioner` 只开放建 op、查 grid、重分片，op 不碰 `SsaCfg` 的可变接口。
- 上游的两种通用实现做成两个函数，由 op 一行转调，不做 blanket impl。没登记的 op 由 pass 全复制，这是 pass 的规则。
- 已有 arith、linalg、tensor、tosa、bufferization 与重分片。sharding-propagation 没做，以后另开 trait。

### 12.22 panic 展开

- 前端生成 `invoke` / 清理块 / `landingpad`（`rust_eh_personality`）；后端按最终帧布局给 CFI，mlirtarget 写 `.eh_frame` 与 `.gcc_except_table`。aarch64、x86-64、riscv 都已实现。
- **缺省关**：`MLIRUNO_UNWIND=1` 打开。关着时 catch_unwind 恒返回 0，任一测试 panic 会中止整个二进制。
- 缺省打开的条件：21 个 crate 的测试（含 should_panic）与 LLVM 一致，且不 panic 的路径产物不变或更快。

### 12.23 代码质量

问题清单 `~/.cache/mliruno-share/quality.md`；迁移进度由 `scripts/quality/migration_check.py --gate` 数，基线 `baseline.json` 只许变少。未完成：

- U1 剩 16 处（名字像常量小工具、语义不同的函数）：收还是排除，待用户定。
- x86 指令按宽度拆开的族合成一个 op、宽度做枚举字段（J23）：add / sub 已试点（a2382a7d0），扩到全部在做。
- U8b 剩 5 处：transform 约束里按名字判 op，方言不做，留着。
- registry 里每个 op 无条件单态化的包装（X2）剩 8 处。
- 超长函数：`memref_to_llvm` 的 `one`、`loop_vectorize` 的 `analyze`、`inline_call`。
- 核心后端的单测仍少：`behaviors/select`、`regalloc.rs`。
- `memref.subview` 的动态大小个数与静态数组对不上时校验器没拦住，`canonicalize` 会崩：应在 mlirformat 的 `SubViewOp` 校验里报错。
- `passes/conversions/memref_to_llvm.rs` 的 `one` 逐个试 op 类型，还按名字前缀判断方言，应拆成规则。
- `MachineOp` 的实现很多只写一句 `plain_operands() -> true`，可以改成登记时给出。
- `behaviors/select/intr.rs` 开头关于 `ctpop` 的说明已过时：aarch64 的专用规则在 `llvm_to_aarch64/intr.rs`；x86 还没用 `popcnt`。
- MLIR 缺省布局下，`i24` 一类的数组算总大小时步长是 4 字节，`getelementptr` 与 `transforms/sroa.rs` 按 3 字节算，两处不一致。
- riscv 选指令不认 `llvm.intr.threadlocal.address`（fastrand 编不过）。

### 12.24 常量存数值（T43）与类型驻留（T45）

最高优先级：影响编译与调试速度。每步产物逐字节不变，编译时间不慢于前一步。

#### 12.24.3 T43 常量存数值

- 设计：`Attribute::Int` 存 `IntBits`（小整数内联，大的装箱）、`Float` 存 `FloatBits`、`DenseArray` 存 `Box<[i64]>`；文本只在解析与打印时转换。
  读整数只有 `int_at` / `int_own` / `as_i64` / `as_bool` 与数组的 `ints` / `dense_ints`；pass 层经 `ConstQuery` 读、`IrBuild` 建。
- 打印规范化：不带类型的十六进制 / 前导零整数、能往返的浮点常量改打十进制，同上游。
- 状态：已完成（U2、U3c–e、U4 为 0，其余个位数）。

#### 12.24.4 T45 类型驻留

- 句柄 `Ty(u32)`、`Attr(u32)`、`Sym(u32)`：`Copy + Eq + Hash`，**不实现 Ord**（编号受调度影响，不能进产物顺序）。句柄相等 ⇔ 结构相等。常用类型预置固定编号。
- `Interner`：`Context` 持有，`SsaCfg` 与它的 fork / 借出的子 IR 共享同一份。**无锁**，只用原子量：
  - 数据放只追加、不搬家的分块数组，编号即下标；先写数据再发布；
  - 查重用开放寻址哈希表链：表过半满就 CAS 挂上两倍大的新表，旧项不搬；去新表之前先封住查找在旧表里停下的空槽，防同一值落进两张表；
  - 没有等待循环；两个线程同时驻留同一新值时允许编号空洞。unsafe 只在这一个文件。
- 步骤：
  - 完成：S0–S2（驻留表、`SsaCfg` 共享、存储改 `Ty`）、S3a（`from_op` 取代 `TryFrom`）。
  - 完成 S3b：全部方言的 op 结果字段改 `Ty`（2026-12-16 01:38，2bc5d5857）。
  - 完成 S3c：带 `Materialize` 的 14 个常量类 op 的字段与 `materialize` 改收 `Ty`（4c3f21295、17923c1f7、1f82e295f、cd4487b32）；op 宏删掉结果字段存 `Type` 的分支，写 `Type` 直接报错（3652ccb7f）。
  - 完成 S3d：`Op::state(itn)` 当场驻留，`Reg` 直接出 `Ty`（e9e318aa6、434578de7，73）；按名字建 op 只收 `Ty`，`ResultTy` 删除（d68e127b0、1c3bf81a5，6e0c4d）。S3 全部完成（2026-12-16）。
  - 进行中 S4（6e0c4d）：pass 层不再深拷贝、结构化比较类型。门槛 U6a 302→180、U6b 338→130、U7 155→84（2026-12-16 03:50）；剩下多是要存起来的类型（结构体字段、`Vec<Type>`、返回值），逐处改存句柄；方言约束里传 `&Type` 的二十多处最后单独定。
  - 完成 S4a 换底（2026-12-20，ad37bf）：`Ty` 的正本改为浅的 `TypeData`（子类型、属性、名字都是句柄），驻留表每项带同编号的旧结构化 `Type` 缓存（`TyEntry`），`legacy_type` 仍是 O(1)；`legacy_ty(&Type)` 逐层转成 `TypeData` 再浅查，标量预置类型不查表；新增 `Interners::ty(TypeData)` / `ty_data(Ty)`。unotest 10022 例 uno-opt 输出与 rustc 后端 kern 31 个 crate（release、debug）目标文件逐字节不变，编译时间不慢。下一步 S4b：调用点从 `legacy_type` / `legacy_ty` 迁到 `ty_data` / `ty`，迁完删缓存。
  - 待做：S5 属性驻留；S6 op 名改按编号比（`is::<T>()` 比编号，删 `Operation.name`）；S7 剩余 `Str<'a>` → `Sym`，删 `'a`。
  - S4 规矩：
    - 比较类型只许比句柄 `ValueRef::ty_id()`（U7 的正则继续抓 `.ty() ==`）；`ty() -> &Type` 只用来看结构，只借用。
    - 建 op、改类型、加块参数都传句柄；不再新增 `.ty().clone()`。
    - `set_ty` / `add_arg` / `insert_arg` / `forward` / `set_result_type` / `set_arg_type` 只收 `Ty`（7724f286b）。
- S5 属性驻留（定稿 2026-12-16，6e0c4d 做）：
  - 现状（2026-12-16 06:30）：S5a（驻留表、groups 编译期算好）、S5b（properties 按槽位存值、名字按 kind 查、通用格式有序打印）完成；宏给每个字段生成 `<字段>_of` 单字段读取，别名层 / simplify_cfg / inline 已改用。S5c / S5d 暂缓：属性相关只剩编译时间约 3–4%，而 Load / Store / GEP / Call / LLVMFuncOp 字段改 `Attr` 要动上千处。
  - 动机（rel-prof-1216d，单线程 regex_lite）：`PropValue::from_attr` 累计 7.8%、`Operation::groups` 4.7%、`Operation::prop` 2.5% + memcmp 2.1%（按名字找属性）、别名层为读一两个字段整个 `get::<GEPOp>()` 约 6%；`Type::clone` 自身只剩 0.6%，S4 剩下的 U6 改为碰到再改。
  - 存储：
    - `Attr(u32)` 句柄已有；`Interners` 加一张属性表（同类型表：先以结构化 `Attribute<'static>` 驻留，`legacy_attr(Attr) -> &Attribute`、`legacy_attr_id(&Attribute) -> Attr`）。`Attribute` 只派生了 `PartialEq`：浮点已存位（`FloatBits`），补派生 `Eq` / `Hash`（或手写按位的哈希），NaN 按位相等，与驻留的"相等 ⇔ 同句柄"一致。
    - `Operation` 的 properties 与可丢弃属性都改存 `(Sym, Attr)`：名字是驻留的字符串句柄，比名字比 4 字节。properties 按 op 宏的槽位次序存（`Op::SLOTS` 里属性槽的序号），宏生成的 `from_op` / `state` 按序号直接取放，不再按名字找；按名字的 `prop(name)` 留给通用路径（解析、打印、未登记的 op），先把名字驻留成 `Sym` 再比。
    - `operandSegmentSizes` / `resultSegmentSizes` 不再当属性存：读入时就转成 `Operation` 已有的 `group_sizes`，`groups()` 不再按名字找属性；打印通用格式时由 `group_sizes` 写回（产物文本不变）。
  - op 结构体字段：
    - 存原样属性的字段（`Attribute<'static>` / `Option<Attribute<'static>>`）改存 `Attr` / `Option<Attr>`，`from_op` 只拷 4 字节；读结构经 `itn.legacy_attr(a)`，同 S3 的类型。
    - 解码成 Rust 值的字段（`bool`、枚举 `Cases`、`String`、`OverflowFlags`、机器方言的立即数等）照旧解码，但 `PropValue::from_attr(Option<Attr>, &Interners, &Slot)` 改收句柄。热的几种（`bool`、枚举）以后可按句柄缓存解码结果，这一步不做。
    - `PropValue::to_attr` 改出 `Attr`（`state(itn)` 手上已有驻留表）。
  - 别名层的 GEP：`decompose` / `uses_of` / `loc_at` 只读基址、常量下标、元素类型，改用按槽位序号取单个字段的读法（`Operation` 上按序号取 property），不 `get` 整个结构体；同理 `CondBr` 读条件和两个去向。
  - 并发：属性表与类型表同一个无锁 `Interner`，不加锁；编号不进产物次序。
  - 分步（每步都编得过，产物逐字节不变）：
    - 完成 S5a（2926f8179）：属性表与 `Attr` API、`Attribute` 的 `Eq` / `Hash`；`from_op` 的分组按编译期组数直接从 `group_sizes` 算（通用格式读入后 `regroup` 已整理好分组，快路径总命中）。
    - 完成 S5b-1（054468b25、c6a8b4f64、f8e181240）：读接口换成最终形态 `prop` / `attr` / `prop_or_attr(itn, name) -> Option<&Attribute>`、`prop_list` / `attr_list` / `has_attr` / `same_attrs`，读者全部改过去，存储未动。
    - 完成 S5b-2（29f834267；写入方先迁 9a19f4cd9、c821ee14b、36f51d75d；分段属性暂留在末尾、读入时槽位表外的名字报错、`<{..}>` 按名字有序打印）（统筹 12-16 定）：properties 不存名字，按槽位次序存值 `SmallVec<[Option<Attr>; 6]>`（`Attr` 带 NonZero 空位，`Option<Attr>` 4 字节，多数 op 不分配）；名字从槽位表取：各 op 的槽位表注册时按 op 编号登记进驻留表（`Operation` 不存指针），`prop(itn, name)` 按 kind 取槽位表再按名字找；宏生成的 `from_op` / `state` 静态知道 `Self::SLOTS`，按序号取放。可丢弃属性存 `(Sym, Attr)`、保持写入次序。segment 属性不再存（读入时转 `group_sizes`，打印通用格式时在名字排序的位置由 `group_sizes` 写回）。通用格式读入时 properties 里出现槽位表没有的名字报错。
    - S5c `PropValue` 改收 / 出句柄；宏生成的 `from_op` / `state` 按槽位序号取放。
    - S5d 方言 op 的 `Attribute` 字段改 `Attr`（同 S3b，按方言分批）；别名层、simplify_cfg 的按字段读法。
  - 定了的两点（统筹 12-16）：
    - 属性名 S5b 就换成 `Sym`（存储已是 `(Sym, Attr)`，名字留 `Str<'a>` 等于多维护一种形态）；`'a` 的删除仍归 S7。
    - 没有"未登记的 op"（禁止 allowUnknownOperations，未注册 op 解析即报错，test 方言经 Plugin 注册）：通用格式读入的也按槽位次序放 properties；properties 里出现槽位表没有的名字一律报错（同上游 verify 的 unknown property）。可丢弃属性保持写入次序（打印逐字节一致），按 `Sym` 线性找，不排序。
  - 约束：驻留表只用原子量、不许锁；S5a 先量驻留后 regex_lite 单线程编译时间（基准约 2.4 s），确认驻留本身不拖慢再往下；每步产物逐字节不变，主 workspace 与后端都 check 过再提交，大窗口按目录拆、提前通知。

- 验收：U6–U8 归 0 或进白名单，`<'static>` 只剩白名单。

#### 12.24.5 编译时间记录

mliruno 自身的编译时间见 `docs/zh-CN/src/benchmark.md`。2026-12-15 查到的大头：宏给每个 op 生成一份稳定排序（7519 份），收成一份；x86 方言注册拆成小函数；
x86 编码串由 op 宏解析成常量，只写与空行不同的字段。

### 12.25 成批借出与解析提速（2026-12-20）

- 起因：按函数的管线里，借出 / 归还原来整个在一个线程上，30000 个函数时占 pass 阶段墙钟约六成，其余线程在等。
- 做法：`lend` 拆成只读的 `lend_plan`（检查、遍历、记下要搬的 op / 值 / 块 / region）与独占的 `lend_planned`；`lend_many` 让各线程同时把各自的项
  从父 IR 的四张表搬走，每项只搬一次（`Slab::move_many` / `Row::collected`）。`ssacfg/raw.rs` 的 `RawSlab` 给每个槽一位原子认领位，取之前先认领，
  对外接口是安全的（两个线程取同一项只有一个取到）；**ssacfg 里的 `unsafe` 只在这个文件**。
- 解析：预扫别名定义按 8 字节找行首的 `#` / `!`；跳过 region 在 aarch64 上按 16 字节成块跳（`scan.rs`，**解析、打印里的 `unsafe` 只在这个文件**，其它架构原地返回）。
  属性经 `PropValue::to_attr_id` / `Interners::ext_attr_id` 直接给驻留句柄。
- 量得（`canonicalize,cse`，相对改前，多线程总时间；产物逐字节相同）：

  | 机器 | 10000 个函数 | 30000 个函数 | 单线程 |
  |---|---|---|---|
  | Apple Silicon 18 核 | −47% | −49% | −11% |
  | i5-14600K 20 线程（Linux，glibc） | −38% | −29% | −9% |
  | Ultra 9 285K 24 核（Linux，机器不空闲） | −44% | −45% | — |

  执行的指令数各档少 6–9%。核全占满且带超线程时 CPU 总时间多 10–17%（同时在干活的线程由约 7 个变成约 11 个，超线程互相拖慢；
  不是多干了活）；给借出设线程上限试过，省不了 CPU、只拖慢墙钟，没有采用。静态链接 musl 的构建多线程下慢近 10 倍（分配器），与本项无关。
- 没做：归还（`unlend`）仍在一个线程上；每函数独占存储行（借出不必搬）只是设想。

### 12.26 规则导出与 Lean 检查（2026-12-20）

- 建 `Canonicalize` 时环境变量 `MLIRUNO_EXPORT_RULES=<文件>` 设着（诊断，第 3 节），规则每生效一次往文件追加一行 JSON：规则名、改写前后的表达式
  （`behaviors/rewrite/export.rs`；文件由 pass 持有）。`scripts/verify/rules2lean.mjs` 把它转成 Lean 4 定理（目标精化源，`bv_decide`）并检查。
- 语义：值是（是否 poison，位向量）；溢出标记不成立、移位越界、除以 0 给 poison。指针按 64 位整数；没建模的 op 当未解释函数。
- 现状：instcombine 语料 76 条记录 → 69 种形状：证出 57、失败 0、待定 12（指针、块参数、展开层数到头）、跳过 3（undef、浮点）。
  手写证明 `Mliruno.lean` 15 条、`Fix.lean` 5 条（重结合的溢出标记修正）。
- 由它查出并修正：`(x op C1) op C2 → x op (C1 op C2)` 原来保留外层的 nsw / nuw，不成立（i8 add nsw 反例 x=-116、74、89）。
  现在外层带标记时新建 op，add / mul 两层都 nuw 才保留 nuw。unotest：`llvm-instcombine/reassociate-{drops-outer-flags,keeps-nuw}`。
- 待定的 12 条要靠给指针 / 块参数建模才能定；CI 里没有接 Lean。

### 12.27 uno-opt 缺省用 mimalloc（2026-12-21）

- 起因：采样（30000 个函数，`canonicalize,cse`）里系统分配器占忙碌 CPU 约两成，多线程下尤其重。
- 做法：根包特性 `mimalloc` 改成缺省开，`uno-opt` 以它作全局分配器；`--no-default-features` 关，关掉后与原来完全相同。
  只影响 `uno-opt`：库与 rustc 后端的分配器由宿主程序定，后端对 `mliruno` 的依赖写 `default-features = false`，不编它。
  Miri 调不了 C，Miri 下不换。版本钉在 `=0.1.52`。
- 量得（开对关，墙钟，产物逐字节相同）：

| 机器 | 多线程 | 单线程 | 峰值内存 |
|---|---|---|---|
| Apple M 系列，18 线程（编进去） | −12% | −7% | +14% |
| x86_64 Linux glibc 2.43，24 线程（预加载系统的 mimalloc 3.2，机器当时很忙） | −13% ~ −17% | −6% | +26% |
| 同上，8 线程绑大核 | −18% ~ −26% | | +14% |

  同一台 Linux 上 jemalloc 5.3 是 −8% ~ −11%、内存 +12%。
- 代价：峰值内存多一到两成，线程越多越多；构建要 C 编译器（mimalloc 是 C 写的），交叉编译得有目标的 C 工具链。
- 没做：Linux 上没有量编进去的版本（上表是预加载）；musl 静态构建多线程慢近 10 倍的问题（12.25）换了它会不会好，没量；
  `uno-mc` / `uno-ld` / `uno-readelf` 没换（没量过）。按函数的区域分配（少分配，而不是分配得更快）只是设想。

### 12.28 架构方言开关（用户 2026-12-21 定）

- 特性 `dialect-x86`、`dialect-aarch64`、`dialect-riscv`，**缺省全不开**，用到哪个点名哪个（cargo 的特性名不许有冒号，所以不是 `dialect:x86`）。
  `mlirformat` 定义，`mlirpass`、`mlirtarget`、`mliruno` 同名逐层转发；rustc 后端三个全开。
- 开关管住：方言本身、选指令、窥孔、扩展消除、调度、寄存器分配、`VectorToAmx`；`LoopVectorize` / `SlpVectorize` 要有 x86 或 aarch64。
  `arm` 方言（neon / sve / sme 的 IR op）不归它管。
- 公共代码不许无条件引用这三个方言：引用处加 `#[cfg(feature = "dialect-*")]`，新加架构专属的模块、导出、`uno-opt` 的 pass 同样加。
- mlirtarget 的 ELF 写出、链接器、`reloc_name` 各架构常在，只有用到方言 fixup 名字的重定位表项随特性走。
- 改到这些地方，要分别 check：都不开、各开一个、`--all-features`（加 `--tests`）。缺省特性下架构用例不编也不跑。
