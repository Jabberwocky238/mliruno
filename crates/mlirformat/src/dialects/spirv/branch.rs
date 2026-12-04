#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Branch`: Unconditional branch to target block.
///
/// This instruction must be the last instruction in a block.
///
/// #### Example:
///
/// ```mlir
/// spirv.Branch ^target
/// spirv.Branch ^target(%0, %1: i32, f32)
/// ```
#[mlir::op("spirv.Branch", format = "$target (`(` $targetOperands^ `:` type($targetOperands) `)`)? attr-dict", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects())]
pub struct BranchOp<'a> {
    #[slot(target_operands_ty, name = "targetOperands")]
    pub target_operands: Vec<ValueId>,
    #[successor]
    pub target: BlockId,
    pub target_operands_ty: Vec<Type<'a>>,
}
