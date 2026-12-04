#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.foreach`: Iterates over a range of values or ranges
///
/// `pdl_interp.foreach` iteratively selects an element from a range of values
/// and executes the region until pdl.continue is reached.
///
/// In the bytecode interpreter, this operation is implemented by looping over
/// the values and, for each selection, running the bytecode until we reach
/// pdl.continue. This may result in multiple matches being reported. Note
/// that the input range is mutated (popped from).
///
/// Example:
///
/// ```mlir
/// pdl_interp.foreach %op : !pdl.operation in %ops {
///   pdl_interp.continue
/// } -> ^next
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op("pdl_interp.foreach", traits(IsTerminator))]
pub struct ForEachOp<'a> {
    #[slot(values_ty)]
    pub values: ValueId,
    pub region: RegionId,
    #[successor]
    pub successor: BlockId,
    #[dtype(strip = "pdl.range")]
    pub values_ty: Type<'a>,
}
