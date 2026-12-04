#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `scf.forall.in_parallel`: terminates a `forall` block
///
/// The `scf.forall.in_parallel` is a designated terminator for
/// the `scf.forall` operation.
///
/// It has a single region with a single block that contains a flat list of ops.
/// Each such op participates in the aggregate formation of a single result of
/// the enclosing `scf.forall`.
/// The result number corresponds to the position of the op in the terminator.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("scf.forall.in_parallel", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasOnlyGraphRegion, HasParent = [ForallOp], IsTerminator, NoTerminator, ReturnLike, SingleBlock), effects())]
pub struct InParallelOp<'a> {
    pub region: RegionId,
}
