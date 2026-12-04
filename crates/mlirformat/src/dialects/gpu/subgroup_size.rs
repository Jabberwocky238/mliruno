#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Returns the number of threads within a subgroup.
///
/// Example:
///
/// ```mlir
/// %sgSz = gpu.subgroup_size : index
/// ```
///
/// Executions where the number of threads per subgroup exceed `upper_bound` cause
/// undefined behavior. When no `upper_bound` is specified, range analyses and
/// similar machinery assume the default bound of `kMaxSubgroupSize`, currently
/// 128.
#[mlir::op("gpu.subgroup_size", format = "(`upper_bound` $upper_bound^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("upper_bound" = C::Index), kinds(results = [K::Index]))]
pub struct SubgroupSizeOp<'a> {
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
