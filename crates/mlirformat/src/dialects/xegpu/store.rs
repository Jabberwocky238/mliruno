use super::*;

/// store data to scattered memory locations.
#[mlir::op(
    "xegpu.store",
    format = "$value `,` $dest `[` $offsets `]` `,` $mask prop-dict attr-dict `:` type(operands)",
    traits(AnyTypeOf<XeGPU_GatherScatterBaseAddrType>(dest), StoreScatter(value, dest, offsets, mask, chunk_size, l1_hint, l2_hint, l3_hint, layout, contiguity), WritesAny, I64Attr(chunk_size), I64Attr(contiguity))
)]
pub struct StoreScatterOp {
    pub value: ValueId,
    pub dest: ValueId,
    pub offsets: ValueId,
    pub mask: ValueId,
    #[attr(int = "i64")]
    pub chunk_size: Option<Attribute<'static>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l1_hint: Option<Attribute<'static>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l2_hint: Option<Attribute<'static>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l3_hint: Option<Attribute<'static>>,
    pub layout: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub contiguity: Option<Attribute<'static>>,
}
