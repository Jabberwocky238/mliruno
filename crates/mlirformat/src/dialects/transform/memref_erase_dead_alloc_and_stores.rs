#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// This applies memory optimization on memref. In particular it does store to
/// load forwarding, dead store elimination and dead alloc/alloca elimination.
///
/// #### Return modes
///
/// This operation applies a set of memory optimization on the whole region of
/// the operand.
///
/// The transformation does not consume the target handle. It modifies the
/// payload. Dead allocations, loads and stores are silently dropped from all
/// mappings.
#[mlir::op("transform.memref.erase_dead_alloc_and_stores", format = "$target attr-dict `:` functional-type($target, )")]
pub struct MemRefEraseDeadAllocAndStoresOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
}
