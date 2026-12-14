use super::*;

/// MLIR wrapper for AMDGPU v_dot* intrinsics
#[mlir::op(
    "amdgpu.dot",
    format = "$sourceA `*` $sourceB `+` $destC attr-dict `:` type($sourceA) `,` type($sourceB) `,` type($destC)",
    traits(AnyTypeOf<(VectorOfLengthAndType<2, (F16, BF16, I16)>, VectorOfLengthAndType<4, (I8, F8E4M3FN, F8E5M2)>, VectorOfLengthAndType<8, I<4>>)>(source_a, source_b), AnyTypeOf<(F32, F16, BF16, I32)>(dest_c, dest_d), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(dest_c, dest_d), Dot(source_a, source_b, dest_c, unsigned_a, unsigned_b, clamp))
)]
pub struct DotOp {
    #[name = "sourceA"]
    pub source_a: ValueId,
    #[name = "sourceB"]
    pub source_b: ValueId,
    #[name = "destC"]
    pub dest_c: ValueId,
    #[name = "unsignedA"]
    pub unsigned_a: bool,
    #[name = "unsignedB"]
    pub unsigned_b: bool,
    pub clamp: bool,
    #[name = "destD"]
    pub dest_d: Type<'static>,
}
