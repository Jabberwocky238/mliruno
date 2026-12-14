use super::*;

/// prefetches a set of scattered data points to cache
#[mlir::op(
    "xegpu.prefetch",
    format = "$source `[` $offsets `]` prop-dict attr-dict `:` type(operands)",
    traits(AnyTypeOf<XeGPU_GatherScatterBaseAddrType>(source), Prefetch(source, offsets, l1_hint, l2_hint, l3_hint, offset_align_byte, layout), I64Attr(offset_align_byte))
)]
pub struct PrefetchOp {
    pub source: ValueId,
    pub offsets: ValueId,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l1_hint: Option<Attribute<'static>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l2_hint: Option<Attribute<'static>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l3_hint: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub offset_align_byte: Option<Attribute<'static>>,
    pub layout: Option<Attribute<'static>>,
}
