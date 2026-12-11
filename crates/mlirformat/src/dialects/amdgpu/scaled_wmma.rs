use super::*;

/// MLIR wrapper for scaled wmma instructions
#[mlir::op(
    "amdgpu.scaled_wmma",
    format = "$m `` `x` `` $n `` `x` `` $k ` ` `(` $scaleA `*` $sourceA `)` `*` `(` $scaleB `*` $sourceB `)` `+` $destC attr-dict `:` type($scaleA) `,` type($sourceA) `,` type($scaleB) `,` type($sourceB) `,` type($destC)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(dest_c, dest_d))
)]
pub struct ScaledWMMAOp {
    #[attr(int = "i32")]
    pub m: Attribute<'static>,
    #[attr(int = "i32")]
    pub n: Attribute<'static>,
    #[attr(int = "i32")]
    pub k: Attribute<'static>,
    #[name = "sourceA"]
    pub source_a: ValueId,
    #[name = "sourceB"]
    pub source_b: ValueId,
    #[name = "destC"]
    pub dest_c: ValueId,
    #[name = "scaleA"]
    pub scale_a: ValueId,
    #[attr(int = "i32")]
    pub a_first_scale_lane: Attribute<'static>,
    #[name = "scaleB"]
    pub scale_b: ValueId,
    #[attr(int = "i32")]
    pub b_first_scale_lane: Attribute<'static>,
    #[name = "destD"]
    pub dest_d: Type<'static>,
}
