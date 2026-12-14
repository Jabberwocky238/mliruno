use super::*;

/// Extend a wave-wide matrix of packed floating point values
#[mlir::op(
    "amdgpu.scaled_ext_packed_matrix",
    format = "attr-dict $source `scale` `(` $scale `)` `blockSize` `(` $blockSize `)` `firstScaleLane` `(` $firstScaleLane`)` `firstScaleByte` `(` $firstScaleByte `)` `:` type($source) `,` type($scale) `->` type($res)",
    traits(ConfinedAttr<I32Attr, IntIsOneOf<16, 32>>(block_size), ConfinedAttr<I32Attr, IntIsOneOf<0, 16>>(first_scale_lane), ConfinedAttr<I32Attr, (IntMinValue<0>, IntMaxValue<3>)>(first_scale_byte), FixedVectorOfLengthAndType<4, F8E8M0FNU>(scale), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ScaledExtPackedMatrix(source, block_size, first_scale_lane, first_scale_byte))
)]
pub struct ScaledExtPackedMatrixOp {
    pub source: ValueId,
    pub scale: ValueId,
    #[name = "blockSize"]
    #[attr(int = "i32")]
    pub block_size: Attribute<'static>,
    #[name = "firstScaleLane"]
    #[attr(int = "i32")]
    pub first_scale_lane: Attribute<'static>,
    #[name = "firstScaleByte"]
    #[attr(int = "i32")]
    pub first_scale_byte: Attribute<'static>,
    pub res: Type<'static>,
}
