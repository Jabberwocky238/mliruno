#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.dot`: MLIR wrapper for AMDGPU v_dot* intrinsics
///
/// The `amdgpu.dot` op is an MLIR wrapper over the `v_dot*` family of intrinsics,
/// which compute `D = sum_i A[i] * B[i] + C`.
///
/// Variants (source, dest, signedness, chipset -> intrinsic).
///
/// ```text
/// | A elem   | B elem   | destC | signedness | chipset                   | ROCDL op                     |
/// |----------|----------|-------|------------|---------------------------|------------------------------|
/// | f16      | f16      | f32   | n/a        | gfx906+                   | fdot2                        |
/// | f16      | f16      | f16   | n/a        | gfx11+                    | fdot2.f16.f16                |
/// | bf16     | bf16     | f32   | n/a        | gfx11+, gfx950+           | fdot2.f32.bf16               |
/// | bf16     | bf16     | bf16  | n/a        | gfx11+                    | fdot2.bf16.bf16              |
/// | i16      | i16      | i32   | s / u      | gfx906+, no gfx11+/gfx12+ | sdot2 / udot2                |
/// | i8       | i8       | i32   | s / u      | gfx906+                   | sdot4 / udot4                |
/// | i8       | i8       | i32   | mixed      | gfx11+                    | sudot4                       |
/// | i4       | i4       | i32   | s / u      | gfx906+                   | sdot8 / udot8                |
/// | i4       | i4       | i32   | mixed      | gfx11+                    | sudot8                       |
/// | fp8/bf8  | fp8/bf8  | f32   | n/a        | gfx11.7, gfx12+           | dot4.f32.{fp8,bf8}.{fp8,bf8} |
/// ```
///
/// Example:
/// ```mlir
/// %r0 = amdgpu.dot %a * %b + %c : vector<4xi8>, vector<4xi8>, i32
/// %r1 = amdgpu.dot %a * %b + %c {unsignedA, unsignedB, clamp}
///     : vector<8xi4>, vector<8xi4>, i32
/// %r2 = amdgpu.dot %a * %b + %c {unsignedB}
///     : vector<4xi8>, vector<4xi8>, i32
/// %r3 = amdgpu.dot %a * %b + %c : vector<2xf16>, vector<2xf16>, f32
/// %r4 = amdgpu.dot %a * %b + %c : vector<2xf16>, vector<2xf16>, f16
/// %r5 = amdgpu.dot %a * %b + %c
///     : vector<4xf8E4M3FN>, vector<4xf8E5M2>, f32
/// ```
#[mlir::op("amdgpu.dot", format = "$sourceA `*` $sourceB `+` $destC attr-dict `:` type($sourceA) `,` type($sourceB) `,` type($destC)", results(dest_d), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("unsignedA" = C::Unit, "unsignedB" = C::Unit, "clamp" = C::Unit))]
pub struct DotOp<'a> {
    #[slot(source_a_ty, name = "sourceA")]
    pub source_a: ValueId,
    #[slot(source_b_ty, name = "sourceB")]
    pub source_b: ValueId,
    #[slot(dest_d, name = "destC")]
    pub dest_c: ValueId,
    #[attr(name = "unsignedA")]
    pub unsigned_a: bool,
    #[attr(name = "unsignedB")]
    pub unsigned_b: bool,
    pub clamp: bool,
    pub source_a_ty: Type<'a>,
    pub source_b_ty: Type<'a>,
    pub dest_d: Type<'a>,
}
