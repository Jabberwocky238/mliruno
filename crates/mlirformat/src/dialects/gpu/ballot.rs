#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.ballot`: Collects predicate values from all threads in a subgroup.
///
/// The `ballot` op performs a ballot operation across all threads in a subgroup.
/// Each thread contributes its predicate value as a single bit. The result is an
/// integer where the Nth bit is set iff the Nth thread's predicate is true.
///
/// The result type must be a signless integer type. The exact supported widths
/// are target-dependent. Common GPU targets support i32 and i64.
///
/// Example:
/// ```mlir
/// %0 = gpu.ballot %pred : i32
/// %1 = gpu.ballot %pred : i64
/// ```
#[mlir::op("gpu.ballot", format = "$predicate attr-dict `:` type($result)", results(result), effects(), kinds(operands = [K::Integer], results = [K::Integer]))]
pub struct BallotOp<'a> {
    #[slot(predicate_ty)]
    pub predicate: ValueId,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
    pub result: Type<'a>,
}
