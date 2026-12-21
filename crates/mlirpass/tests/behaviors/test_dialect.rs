//! test 方言：只在测试里，用来检验行为（behavior）与 trait 位能否由外部方言接入、接入后是否生效。
//! 每个 op 只为一个检验点而设；行为由测试按需登记进 pass 的表，trait 位写在 op 的 `traits(..)` 里。

use mlircontext::{Attribute, BlockId, RegionId, Ty, ValueId};
use mlirformat::mlir;

#[mlir::dialect("test")]
pub struct TestDialect;

impl TestDialect {
    /// 注册了全部 test op 的方言
    pub fn all() -> Self {
        use mlirformat::Dialect as _;
        let mut d = Self::default();
        d.register_op::<Div>();
        d.register_op::<Always>();
        d.register_op::<Cond>();
        d.register_op::<Recursive>();
        d.register_op::<Structured>();
        d.register_op::<Add>();
        d.register_op::<Constant>();
        d.register_op::<Absorb>();
        d.register_op::<Idem>();
        d.register_op::<Neg>();
        d.register_op::<Comm>();
        d.register_op::<CondBr>();
        d.register_op::<If>();
        d.register_op::<Yield>();
        d.register_op::<Clamp>();
        d.register_op::<Copy>();
        d.register_op::<Alloca>();
        d.register_op::<Load>();
        d.register_op::<Store>();
        d.register_op::<Exec>();
        d.register_op::<TensorRead>();
        d.register_op::<TensorWrite>();
        d.register_op::<BufferRead>();
        d.register_op::<BufferWrite>();
        d.register_op::<FAdd>();
        d.register_op::<Ew>();
        d.register_op::<EwNoElementwise>();
        d.register_op::<EwNoScalarizable>();
        d.register_op::<EwNoTensorizable>();
        d.register_op::<EwNoVectorizable>();
        d.register_op::<Isolated>();
        d.register_op::<Graph>();
        d.register_op::<Term>();
        d.register_op::<Ret>();
        d.register_op::<Use>();
        d.register_op::<Scope>();
        d.register_op::<SymTab>();
        d.register_op::<AffineScope>();
        d.register_op::<Multi>();
        d
    }
}

/// 除法样的 op：条件可推测（行为"可推测执行"由测试登记：除数是非零常量时可推测）
#[mlir::op(
    "test.div",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Div {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}

/// trait 位 `AlwaysSpeculatableImplTrait`：不登记任何行为也可推测
#[mlir::op(
    "test.always",
    format = "$input attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Always {
    pub input: ValueId,
    pub result: Ty,
}

/// 条件可推测，但没有行为实现：不可推测
#[mlir::op(
    "test.cond",
    format = "$input attr-dict `:` type($result)",
    traits(ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Cond {
    pub input: ValueId,
    pub result: Ty,
}

/// trait 位 `RecursivelySpeculatableImplTrait`：region 里的 op 都可推测时可推测
#[mlir::op(
    "test.recursive",
    format = "$region attr-dict",
    traits(HasRecursiveMemoryEffects, NoTerminator, RecursivelySpeculatableImplTrait, SingleBlock)
)]
pub struct Recursive {
    pub region: RegionId,
}

/// trait 位 `LinalgOp`（结构化 op 一族）：纯张量语义时按 region 递归可推测
#[mlir::op(
    "test.structured",
    format = "$input $region attr-dict `:` type($input)",
    traits(HasRecursiveMemoryEffects, LinalgOp, NoTerminator, SingleBlock)
)]
pub struct Structured {
    pub input: ValueId,
    pub region: RegionId,
}

/// 加法样的 op（行为"组合运算"由测试登记成整数加）
#[mlir::op(
    "test.add",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Add {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}

/// 常量（trait 位 `ConstantLike`；它的值由测试登记的折叠给出）
#[mlir::op(
    "test.constant",
    format = "attr-dict $value",
    traits(AlwaysSpeculatableImplTrait, ConstantLike, NoMemoryEffect)
)]
pub struct Constant {
    pub value: Attribute<'static>,
    #[dtype(of = value)]
    pub result: Ty,
}

/// 吸收元样的 op：右操作数是常量时结果就是它（折叠出常量，要靠物化做成 op）
#[mlir::op(
    "test.absorb",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Absorb {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}

/// trait 位 `IsIdempotent`（二元）：`f(x, x) → x`
#[mlir::op(
    "test.idem",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(IsIdempotent, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Idem {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}

/// trait 位 `IsIdempotent`（一元）：`f(f(x)) → f(x)`
#[mlir::op(
    "test.neg",
    format = "$input attr-dict `:` type($result)",
    traits(IsIdempotent, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Neg {
    pub input: ValueId,
    pub result: Ty,
}

/// trait 位 `IsCommutative`：常量操作数挪到最后
#[mlir::op(
    "test.comm",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(IsCommutative, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Comm {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}

/// 条件分支终结符（行为"分支"由测试登记）
#[mlir::op(
    "test.cond_br",
    format = "$condition `,` $true_dest (`(` $true_operands^ `:` type($true_operands) `)`)? `,` $false_dest (`(` $false_operands^ `:` type($false_operands) `)`)? attr-dict",
    traits(IsTerminator, NoMemoryEffect, AttrSizedOperandSegments)
)]
pub struct CondBr {
    pub condition: ValueId,
    pub true_dest: BlockId,
    pub true_operands: Vec<ValueId>,
    pub false_dest: BlockId,
    pub false_operands: Vec<ValueId>,
}

/// 两个 region 的条件 op（行为"region 分支"由测试登记）
#[mlir::op(
    "test.if",
    format = "$condition $then_region `else` $else_region attr-dict `:` type($result)",
    traits(HasRecursiveMemoryEffects)
)]
pub struct If {
    pub condition: ValueId,
    pub then_region: RegionId,
    pub else_region: RegionId,
    pub result: Ty,
}

/// test.if 的终结符
#[mlir::op(
    "test.yield",
    format = "$value attr-dict `:` type($value)",
    traits(IsTerminator, NoMemoryEffect)
)]
pub struct Yield {
    pub value: ValueId,
}

/// 值域收窄的 op（行为"整数范围"由测试登记：结果落在 [0, 7]）
#[mlir::op(
    "test.clamp",
    format = "$input attr-dict `:` type($result)",
    traits(NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Clamp {
    pub input: ValueId,
    pub result: Ty,
}

/// 原样传值的 op（行为"整数范围"由测试登记：结果范围同操作数）
#[mlir::op(
    "test.copy",
    format = "$input attr-dict `:` type($result)",
    traits(NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Copy {
    pub input: ValueId,
    pub result: Ty,
}

/// 分配一个槽（槽的类型就是元素类型；行为"可提升的分配"由测试登记）
#[mlir::op(
    "test.alloca",
    format = "attr-dict `:` type($slot)"
)]
pub struct Alloca {
    pub slot: Ty,
}

/// 读槽
#[mlir::op(
    "test.load",
    format = "$slot attr-dict `:` type($result)",
    traits(SameOperandsAndResultType)
)]
pub struct Load {
    pub slot: ValueId,
    pub result: Ty,
}

/// 写槽
#[mlir::op(
    "test.store",
    format = "$value `,` $slot attr-dict `:` type($value)",
    traits(SameTypeOperands)
)]
pub struct Store {
    pub value: ValueId,
    pub slot: ValueId,
}

/// 执行一次的单块 region（行为"可提升的 region"由测试登记）
#[mlir::op(
    "test.exec",
    format = "$region attr-dict",
    traits(NoTerminator, SingleBlock)
)]
pub struct Exec {
    pub region: RegionId,
}

/// 读张量（行为"可缓冲化"由测试登记：缓冲化成 test.buffer_read）
#[mlir::op(
    "test.tensor_read",
    format = "$source attr-dict `:` type($source) `->` type($result)",
    traits(NoMemoryEffect)
)]
pub struct TensorRead {
    pub source: ValueId,
    pub result: Ty,
}

/// 原地写张量，结果与 `dest` 同一块缓冲区（行为"可缓冲化"由测试登记：缓冲化成 test.buffer_write）
#[mlir::op(
    "test.tensor_write",
    format = "$value `,` $dest attr-dict `:` type($dest) `->` type($result)",
    traits(NoMemoryEffect)
)]
pub struct TensorWrite {
    pub value: ValueId,
    pub dest: ValueId,
    pub result: Ty,
}

/// 读缓冲区
#[mlir::op(
    "test.buffer_read",
    format = "$source attr-dict `:` type($source) `->` type($result)"
)]
pub struct BufferRead {
    pub source: ValueId,
    pub result: Ty,
}

/// 写缓冲区
#[mlir::op(
    "test.buffer_write",
    format = "$value `,` $dest attr-dict `:` type($dest)"
)]
pub struct BufferWrite {
    pub value: ValueId,
    pub dest: ValueId,
}

/// 浮点加（行为"可按道做"由测试登记）
#[mlir::op(
    "test.fadd",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct FAdd {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}

/// 逐元素位检验：四个逐元素位都有
#[mlir::op(
    "test.ew",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(Elementwise, NoMemoryEffect, Scalarizable, Tensorizable, Vectorizable, SameOperandsAndResultType)
)]
pub struct Ew {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}

/// 逐元素位检验：缺 `Elementwise`
#[mlir::op(
    "test.ew_no_elementwise",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(NoMemoryEffect, Scalarizable, Tensorizable, Vectorizable, SameOperandsAndResultType)
)]
pub struct EwNoElementwise {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}

/// 逐元素位检验：缺 `Scalarizable`
#[mlir::op(
    "test.ew_no_scalarizable",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(Elementwise, NoMemoryEffect, Tensorizable, Vectorizable, SameOperandsAndResultType)
)]
pub struct EwNoScalarizable {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}

/// 逐元素位检验：缺 `Tensorizable`
#[mlir::op(
    "test.ew_no_tensorizable",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(Elementwise, NoMemoryEffect, Scalarizable, Vectorizable, SameOperandsAndResultType)
)]
pub struct EwNoTensorizable {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}

/// 逐元素位检验：缺 `Vectorizable`
#[mlir::op(
    "test.ew_no_vectorizable",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(Elementwise, NoMemoryEffect, Scalarizable, Tensorizable, SameOperandsAndResultType)
)]
pub struct EwNoVectorizable {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}

/// trait 位 `IsIsolatedFromAbove`：region 看不见外面的值
#[mlir::op(
    "test.isolated",
    format = "$region attr-dict",
    traits(IsIsolatedFromAbove, NoTerminator, SingleBlock)
)]
pub struct Isolated {
    pub region: RegionId,
}

/// trait 位 `HasOnlyGraphRegion`：region 是图，值不必先定义后使用
#[mlir::op(
    "test.graph",
    format = "$region attr-dict",
    traits(HasOnlyGraphRegion, NoTerminator, SingleBlock)
)]
pub struct Graph {
    pub region: RegionId,
}

/// trait 位 `IsTerminator`（带结果、无副作用，只为看 CSE 认不认这一位）
#[mlir::op(
    "test.term",
    format = "$input attr-dict `:` type($result)",
    traits(IsTerminator, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Term {
    pub input: ValueId,
    pub result: Ty,
}

/// trait 位 `ReturnLike`：把值交回 region 外
#[mlir::op(
    "test.ret",
    format = "$value attr-dict `:` type($value)",
    traits(IsTerminator, ReturnLike)
)]
pub struct Ret {
    pub value: ValueId,
}

/// 普通的使用者（不是终结符）
#[mlir::op(
    "test.use",
    format = "$value attr-dict `:` type($value)"
)]
pub struct Use {
    pub value: ValueId,
}

/// trait 位 `AutomaticAllocationScope`：栈上分配在这里释放
#[mlir::op(
    "test.scope",
    format = "$region attr-dict",
    traits(AutomaticAllocationScope, NoTerminator, SingleBlock)
)]
pub struct Scope {
    pub region: RegionId,
}

/// trait 位 `SymbolTable`：region 里是一张符号表
#[mlir::op(
    "test.symtab",
    format = "$region attr-dict",
    traits(NoTerminator, SingleBlock, SymbolTable)
)]
pub struct SymTab {
    pub region: RegionId,
}

/// trait 位 `AffineScope`：affine 维度 / 符号在这里开始
#[mlir::op(
    "test.affine_scope",
    format = "$region attr-dict",
    traits(AffineScope, NoTerminator, SingleBlock)
)]
pub struct AffineScope {
    pub region: RegionId,
}

/// 可以有多个块的 region（没有 `SingleBlock`）
#[mlir::op(
    "test.multi",
    format = "$region attr-dict"
)]
pub struct Multi {
    pub region: RegionId,
}
