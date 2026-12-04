#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.dpas`: It performs mma computation
///
/// DPAS performs matrix multiplication on matrix A of `mxk`
/// size, B of `kxn` size, and accumulate on matrix C of `mxn` to the same size
/// matrix.
///
/// The operands can be 2D, 3D, or 4D vectors. When the vectors have more than 2
/// dimensions, the leading dimensions are treated as **batch dimensions** that
/// must match across all operands (lhs, rhs, acc, and result). The batch
/// dimensions represent independent matrix multiplications that are executed in
/// parallel. For example:
/// - 2D: `A: vector<8x16xf16>`, `B: vector<16x16xf16>` -> `C: vector<8x16xf32>`
/// - 3D: `A: vector<4x8x16xf16>`, `B: vector<4x16x16xf16>` -> `C: vector<4x8x16xf32>`
///   (4 independent 8x16 matrix multiplications)
/// - 4D: `A: vector<2x4x8x16xf16>`, `B: vector<2x4x16x16xf16>` -> `C: vector<2x4x8x16xf32>`
///   (2x4=8 independent 8x16 matrix multiplications)
///
/// The last 2 dimensions are always the core matrix multiplication dimensions
/// (M, K for lhs; K, N for rhs; M, N for result).
///
/// In lane level code, each lane from a subgroup holds a data fragment for A, B, C and the result,
/// which are represented as 1D vectors. Please refer to [OpenCL Intel extentions]
/// (https://registry.khronos.org/OpenCL/extensions/intel/cl_intel_subgroup_matrix_multiply_accumulate.html)
/// for more details about the fragment distribution.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
/// Arguments:
///
/// - `lhs`: A vector value representing the left-hand-side matrix tile (A) participating in the
///   matrix multiply. Can be 1D, 2D, 3D, or 4D where leading dimensions are batch dimensions.
///
/// - `rhs`: A vector value representing the right-hand-side matrix tile (B). Can be 1D, 2D, 3D, or 4D
///   where leading dimensions are batch dimensions.
///
/// - `acc`: [optional] A vector value representing the accumulator matrix tile (C). When present, the
///   result is computed as `lhs * rhs + acc`; otherwise, the accumulator is implicitly assumed to be zero.
///   Must have the same batch dimensions as lhs and rhs.
///
/// - `layout_a`, `layout_b`, `layout_cd`: [optional] Attributes that identify this
///   operation as anchor for operands A, B, and the accumulator/result, enabling users to assign layouts
///   that govern distribution at the subgroup and/or lane level. Only valid at workgroup and subgroup
///   level.
///
/// Example 1 (Workgroup level, 2D):
///
/// ```mlir
///   %d = xegpu.dpas %a, %b, %c <{
///       layout_a = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 128]>,
///       layout_b = #xegpu.layout<sg_layout = [4, 8], sg_data = [128, 16]>,
///       layout_cd = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16]>}
///       : vector<64x128xf16>, vector<128x128xf16>, vector<64x128xf32> -> vector<64x128xf32>
/// ```
///
/// Example 2 (Lane level, 1D):
///
/// ```mlir
///   %d = xegpu.dpas %a, %b, %c
///         :  vector<8xf16>, vector<16xf16>, vector<8xf32> -> vector<8xf32>
/// ```
///
/// Example 3 (Workgroup level, 3D with batch):
///
/// ```mlir
///   // 4 independent 8x16 matrix multiplications
///   %d = xegpu.dpas %a, %b, %c
///       : vector<4x8x16xf16>, vector<4x16x16xf16>, vector<4x8x16xf32> -> vector<4x8x16xf32>
/// ```
#[mlir::op("xegpu.dpas", format = "$lhs `,` $rhs (`,` $acc^)? attr-dict `:` type($lhs)`,` type($rhs) (`,` type($acc)^)? `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Vector]))]
pub struct DpasOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[slot(acc_ty)]
    pub acc: Vec<ValueId>,
    pub layout_a: Option<Attribute<'a>>,
    pub layout_b: Option<Attribute<'a>>,
    pub layout_cd: Option<Attribute<'a>>,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub acc_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}
