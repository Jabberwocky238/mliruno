#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ReturnValue`: Return a value from a function.
///
/// Value is the value returned, by copy, and must match the Return Type
/// operand of the OpTypeFunction type of the OpFunction body this return
/// instruction is in.
///
/// This instruction must be the last instruction in a block.
///
/// #### Example:
///
/// ```mlir
/// spirv.ReturnValue %0 : f32
/// ```
#[mlir::op("spirv.ReturnValue", format = "$value attr-dict `:` type($value)", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, ReturnLike), effects())]
pub struct ReturnValueOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'a>,
}
