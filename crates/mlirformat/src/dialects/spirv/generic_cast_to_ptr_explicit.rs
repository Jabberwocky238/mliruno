#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GenericCastToPtrExplicit`: Attempts to explicitly convert Pointer to Storage storage-class pointer     value.
///
/// Result Type must be an OpTypePointer. Its Storage Class must be Storage.
///
/// Pointer must have a type of OpTypePointer whose Type is the same as the
/// Type of Result Type.Pointer must point to the Generic Storage Class. If
/// the cast fails, the instruction result is an OpConstantNull pointer in
/// the Storage Storage Class.
///
/// Storage must be one of the following literal values from Storage Class:
/// Workgroup, CrossWorkgroup, or Function.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.GenericCastToPtrExplicit %0 : !spirv.ptr<f32, Generic> to
///      !spirv.ptr<f32, CrossWorkgroup>
/// ```
#[mlir::op("spirv.GenericCastToPtrExplicit", format = "$pointer attr-dict `:` type($pointer) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct GenericCastToPtrExplicitOp<'a> {
    #[slot(pointer_ty)]
    pub pointer: ValueId,
    pub pointer_ty: Type<'a>,
    pub result: Type<'a>,
}
