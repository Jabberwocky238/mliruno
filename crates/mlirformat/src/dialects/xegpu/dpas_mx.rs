#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.dpas_mx`: It performs scaled mma computation
///
/// DPAS MX performs matrix multiplication on matrix A and Matrix B
/// of low precision data type. A is of size`mxk`
/// size, B is of size `kxn`, and accumulate on matrix C of size `mxn` to the same size
/// matrix.
///
/// The operands can be 2D, 3D, or 4D vectors. When the vectors have more than 2
/// dimensions, the leading dimensions are treated as **batch dimensions** that
/// must match across all operands (a, b, acc, result, scale_a, scale_b). The batch
/// dimensions represent independent matrix multiplications that are executed in
/// parallel. For example:
/// - 2D: `A: vector<8x32xf8E5M2>`, `B: vector<32x16xf8E5M2>` -> `C: vector<8x16xbf16>`
/// - 3D: `A: vector<4x8x32xf8E5M2>`, `B: vector<4x32x16xf8E5M2>` -> `C: vector<4x8x16xbf16>`
///   (4 independent 8x16 scaled matrix multiplications)
/// - 4D: `A: vector<2x4x8x32xf8E5M2>`, `B: vector<2x4x32x16xf8E5M2>` -> `C: vector<2x4x8x16xbf16>`
///   (2x4=8 independent 8x16 scaled matrix multiplications)
///
/// The last 2 dimensions are always the core matrix multiplication dimensions
/// (M, K for a; K, N for b; M, N for result). The scale vectors also follow the
/// same batch dimension structure.
///
/// In lane level code, each lane from a subgroup holds a data fragment for A, B, Acc and the result,
/// which are represented as 1D vectors.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
/// Arguments:
///
/// - `a`: A vector value representing the left-hand-side matrix tile (A) participating in the
///   matrix multiply. Can be 1D, 2D, 3D, or 4D where leading dimensions are batch dimensions.
///
/// - `b`: A vector value representing the right-hand-side matrix tile (B). Can be 1D, 2D, 3D, or 4D
///   where leading dimensions are batch dimensions.
///
/// - `acc`: A vector value representing the accumulator matrix tile (C). The
///   result is computed as `a * b + acc`. Must have the same batch dimensions as a and b.
///
/// - `scale_a`: A floating point vector/scalar value used to scale `a` for
///   matrix multiplication. When a vector, must have matching batch dimensions.
///
/// - `scale_b`: A floating point vector/scalar value used to scale `b` for
///   matrix multiplication. When a vector, must have matching batch dimensions.
///
/// - `layout_a`, `layout_b`, `layout_cd`: [optional] Attributes that identify this
///   operation as anchor for operands A, B, and the accumulator/result, enabling users to assign layouts
///   that govern distribution at the subgroup and/or lane level. Only valid at workgroup and subgroup
///   level.
#[mlir::op("xegpu.dpas_mx", format = "$a `,` $b (`,` $acc^)? (`scale_a` `=` $scale_a^)? (`scale_b` `=` $scale_b^)? attr-dict `:` functional-type($a $b $acc $scale_a $scale_b, $result)", results(result), traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable), effects(), kinds(results = [K::Vector]))]
pub struct DpasMxOp<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(acc_ty)]
    pub acc: Vec<ValueId>,
    #[slot(scale_a_ty)]
    pub scale_a: Vec<ValueId>,
    #[slot(scale_b_ty)]
    pub scale_b: Vec<ValueId>,
    pub layout_a: Option<Attribute<'a>>,
    pub layout_b: Option<Attribute<'a>>,
    pub layout_cd: Option<Attribute<'a>>,
    pub layout_a_scale: Option<Attribute<'a>>,
    pub layout_b_scale: Option<Attribute<'a>>,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub acc_ty: Vec<Type<'a>>,
    pub scale_a_ty: Vec<Type<'a>>,
    pub scale_b_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}
