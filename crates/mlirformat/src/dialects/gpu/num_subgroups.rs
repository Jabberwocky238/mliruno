#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Returns the number of subgroups within a workgroup.
///
/// Example:
///
/// ```mlir
/// %numSg = gpu.num_subgroups : index
/// ```
///
/// If `upper_bound` is set, executions with more than `upper_bound` subgroups
/// per workgroup cause undefined behavior. There is a default upper bound of
/// `kMaxDim` (currently uint32_t::max).
#[mlir::op("gpu.num_subgroups", format = "(`upper_bound` $upper_bound^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("upper_bound" = C::Index), kinds(results = [K::Index]))]
pub struct NumSubgroupsOp<'a> {
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
