use super::*;

/// Round two floats into a packed vector of floats
#[mlir::op(
    "amdgpu.packed_scaled_trunc",
    format = "attr-dict $source `into` ($existing^):(`undef`)? `[` $index `]` `,` $scale `:` type($source) `to` type($res) (`into` type($existing)^)?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct PackedScaledTruncOp {
    pub source: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    #[attr(int = "i32")]
    pub index: Attribute<'static>,
    pub existing: Option<ValueId>,
    pub res: Type<'static>,
}
