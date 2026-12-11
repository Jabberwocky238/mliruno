use super::*;

/// MLIR wrapper for wmma instructions
#[mlir::op(
    "amdgpu.wmma",
    format = "$m `` `x` `` $n `` `x` `` $k $sourceA `*` $sourceB `+` $destC attr-dict `:` type($sourceA) `,` type($sourceB) `,` type($destC)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(dest_c, dest_d))
)]
pub struct WMMAOp {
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
    #[name = "subwordOffset"]
    #[attr(int = "i32", default = "0")]
    pub subword_offset: Option<Attribute<'static>>,
    #[name = "unsignedA"]
    pub unsigned_a: bool,
    #[name = "unsignedB"]
    pub unsigned_b: bool,
    pub clamp: bool,
    #[name = "destD"]
    pub dest_d: Type<'static>,
}
