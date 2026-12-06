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
- 兼容方式：所有解析、翻译、pass 的接口都接收一个执行器参数（泛型 `Executor`），库内不自行选择执行器。
  直接在原签名上加执行器参数，不另开 `_in` 之类的并行版本。
- 只有入口（如命令行工具的 `main`）才选择具体的 `ThreadSingle` / `ThreadMulti`。
- 例外（用户批准）：mlirformat 的六个格式 trait 不带 `Executor`，以便做成 `dyn`；格式层的并行放在 `SSACFG` 层的入口函数，由它接收 `Executor`（见 6.2）。
- 全仓库使用 **std**，不再支持 `no_std`。
- **禁止使用锁**（`Mutex`、`RwLock` 等）。
- 原子操作（`AtomicUsize` 等）**尽可能不用**；确有需要时逐个特殊处理，先与用户讨论再加。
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
- 提供基础 trait：`Op`、`Dialect`、`TypeTrait`、`AttrTrait` 等。op trait 与 dialect trait 都定义在 mlircontext。
- IR 的原始数据也在 mlircontext（借鉴旧 mlircontext 的 `data.rs` / `values/`）：id（`OpId`、`ValueId`、`BlockId`、
  `RegionId`）、`Str`、原始类型枚举 `Type`、原始属性枚举 `Attribute`、`NamedAttr`、常量、affine 等。
  结构化的类型 / 属性分别实现 `TypeTrait` / `AttrTrait`（trait 名带 `Trait` 后缀，避免与原始枚举 `Type` 重名）。
- `Op` trait 带两个静态字符串：`NAME`（op 名，不含方言前缀）与 `DIALECT`（所属方言命名空间）。
- `Dialect` trait 只带方言级信息（`NAMESPACE`）；op 注册表与查找在 mlirformat（见 6.3）。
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
并行放在 `SSACFG` 层的入口函数：它接收 `Executor`，把 op 分批并行，每个 op 调用已注册的单 op 格式实现。

```rust
pub trait IRParse {
    fn ir_parse(ctx: &Context, src: &str) -> Result<Self, ParseError> where Self: Sized;
}
pub trait IRPrint {
    fn ir_print(&self, ctx: &Context) -> String;
}
// AsmParse / AsmPrint：asm_parse(&str) / asm_print -> String
// MCParse  / MCPrint ：mc_parse(&[u8])  / mc_print  -> Vec<u8>
```

`mc_print` 的签名**暂未定死**：mlirtarget 只做容器（布局、符号、重定位、文件头），单条指令编码交给 `MCPrint` / `AsmPrint`，
所以遇到符号 / 标签引用时，`mc_print` 需要产出位置无关的字节外加一组 fixup（偏移、符号、种类），由 mlirtarget 布局后回填。
具体签名与 mlirtarget 一起和用户确定。

### 6.3 SSACFG

mlirformat 还提供结构体 `SSACFG`，它定义了整个编译器的基调：
mliruno 中**所有** IR 分析与操作变换都基于 `SSACFG` 进行。

`SSACFG` 借鉴 MLIR 原有的分层，包含以下概念：

- operation
- dialect
- region
- basic block（基本块）
- attribute
- type

#### 结构（借鉴旧 mlircontext 的 `SSA`）

- operation / value / block / region 各存一张按段分配 id 的表，互相用 id（`OpId`、`ValueId`、`BlockId`、
  `RegionId`）引用；value 记录定义处与全部使用（use-def）。
- op 节点存无类型的 `Operation`（名字、平铺的 operand / result / successor / region、各分组大小、属性、loc）
  加上它在 block 中的前后链接。
- 新 op 由 `create(name, OperationState)` 建立；结构化 op 用 `get::<T>()`（经 `TryFrom<&Operation>`）取得，
  `is::<T>()` 按 `T::DIALECT.T::NAME` 比对。
- 并行基础：每个 `SSACFG` 在自己的段里分配新 id；`fork` / `absorb`、`lend` / `unlend` 让 IR 分开构建、
  分开修改（可在不同线程），合回时 id 不变。

#### 方言与 op：运行时注册

- **`Operation` 是通用结构，存放所有 op 的通用数据**；写入和写出 `SSACFG`（解析 / 打印）的过程都只操作 `Operation`。
  结构化的 op 结构体服务于后续的 mlirpass。
- 注册表在 mlirformat：`DialectRegistry`（`Dialect` 的扩展 trait）提供 `register_op` / `lookup`，`OpTable` 按 op 名存
  `Box<dyn RegisteredOp>`，取出直接可用；`lookup` 按完整 op 名匹配方言前缀后快速查找。
- 方言通过**运行时**的 `register_op` 操作注册 op，而不是编译期固定。注册的是**类型**：`dialect.register_op::<AddOp>()`。
- 方言实现 dialect trait；op trait 只能注册给 dialect trait（op 只能注册到某个方言里，不存在脱离方言的注册）。
- **operation 是 op 的原始状态，没有类型可言**：`SSACFG` 中存放的是无类型的 operation。
  `Operation` 定义在 mlircontext；`Op` trait 以 `for<'o> TryFrom<&'o Operation>` 为超 trait，编译期强制。
- 所有结构化的 op 类型结构体都实现 op trait，并且**必须实现 `TryFrom<&Operation>`**：
  从借用的 operation 转换成具体 op 结构体，不匹配则转换失败。
- `register_op` 注册给方言的内容是 **op 结构体本身**。op 结构体 `#[derive(Default)]`，内部字段 `pub`，
  通过 `Default` 加字段赋值来构造、修改和拷贝。
- 结构化 op 修改后如何写回 `SSACFG`：待定，在实现过程中确定。


### 6.4 不含 verify

verify（校验）**不是** mlirformat 的功能，这个概念在 mlirformat 中彻底删除：
不提供 verify 相关的 trait、方法、类型或错误（沿用原 mlirformat 设计时，原 `Op` / `Registry` 上的
`verify`、`verify_regions`、`verify_type`、`verify_attr`、`VerifyCx`、`Invalid` 等一律不搬）。
verify 以后会放到别的 crate，归属暂不考虑。

### 6.5 IR 的范围

mliruno 体系下 IR 的范围比 MLIR 大得多：机器码本身、平台特殊的代码，也都属于 IR。
**IR 本身就是汇编**，所以 IR 除了 `IR`（IR 文字模式）之外，还要实现 `Asm`（汇编 / 压缩指令模式）
和 `MC`（机器码 / 字节码模式）。

## 7. mlirpass

mlirpass 负责 **IR 变换**，包括任意形态的变换（在 6.5 所述的整个 IR 范围内，基于 `SSACFG` 进行）。

### 7.1 Pass

- 每个 pass 本身是一个**结构体**。
- `PassManager` 和每个 pass 都实现 `Pass` trait（`PassManager` 自身也是一个 `Pass`，可以嵌套）。
- `Pass` 的执行要支持**原生并行**：按第 3 节，接口接收 `Executor`，由入口决定单线程或多线程。
- 并行方式是**按 op 嵌套并行**（类似 MLIR 的嵌套 pass 管线）：pass 锚定在某类 op 上，对每个这类 op 的实例并行执行。

## 8. mlirtarget

mlirtarget 负责**输出**：通过 trait 和目标约束条件，把 IR 输出为目标内容，例如：

- ELF 可执行文件
- `.o` 目标文件
- EmitC（C 源码）
- SPIR-V
- x86 等平台机器码

### 8.1 分工：只做容器

- **单条指令的编码全部交给各 op 自己的 `MCPrint` / `AsmPrint`**，mlirtarget 不参与指令编码。
- mlirtarget 只做**容器层**：节 / 段布局、符号表、重定位、文件头、模块头、文件组织等指令之上的结构。
- 容器输出应尽可能做成**流式**，并与并行（第 3 节 execute 架构）配合。
- 输出端**可回头改写（seek）**：先写占位的文件头，各块编码完成即按顺序写出，最后回头修正文件头等全局字段。
- 依赖 moremath 新增的**按顺序回调 / 流式执行接口**（见第 9 节），做到编完一块写一块，不必把整个输出留在内存。
- 切块粒度：**按函数切**，每个函数是一个任务；函数内部还可以再派发子任务（moremath 的概念，见第 9 节）。

## 9. moremath

moremath 就是现有的 moremath（`~/mliruno-bak/crates/moremath`，0.2.3：bf16 / f16 / tf32 / u1 / u4 / i4
等标准库之外的数值类型、位模式、IEEE 舍入与转换），在此基础上沿用。
- 随全仓库改为 std，不再 `no_std`。
- `Executor` 还会做较多扩展，首先要新增**按顺序回调 / 流式执行**接口：任务并行执行，结果按任务顺序逐个交给回调，
  不必等整批完成、也不必一次性收集成 `Vec`。
- 任务内部可以**再派发新的子任务**，交给执行器调度，避免某个大任务卡死单个线程（例如一个超大函数）。
