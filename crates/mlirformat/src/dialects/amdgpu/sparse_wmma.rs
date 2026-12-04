#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.sparse_wmma`: MLIR wrapper for gfx12+ sparse wmma instructions
///
/// The `amdgpu.sparse_wmma` op is an MLIR wrapper around intrinsics for various
/// `swmmac` instructions in the AMDGPU architecture, which perform matrix
/// multiply-accumulate operations using 2:4 structured sparsity on matrix A
/// with dense matrices B, C, and D.
///
/// On gfx12, swmmac intrinsics support:
///   - M=N=16, K=32 and M=N=32, K=16 for f16, bf16, i8 and i4 sources
///   - M=N=16, K=64 for i4 sources
///
/// On gfx1250, swmmac intrinsics additionally support:
///   - M=N=16, K=64 for f16 and bf16 sources
///   - M=N=16, K=128 for f16, bf16 and i8 sources
///
/// The `sparseIdx` parameter contains packed indices identifying the positions
/// of non-zero elements in the 2:4 sparse matrix A. For 16-bit source data,
/// use `vector<4xi8>` (four 8-bit indices). For 8-bit source data, use
/// `vector<2xi16>` (two 16-bit indices).
///
/// `unsignedA` and `unsignedB` flag that the `int8` LLVM inputs are unsigned.
///
/// The `clamp` flag is used to saturate the output of type T to `numeric_limits<T>::max()`
/// in case of overflow.
///
/// Example:
/// ```mlir
///   %0 = amdgpu.sparse_wmma 16x16x32 %matA * %matB + %matC sparse(%idx : vector<4xi8>)
///     : vector<4xf16>, vector<8xf16>, vector<4xf32>
///
///   %1 = amdgpu.sparse_wmma 16x16x64 %matA * %matB + %matC sparse(%idx : vector<2xi16>)
///     : vector<8xi8>, vector<16xi8>, vector<4xi32>
///
///   %2 = amdgpu.sparse_wmma 16x16x64 %matA * %matB + %matC sparse(%idx : vector<2xi16>)
///     { unsignedA = 0 : i1, unsignedB = 1 : i1, clamp = 0 : i1 }
///     : vector<8xf8E4M3FNUZ>, vector<16xf8E4M3FNUZ>, vector<4xf32>
/// ```
#[mlir::op("amdgpu.sparse_wmma", format = "custom<MNKDimensionList>($m, $n, $k) $sourceA `*` $sourceB `+` $destC `sparse` `(` $sparseIdx `:` type($sparseIdx) `)` attr-dict `:` type($sourceA) `,` type($sourceB) `,` type($destC)", results(dest_d), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("unsignedA" = C::Unit, "unsignedB" = C::Unit, "reuseA" = C::Unit, "reuseB" = C::Unit, "clamp" = C::Unit, "wave64" = C::Unit))]
pub struct SparseWMMAOp<'a> {
    #[slot(source_a_ty, name = "sourceA")]
    pub source_a: ValueId,
    #[slot(source_b_ty, name = "sourceB")]
    pub source_b: ValueId,
    #[slot(dest_d, name = "destC")]
    pub dest_c: ValueId,
    #[slot(sparse_idx_ty, name = "sparseIdx")]
    pub sparse_idx: ValueId,
    #[attr(int = "i32")]
    pub m: Attribute<'a>,
    #[attr(int = "i32")]
    pub n: Attribute<'a>,
    #[attr(int = "i32")]
    pub k: Attribute<'a>,
    #[attr(name = "unsignedA")]
    pub unsigned_a: bool,
    #[attr(name = "unsignedB")]
    pub unsigned_b: bool,
    #[attr(name = "reuseA")]
    pub reuse_a: bool,
    #[attr(name = "reuseB")]
    pub reuse_b: bool,
    pub clamp: bool,
    pub wave64: bool,
    pub source_a_ty: Type<'a>,
    pub source_b_ty: Type<'a>,
    pub sparse_idx_ty: Type<'a>,
    pub dest_d: Type<'a>,
}
