#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.branch_if`: Jump to target level if condition has non-zero value
///
/// Jump to target level if the condition is has a non-zero value.
///
/// Example:
///
/// ```mlir
/// wasmssa.branch_if %a to level 0 with args(%b : i32) else ^bb1
/// ```
#[mlir::op("wasmssa.branch_if", format = "$condition `to` `level` $exitLevel (`with` `args` `(`$inputs^ `:` type($inputs)`)`)? `else` $elseSuccessor attr-dict", traits(IsTerminator), ods("exitLevel" = C::Int { width: 32, sign: Sign::Unsigned, min: None, cases: None }))]
pub struct BranchIfOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[attr(name = "exitLevel", int = "ui32")]
    pub exit_level: Attribute<'a>,
    #[successor(name = "elseSuccessor")]
    pub else_successor: BlockId,
    #[dtype(is = i32)]
    pub condition_ty: Type<'a>,
    pub inputs_ty: Vec<Type<'a>>,
}
