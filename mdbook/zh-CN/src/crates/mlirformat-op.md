# 声明 op

每个 op 是一个带 `#[mlir::op]` 的结构体。一个 op 的全部信息都在它自己的属性上，不按名字查表。

```rust
#[mlir::op(
    "cf.cond_br",
    format = "$condition (`weights` `(` $branch_weights^ `)`)? `,` $trueDest (`(` $trueDestOperands^ `:` type($trueDestOperands) `)`)? `,` $falseDest (`(` $falseDestOperands^ `:` type($falseDestOperands) `)`)? attr-dict",
    traits(IsTerminator),
    types("condition" = Tp::Int(Some(1), Some(Sign::Signless)),
          "trueDestOperands" = Tp::Not(&Tp::Token),
          "falseDestOperands" = Tp::Not(&Tp::Token))
)]
pub struct CondBr<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    pub branch_weights: Option<Vec<i32>>,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[slot(true_types, name = "trueDestOperands")]
    pub true_dest_operands: Vec<ValueId>,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    #[slot(false_types, name = "falseDestOperands")]
    pub false_dest_operands: Vec<ValueId>,
    #[dtype(i1)]
    pub condition_ty: Type<'a>,
    pub true_types: Vec<Type<'a>>,
    pub false_types: Vec<Type<'a>>,
}
```

## 声明被读取，而不是照抄

写出的结构体是一份**声明**。宏把 `#[slot(T)]`（操作数）、`#[successor]`、`#[region]`、`#[dtype(..)]`（类型变量
及其推导规则；`results(..)` 中的是结果）读成 op 的结构，它们不进生成的结构体。生成的结构体只有 property
（`#[attr]` 与普通字段）。操作数、后继、region、类型都在 `SSA` 里。

宏写出：

- `mlircontext::Op`（`SPEC`：名字、分组、trait）和 mlirformat 的 `Op`（format、按名字读写 property、parse、print、verify）；
- 从 `SSA` 读分组的访问器：`CondBr::true_dest(&ssa, op) -> BlockId`、`CondBr::true_dest_operands(&ssa, op) -> &[ValueId]`；
- `CondBrParts<'a>`（结构体不再持有的部分）和 `CondBr::state(parts, attrs, loc) -> OperationState`，后者按声明顺序
  排好分组。解析器和 pass 都经它建 op，没有人手工排分组。

## 参数

| 参数 | 声明什么 |
|---|---|
| `format = ".."`、`custom`、`results(..)`、`segments = ".."` | 语法（ODS 汇编格式，或手写的 `Parse`/`Print`） |
| `traits(IsTerminator, SingleBlockImplicitTerminator = Yield, HasParent = [A, B], ..)` | trait；参数指向 op 结构体，编译时检查 |
| `effects(read(operand = 0), alloc(result = 0, resource = ".."))`、`effects(custom)` | 内存效应 |
| `types(..)`、`ods(..)`、`kinds(..)` | 校验器检查的 ODS 约束 |
| `asm_name = ".."`、`asm_names = f`、`asm_arg_names = f` | 结果和块参数打印时的名字 |

声明与结构体矛盾时不能编译（例如 `SameOperandsAndResultType` 却让操作数和结果用不同的类型变量）。

## 字段标记

| 标记 | 字段是 |
|---|---|
| `#[slot(T)]` | 操作数（`ValueId`，可变长为 `Vec<ValueId>`），类型由类型变量 `T` 决定 |
| `#[dtype]`、`#[dtype(i1)]`、`#[dtype(eq = x)]`、`#[dtype(of = attr)]`…… | 类型变量，以及自定义形式没写出类型时如何推断 |
| `#[attr]`、`#[attr(int = "i32")]`、`#[attr(dialect = "..", default = "..")]` | property；带 `default` 的是 `Option`，解析时填入默认值，打印时省略 |
| `#[region]`、`#[successor]` | region、后继 |

## 手写语法

用 `custom` 时，op 文件里实现 `Parse` / `Print`。手写的解析器只写字段名，不写分组顺序：

```rust
let state = For::state(ForParts { lower_bound, upper_bound, step, init_args, region,
                                  lower_bound_ty, results }.typed(p), attrs, loc);
```

写在 region 之前的入口块参数（`scf.for %iv`、`func.func @f(%arg0: i32)`）用 `Parser::region_with_entry(args)` 读。

## 单元用例

op 文件末尾是 `mlir_cases! { .. }`：`accept`（输入、期望的自定义形式和通用形式）、`reject_parse`、`reject_verify`，
每个用例是一个 `#[test]`。期望文本来自 `mlir-opt` 23.1.5，而不是本 crate 的输出。
