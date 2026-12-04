#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xevm.mma_mx`: Subgroup matrix multiply-add with MxN shape and MX scaling
///
/// The `xevm.mma_mx` is similar to `xevm.mma` has scale operands for A and B matrices.
/// It is a cooperative operation where all threads/lanes in a subgroup participates
/// and carries out matrix multiplication plus accumulation:
///
///   D = C + A x B
///
///   where the A, B, C input matrices and the result D have shapes:
///     - D : MxN
///     - C : MxN
///     - A : MxK
///     - B : KxN
///
/// Parameters:
///   * `a` - vector of matrix A elements.
///   * `b` - vector of matrix B elements.
///   * `scale_a` - vector or scalar of scaling factors for matrix A.
///   * `scale_b` - vector or scalar of scaling factors for matrix B.
///   * `c` - (optional) vector of matrix C elements.
///   * `shape` - the shape of the matrices, specified as `M`, `N`, and `K` values.
///   * `types` - the data types of the matrices, specified as `D`, `A`, `B`, and optionally `C`.
#[mlir::op("xevm.mma_mx", format = "$a `,` $b `,` $scale_a `,` $scale_b (`,` $c^)? ` ` `{` `shape` `=` $shape `,` `types` `=` $types `}` attr-dict `:` functional-type($a $b $scale_a $scale_b $c, $d)", results(d), kinds(results = [K::Vector]))]
pub struct MMAMxOp<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(scale_a_ty)]
    pub scale_a: ValueId,
    #[slot(scale_b_ty)]
    pub scale_b: ValueId,
    #[slot(c_ty)]
    pub c: Vec<ValueId>,
    #[attr(dialect = "xevm.mma_shape")]
    pub shape: Attribute<'a>,
    #[attr(dialect = "xevm.mma_types")]
    pub types: Attribute<'a>,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub scale_a_ty: Type<'a>,
    pub scale_b_ty: Type<'a>,
    pub c_ty: Vec<Type<'a>>,
    pub d: Type<'a>,
}
