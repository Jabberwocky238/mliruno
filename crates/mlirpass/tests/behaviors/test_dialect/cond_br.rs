use mlircontext::{BlockId, ValueId};
use mlirformat::mlir;

/// 条件分支终结符（行为"分支"由测试登记）
#[mlir::op(
    "test.cond_br",
    format = "$condition `,` $true_dest (`(` $true_operands^ `:` type($true_operands) `)`)? `,` $false_dest (`(` $false_operands^ `:` type($false_operands) `)`)? attr-dict",
    traits(IsTerminator, NoMemoryEffect)
)]
pub struct CondBr {
    pub condition: ValueId,
    pub true_dest: BlockId,
    pub true_operands: Vec<ValueId>,
    pub false_dest: BlockId,
    pub false_operands: Vec<ValueId>,
}
