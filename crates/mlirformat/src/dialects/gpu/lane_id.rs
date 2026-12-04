#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Returns the lane id within the subgroup (warp/wave).
///
/// Example:
/// ```mlir
/// %laneId = gpu.lane_id
/// ```
///
/// If `upper_bound` is set, executions with more than `upper_bound` lanes per
/// subgroup cause undefined behavior. In the abscence of `upper_bound`,
/// the lane id is still assumed to be non-negative and less than the
/// target-independent `kMaxSubgroupSize` (currently 128).
#[mlir::op("gpu.lane_id", format = "(`upper_bound` $upper_bound^)? attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("upper_bound" = C::Index), kinds(results = [K::Index]))]
pub struct LaneIdOp<'a> {
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
