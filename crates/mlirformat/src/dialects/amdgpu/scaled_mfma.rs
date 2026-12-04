#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.scaled_mfma`: MLIR wrapper for CDNA scaled mfma instructions
///
/// The `amdgpu.scaled_mfma` op is an MLIR wrapper around intrinsics
/// for various scaled versions of `mfma` instructions in the CDNA architecture, which
/// perform multiple outer products in order to allow fast matrix multiplication.
///
/// The wrapper will select an appropriate `mfma` instruction, if one is available,
/// based on the provided `m`, `k`, `n`, and `nBlks` attributes, along with the
/// types of the source and destination arguments.
///
/// Note, this wrapper allows specifying `vector<4Kxi8>` arguments to MFMA
/// intrinsics that take an integer type of width `4K`. For example,
/// one can provide a `vector<4xi8>` as an argument to an MFMA instruction that
/// logically takes 4 i8s but whose intrinsics are specified to take an i32.
/// In these cases, the bytes in the vector will be concatenated in little-endian
/// order (that is, v[0] will go to arg[7:0], v[1] to arg[15:8] and so on).
///
/// This wrapper takes inspiration from `amdgpu.mfma`, but has some key differences:
/// - `amdgpu.scaled_mfma` operates on fp4 (f4E2M1FN), fp6 (f6E2M3FN and f6E3M2FN) and
///   fp8 (f8E4M3FN and f8E5M2) types using either M=N=16, K=128 or M=N=32, K=64 as
///   their tile size.
/// - `amdgpu.scaled_mfma` does not support broadcasting. So, `cbsz`, `abid`, and `blgp`
///   are omitted from this wrapper.
/// - The `negateA`, `negateB`, and `negateC` flags in `amdgpu.mfma` are only supported
///   for double-precision operations on gfx94x and so are not included here.
///
/// Example:
/// ```mlir
///   %0 = amdgpu.scaled_mfma 32x32x64 (%arg0[0] * %arg1) * (%arg0[1] * %arg1) + %arg2
///     : vector<4xf8E8M0FNU>, vector<32xf6E2M3FN>, f8E8M0FNU, vector<32xf6E2M3FN>, vector<16xf32>
/// ```
#[mlir::op("amdgpu.scaled_mfma", format = "custom<MNKDimensionList>($m, $n, $k) ` ` `(` $scalesA `[` $scalesIdxA `]` `*` $sourceA `)` `*` `(` $scalesB `[` $scalesIdxB `]` `*` $sourceB `)` `+` $destC attr-dict `:` type($scalesA) `,` type($sourceA) `,` type($scalesB) `,` type($sourceB) `,` type($destC)", results(dest_d), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ScaledMFMAOp<'a> {
    #[slot(source_a_ty, name = "sourceA")]
    pub source_a: ValueId,
    #[slot(source_b_ty, name = "sourceB")]
    pub source_b: ValueId,
    #[slot(dest_d, name = "destC")]
    pub dest_c: ValueId,
    #[slot(scales_a_ty, name = "scalesA")]
    pub scales_a: ValueId,
    #[slot(scales_b_ty, name = "scalesB")]
    pub scales_b: ValueId,
    #[attr(int = "i32")]
    pub m: Attribute<'a>,
    #[attr(int = "i32")]
    pub n: Attribute<'a>,
    #[attr(int = "i32")]
    pub k: Attribute<'a>,
    #[attr(name = "scalesIdxA", int = "i32")]
    pub scales_idx_a: Attribute<'a>,
    #[attr(name = "scalesIdxB", int = "i32")]
    pub scales_idx_b: Attribute<'a>,
    pub source_a_ty: Type<'a>,
    pub source_b_ty: Type<'a>,
    pub scales_a_ty: Type<'a>,
    pub scales_b_ty: Type<'a>,
    pub dest_d: Type<'a>,
}
