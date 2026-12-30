# 三种模式与 op 宏

既然 IR 就是汇编，一个 op 就可以用三种模式读写：

| 模式 | 含义 | 解析 | 打印 | 聚合 |
| --- | --- | --- | --- | --- |
| IR | IR 文字（MLIR 风格） | `IRParse` | `IRPrint` | `IR` |
| Asm | 汇编 | `AsmParse` | `AsmPrint` | `Asm` |
| MC | 机器码 / 字节码 | `MCParse` | `MCPrint` | `MC` |

每个聚合 trait 对同时实现两半的类型做 blanket impl。一个类型通常实现多种模式，所以方法名带模式前缀
（`ir_parse`、`asm_print`、`mc_print`……）。它们都接收 `Context`。

```rust
pub trait IRParse<'a> {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError>
    where Self: Sized;
}
pub trait IRPrint {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String;
}

pub trait AsmPrint {
    fn asm_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError>;
}
pub trait MCPrint {
    fn mc_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError>;
}
```

六个格式 trait 刻意**不带执行器**，好让打印 trait 能做成 `dyn`。并行放在上一层：整段 IR 的入口
（`Dialects::parse`、`Dialects::print`；`mlirtarget` 的整模块输出）接收执行器，把 op 分批，对每个 op 调用单 op 实现。

## IR 文字

- op 读写的是它的 **custom 形式**，即 op 名之后的全部内容。
- `Cursor` 记录文本位置、名字作用域（`%x` → `ValueId`，先用后定义时放占位）以及正在读的 op 的 region 帧。`SsaCfg` 不存名字。
- `Printer` 给值和块取名（照 MLIR 的 `SSANameState`），并打印 region。
- custom 与通用格式的区别被模糊掉：通用格式就是"没写 `format` 时的格式"。`print` 上仍保留 `generic` 开关，对应 `--mlir-print-op-generic`。
- 解析**必须**落到具体结构体：custom 形式经结构体的 `IRParse` 读出、再经 `Op::state` 写回；通用格式读成 `Operation` 后必须能经 `Op::from_op` 转换。

## 汇编与机器码

- 打印输出一条指令（汇编不含换行）。寄存器未分配、位宽不一致、立即数越界都是 `PrintError`。
- 解析读一条指令。文本或字节不是本 op 的写法时返回错误，调用方回退游标再试别的候选。
- `AsmCursor` / `McCursor` 还跟踪**寄存器单元 → 当前值**。读寄存器得到当前值（没有则作为 live-in 引入新的块参数）；
  op 建好后调 `commit`，它的结果成为所写寄存器的新当前值。
- 查找从不线性：
  - `AsmParse::MNEMONICS` 声明助记符（含别名）；每个方言一张"助记符 → 候选"哈希表。
  - `MCParse::MATCH` 声明 `(掩码, 固定位)`；每个方言按至多 8 个有区分度的固定位分桶，桶内掩码细的在前。
- 以 region 为单位的入口：`Dialects::{parse_asm, print_asm, parse_mc, print_mc}`。

## op 宏 `#[mlir::op]`

op 宏是本库的核心。它**在编译期**解析格式字符串，直接生成读写代码。三个部分，**不写就不实现**：

| 参数 | 定义 | 生成 |
| --- | --- | --- |
| `format = "..."` | IR 文字（MLIR 声明式 assembly format） | `IRParse` / `IRPrint` |
| `asmfmt = "..."` | 汇编 | `AsmParse` / `AsmPrint` |
| `mcfmt = "..."` | 机器码位段布局 | `MCParse` / `MCPrint` |

它还生成 `Op::NAME` / `DIALECT` / `TRAITS` / `state()` 与 `from_op`（按字段把平铺的 operand / result 分组，
必要时读 `operandSegmentSizes`）、`traits(..)` 里各约束的检查（`IRVerify`），以及在那里声明的访存表。

可选的打印钩子（自定义打印、结果名、块参数名）是 `IRPrint` 的关联常量；有自定义的 op 在自己的 impl 里写 `Some(Self::..)`。

```rust
#[mlir::op(
    "arith.addi",
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, IsCommutative, NoMemoryEffect, SameOperandsAndResultType)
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

字段的角色由字段类型推断，需要时用标记说明：

| 字段 | 含义 |
| --- | --- |
| `ValueId`、`Option<ValueId>`、`Vec<ValueId>` | operand / 可选 operand / 变长 operand |
| `Ty`、`Option<Ty>`、`Vec<Ty>`，或带 `#[dtype]` 的寄存器类型 | 结果（它的类型） |
| `#[attr(..)]` | 属性或 property |
| `#[region]`、`#[successor]` / `BlockId` | region、successor |
| operand 上的 `#[dtype(reg = Gpr)]` | 该 operand 的值类型必须是寄存器类 `Gpr` |
| `#[name = ".."]` | 文本里的名字与 Rust 字段名不同时 |

格式语言为替代 `custom<...>` 而加的元素：以可选结果为锚点的可选组、空白字面量 `` ` ` ``、固定类型 `#[dtype(is = ..)]`、
内建 `async($token, $deps)`（gpu 的异步前缀）和 `index_list($dynamic, $static)`（MLIR 的 `DynamicIndexList`）。

三个定义宏的参数是固定的一组，不增加也不删除：

| 宏 | 参数 |
| --- | --- |
| `#[mlir::op]` | `format`、`asmfmt`、`mcfmt`、`traits(..)`、`verify(..)` |
| `#[mlir::ty]` | `format` |
| `#[mlir::attr]` | `format`、`bits` |

它们表达不了的，在 op 旁边用普通 Rust 写：常量（结果名写 `NAMES`，region 里的默认方言写 `IRPrint::DEFAULT_DIALECT`）、
字段类型（`@name` 用 `SymbolName`），或手写 `IRParse` / `IRPrint`。

`asmfmt` / `mcfmt` 的语法见[机器指令 op](../extending/machine-ops.md)。

## 方言的代码组织

- 所有方言（包括目标方言）都在 `mlirformat`。
- 一个方言一个文件夹，一个 op 一个文件。上游风格的方言用宏；每个 op 的宏调用逐个手写（不用 `macro_rules!` 包装属性宏），x86 的指令也一样。
- 导出路径：`mlirformat::dialects::<方言>::<Op>`，例如 `mlirformat::dialects::aarch64::AddImm`。
