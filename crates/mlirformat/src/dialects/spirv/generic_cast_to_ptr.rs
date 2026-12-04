#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GenericCastToPtr`: Convert a pointer’s Storage Class to a non-Generic class.
///
/// Result Type must be an OpTypePointer. Its Storage Class must be
/// Workgroup, CrossWorkgroup, or Function.
///
/// Pointer must point to the Generic Storage Class.
///
/// Result Type and Pointer must point to the same type.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.GenericCastToPtr %0 : !spirv.ptr<f32, Generic> to
///      !spirv.ptr<f32, CrossWorkgroup>
/// ```
#[mlir::op("spirv.GenericCastToPtr", format = "$pointer attr-dict `:` type($pointer) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct GenericCastToPtrOp<'a> {
    #[slot(pointer_ty)]
    pub pointer: ValueId,
    pub pointer_ty: Type<'a>,
    pub result: Type<'a>,
}
