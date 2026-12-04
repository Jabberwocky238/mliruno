#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_neon.2d.sdot`: sdot op
///
/// The two input vectors `b` and `c` have a 2D shape, consisting of either 2
/// or 4 rows, each row having length 4. This operation computes the pair-wise
/// dot-products of the rows of `b` and `c` and accumulates them with the
/// corresponding entry of `a`:
///
/// ```text
/// res[i] := a[i] + dot_product(b[i, ...], c[i, ...])
/// ```
#[mlir::op("arm_neon.2d.sdot", format = "$a `,` $b `,` $c attr-dict `:` type($b) `,` type($c) `to` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Vector, K::Vector], results = [K::Vector]))]
pub struct Sdot2dOp<'a> {
    #[slot(res)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(b_ty)]
    pub c: ValueId,
    pub b_ty: Type<'a>,
    pub res: Type<'a>,
}
