#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Returns the subgroup id, i.e., the index of the current subgroup within the
/// workgroup.
///
/// Example:
///
/// ```mlir
/// %sgId = gpu.subgroup_id : index
/// ```
///
/// Executions where there are more than `upper_bound` subgroups per workgroup
/// cause undefined behavior. There is an implicit upper bound of `kMaxDim`
/// (currently uint32_t::max).
#[mlir::op("gpu.subgroup_id", format = "(`upper_bound` $upper_bound^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("upper_bound" = C::Index), kinds(results = [K::Index]))]
pub struct SubgroupIdOp<'a> {
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
