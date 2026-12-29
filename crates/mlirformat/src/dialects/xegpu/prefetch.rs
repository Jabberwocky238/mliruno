use super::*;

use mlircontext::Attr;

/// prefetches a set of scattered data points to cache
#[mlir::op(
    "xegpu.prefetch",
    format = "$source `[` $offsets `]` prop-dict attr-dict `:` type(operands)",
    traits(AnyTypeOf<XeGPU_GatherScatterBaseAddrType>(source), XegpuPrefetch(source, offsets, l1_hint, l2_hint, l3_hint, offset_align_byte, layout), I64Attr(offset_align_byte))
)]
pub struct PrefetchOp {
    pub source: ValueId,
    pub offsets: ValueId,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l1_hint: Option<Attr>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l2_hint: Option<Attr>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l3_hint: Option<Attr>,
    #[attr(int = "i64")]
    pub offset_align_byte: Option<Attr>,
    pub layout: Option<Attr>,
}
