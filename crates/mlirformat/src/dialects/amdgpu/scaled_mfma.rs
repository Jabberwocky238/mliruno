use super::*;

/// MLIR wrapper for CDNA scaled mfma instructions
#[mlir::op(
    "amdgpu.scaled_mfma",
    format = "$m `` `x` `` $n `` `x` `` $k ` ` `(` $scalesA `[` $scalesIdxA `]` `*` $sourceA `)` `*` `(` $scalesB `[` $scalesIdxB `]` `*` $sourceB `)` `+` $destC attr-dict `:` type($scalesA) `,` type($sourceA) `,` type($scalesB) `,` type($sourceB) `,` type($destC)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(dest_c, dest_d))
)]
pub struct ScaledMFMAOp {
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
    #[name = "scalesA"]
    pub scales_a: ValueId,
    #[name = "scalesB"]
    pub scales_b: ValueId,
    #[name = "scalesIdxA"]
    #[attr(int = "i32")]
    pub scales_idx_a: Attribute<'static>,
    #[name = "scalesIdxB"]
    #[attr(int = "i32")]
    pub scales_idx_b: Attribute<'static>,
    #[name = "destD"]
    pub dest_d: Type<'static>,
}
