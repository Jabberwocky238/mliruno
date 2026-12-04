#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.loop.fuse_sibling`: Fuse a loop into another loop, assuming the fusion is legal.
///
/// Fuses the `target` loop into the `source` loop assuming they are
/// independent of each other. In the fused loop, the arguments, body and
/// results of `target` are placed _before_ those of `source`.
///
/// For fusion of two `scf.for` loops, the bounds and step size must match. For
/// fusion of two `scf.forall` loops, the bounds and the mapping must match.
/// Otherwise a silencable failure is produced.
///
/// The `target` and `source` handles must refer to exactly one operation,
/// otherwise a definite failure is produced. It is the responsibility of the
/// user to ensure that the `target` and `source` loops are independent of each
/// other -- this op will only perform rudimentary legality checks.
///
/// #### Return modes
///
/// This operation consumes the `target` and `source` handles and produces the
/// `fused_loop` handle, which points to the fused loop.
#[mlir::op("transform.loop.fuse_sibling", format = "$target `into` $source attr-dict `:` functional-type($target $source, $fused_loop)", results(fused_loop))]
pub struct LoopFuseSiblingOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(source_ty)]
    pub source: ValueId,
    pub target_ty: Type<'a>,
    pub source_ty: Type<'a>,
    pub fused_loop: Type<'a>,
}
