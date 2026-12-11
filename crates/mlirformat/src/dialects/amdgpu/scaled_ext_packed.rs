use super::*;

/// Extend a vector of packed floating point values
#[mlir::op(
    "amdgpu.scaled_ext_packed",
    format = "attr-dict $source `[` $index `]` `,` $scale `:` type($source) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ScaledExtPackedOp {
    pub source: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    #[attr(int = "i32")]
    pub index: Attribute<'static>,
    pub res: Type<'static>,
}
