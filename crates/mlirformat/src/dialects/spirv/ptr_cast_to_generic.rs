#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.PtrCastToGeneric`: Convert a pointer’s Storage Class to Generic.
///
/// Result Type must be an OpTypePointer. Its Storage Class must be Generic.
///
/// Pointer must point to the Workgroup, CrossWorkgroup, or Function Storage
/// Class.
///
/// Result Type and Pointer must point to the same type.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.PtrCastToGeneric %0 : !spirv.ptr<f32, CrossWorkgroup> to
///      !spirv.ptr<f32, Generic>
/// ```
#[mlir::op("spirv.PtrCastToGeneric", format = "$pointer attr-dict `:` type($pointer) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct PtrCastToGenericOp<'a> {
    #[slot(pointer_ty)]
    pub pointer: ValueId,
    pub pointer_ty: Type<'a>,
    pub result: Type<'a>,
}
