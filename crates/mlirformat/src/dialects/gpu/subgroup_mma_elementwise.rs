#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.subgroup_mma_elementwise`: GPU warp elementwise operation on a matrix
///
/// The `gpu.subgroup_mma_elementwise` takes `!gpu.mma_matrix` inputs and
/// compute a new `!gpu.mma_matrix` by applying an elementwise operation to each
/// element.
///
/// Since the operation is elementwise and the matrix type must match, the
/// matrix elements are processed independently of the matrix layout.
///
/// This op is meant to be used along with `gpu.subgroup_mma_compute`.
///
/// Example:
///
/// ```mlir
///  %0 =  %A, %B { opType = "ADD" } :
///   (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">)
///   -> !gpu.mma_matrix<16x16xf16, "COp">
/// ```
#[mlir::op("gpu.subgroup_mma_elementwise", format = "$opType $args attr-dict `:` functional-type($args, $res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("opType" = C::DialectCases("gpu.mma_element_wise", Pick::OneOf(&["addf", "mulf", "subf", "maxf", "minf", "divf", "addi", "muli", "subi", "divs", "divu", "negatef", "negates", "extf", "truncf"]))))]
pub struct SubgroupMmaElementwiseOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[attr(name = "opType", dialect = "gpu<mma_element_wise")]
    pub op_type: Attribute<'a>,
    pub args_ty: Vec<Type<'a>>,
    pub res: Type<'a>,
}
