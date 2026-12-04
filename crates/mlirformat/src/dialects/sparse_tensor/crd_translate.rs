#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.crd_translate`: Performs coordinate translation between level and dimension coordinate space.
///
/// Performs coordinate translation between level and dimension coordinate space according
/// to the affine maps defined by $encoder.
///
/// Example:
///
/// ```mlir
/// %l0, %l1, %l2, %l3 = sparse_tensor.crd_translate dim_to_lvl [%d0, %d1] as #BSR
///                    : index, index, index, index
/// ```
#[mlir::op("sparse_tensor.crd_translate", format = "$direction `[` $in_crds `]` `as` $encoder attr-dict `:` type($out_crds)", results(out_crds), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("direction" = C::DialectCases("sparse_tensor.CrdTransDirection", Pick::OneOf(&["dim_to_lvl", "lvl_to_dim"]))))]
pub struct CrdTranslateOp<'a> {
    #[slot(in_crds_ty)]
    pub in_crds: Vec<ValueId>,
    #[attr(dialect = "sparse_tensor<CrdTransDirection")]
    pub direction: Attribute<'a>,
    #[attr(dialect = "sparse_tensor.encoding")]
    pub encoder: Attribute<'a>,
    #[dtype(is = index)]
    pub in_crds_ty: Type<'a>,
    #[dtype(is = index)]
    pub out_crds: Vec<Type<'a>>,
}
