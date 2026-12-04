#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xevm.mma`: Subgroup matrix multiply-add
///
/// The `xevm.mma` is a cooperative operation where all threads/lanes in
/// a subgroup participates and carries out matrix multiplication plus accumulation:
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
///   * `c` - (optional) vector of matrix C elements.
///   * `shape` - the shape of the matrices, specified as `M`, `N`, and `K` values.
///   * `types` - the data types of the matrices, specified as `D`, `A`, `B`, and optionally `C`.
///
/// Example:
/// ```mlir
///   %d = xevm.mma %a, %b, %c { shape=<m=8, n=16, k=16>, types=<d=f32, a=f16, b=f16, c=f32> }
///          : (vector<8xi16>, vector<8xi32>, vector<8xf32>) -> vector<8xf32>
/// ```
#[mlir::op("xevm.mma", format = "$a `,` $b (`,` $c^)? ` ` `{` `shape` `=` $shape `,` `types` `=` $types `}` attr-dict `:` functional-type($a $b $c, $d)", results(d), kinds(results = [K::Vector]))]
pub struct MMAOp<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: Vec<ValueId>,
    #[attr(dialect = "xevm.mma_shape")]
    pub shape: Attribute<'a>,
    #[attr(dialect = "xevm.mma_types")]
    pub types: Attribute<'a>,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub c_ty: Vec<Type<'a>>,
    pub d: Type<'a>,
}
