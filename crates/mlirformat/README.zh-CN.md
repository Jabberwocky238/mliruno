# mlirformat

[English](README.md) | 中文

mliruno 的格式层，依赖 `mlircontext`。

- IR 本身（`ControlFlowGraph`、`StaticSingleAssignment`、`DominatorTree`，驻留的 `Ty` / `Attr`）来自 `mlircontext`；
  `Dialects::parse` 返回 `ControlFlowGraph`。
- 六个读写 trait 与三个聚合 trait：
  - `IRParse` / `IRPrint`（聚合 `IR`）：IR 文字；
  - `AsmParse` / `AsmPrint`（聚合 `Asm`）：汇编；
  - `MCParse` / `MCPrint`（聚合 `MC`）：机器码。
- 方言注册：`Dialect` trait 与运行时 `register_op::<T>()`；整段读写 `parse_asm` / `print_asm` / `parse_mc` / `print_mc`
  经稠密编号、助记符表与机器码判定表查找。
- 校验：约束写在 op 定义的 `traits(..)` / `verify(..)` 里（名字与报错文字同 ODS），由 `IRVerify` 检查，只在需要时调用。
  见[约束](#约束)。
- 访存行为也在那里声明（`Reads`、`Writes`、`Allocates` 等），是别名分析的唯一来源。
- 全部方言都在这里：`mlirformat::dialects::<方言>::<Op>`，一个方言一个文件夹、一个 op 一个文件。
  上游方言（builtin、func、arith、gpu、linalg 等）用 `#[mlir::op]` 定义；aarch64、riscv 的机器指令手写，
  x86 也是每条指令一个结构体。

x86、aarch64、riscv 的方言由特性 `dialect-x86`、`dialect-aarch64`、`dialect-riscv` 开关，缺省都不开。

## 宏参数

三个定义宏的参数是固定的一组，不增加也不删除：

| 宏 | 参数 |
| --- | --- |
| `#[mlir::op]` | `format`、`asmfmt`、`mcfmt`、`traits(..)`、`verify(..)` |
| `#[mlir::ty]` | `format` |
| `#[mlir::attr]` | `format`、`bits` |

它们表达不了的，在 op 旁边用普通 Rust 写：常量（结果名写 `NAMES`，region 里的默认方言写 `IRPrint::DEFAULT_DIALECT`）、
字段类型（`@name` 用 `SymbolName`），或手写 `IRParse` / `IRPrint`。

## 约束

每条规则只属于下面两个文件夹之一，一类一个文件：

| 写在 | 文件夹 | 实现 | 凭什么判断 |
|---|---|---|---|
| `traits(..)` | `src/traits/` | `TypeConstraint`、`AttrConstraint`、`Constraint`、`MemAccess` | op 自己的字段与类型，拿不到 IR |
| `verify(..)` | `src/verifys/` | `ContextConstraint` | IR 上下文：父 op、目标块、region、操作数由谁定义 |

- `src/traits/`
  - 类型：`type_constraint`（trait、`AnyTypeOf`）、`integer`、`float`、`complex`、`like`、`shaped`、`vector`、`tensor`、`memref`、`llvm`、`transform`
  - 属性：`attr_constraint`（trait、`ConfinedAttr`、`AnyAttrOf`）、`attr_scalar`、`attr_array`、`attr_predicate`
  - 整个 op：`op_types`（`SameOperandsAndResultType` 等）、`type_match`（`AllTypesMatch`、`TypesMatchWith`）、`index_count`、`slice`、`reshape`
  - 访存：`mem_access`（`Reads`、`Writes`、`Allocates` 等），是给别名分析的声明，不是检查
- `src/verifys/`：`branch`、`parent`（`HasParent`、`ParentOneOf`）、`regions`（`SingleBlock`、`NoRegionArguments`）、`segments`，以及报错类型 `verify_msg`。
  `AttrSizedOperandSegments` / `AttrSizedResultSegments` 与 `regions` 按 ODS 写在 `traits(..)` 里，但要看 IR，所以放在这里。

类型约束一律写在 `traits(..)`。只一个方言用的规则在 `traits/dialects/<方言>.rs` 与 `verifys/dialects/<方言>.rs`；名字同 ODS，
两个方言重名时加方言名作前缀（`TensorExpandShape`）。
