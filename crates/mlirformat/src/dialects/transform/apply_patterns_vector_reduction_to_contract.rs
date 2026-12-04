#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Apply opt-in patterns that convert reductions to contract:
///   - MultiReduceToContract
///   - CombineContractBroadcast
///   - CombineContractABTranspose
///   - CombineContractResultTranspose
///   - ReorderElementwiseOpsOnTranspose
///   - ReorderElementwiseOpsOnBroadcast
///   - ReorderCastOpsOnBroadcast
///
/// These patterns have the effect of rewriting a vector.multi_reduce into a
/// vector.contract.
#[mlir::op("transform.apply_patterns.vector.reduction_to_contract", format = "attr-dict")]
pub struct ApplyVectorReductionToContractPatternsOp<'a> {
}
