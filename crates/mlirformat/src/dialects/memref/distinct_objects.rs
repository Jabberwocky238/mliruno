#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.distinct_objects`: assumption that acesses to specific memrefs will never alias
///
/// The `distinct_objects` operation takes a list of memrefs and returns the same
/// memrefs, with the additional assumption that accesses to them will never
/// alias with each other. This means that loads and stores to different
/// memrefs in the list can be safely reordered.
///
/// If the memrefs do alias, the load/store behavior is undefined. This
/// operation doesn't affect the semantics of a valid program. It is
/// intended for optimization purposes, allowing the compiler to generate more
/// efficient code based on the non-aliasing assumption. The optimization is
/// best-effort.
///
/// Example:
///
/// ```mlir
/// %1, %2 = memref.distinct_objects %a, %b : memref<?xf32>, memref<?xf32>
/// ```
#[mlir::op("memref.distinct_objects", format = "$operands attr-dict `:` type($operands)", results(results), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, DistinctObjectsTrait), effects())]
pub struct DistinctObjectsOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
    #[dtype(eq = operands_ty)]
    pub results: Vec<Type<'a>>,
}
