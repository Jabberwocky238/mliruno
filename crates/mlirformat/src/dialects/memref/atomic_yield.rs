#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.atomic_yield`: yield operation for GenericAtomicRMWOp
///
/// "memref.atomic_yield" yields an SSA value from a
/// GenericAtomicRMWOp region.
#[mlir::op("memref.atomic_yield", format = "$result attr-dict `:` type($result)", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [crate::dialects::memref::GenericAtomicRMWOp], IsTerminator, ReturnLike), effects())]
pub struct AtomicYieldOp<'a> {
    #[slot(result_ty)]
    pub result: ValueId,
    pub result_ty: Type<'a>,
}
