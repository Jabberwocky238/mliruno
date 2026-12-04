#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.memref.multibuffer`: Multibuffers an allocation
///
/// Transformation to do multi-buffering/array expansion to remove
/// dependencies on the temporary allocation between consecutive loop
/// iterations. This transform expands the size of an allocation by
/// a given multiplicative factor and fixes up any users of the
/// multibuffered allocation.
/// If skip analysis is not set the transformation will only apply
/// if it can prove that there is no data being carried across loop
/// iterations.
///
/// #### Return modes
///
/// This operation returns the new allocation if multi-buffering
/// succeeds, and failure otherwise.
#[mlir::op("transform.memref.multibuffer", format = "$target attr-dict `:` functional-type($target, $transformed)", results(transformed))]
pub struct MemRefMultiBufferOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub factor: Attribute<'a>,
    pub skip_analysis: bool,
    #[dtype(strip = "transform.op")]
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}
