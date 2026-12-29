use super::*;

use mlircontext::Attr;

/// load a set of scattered data points from memory.
#[mlir::op(
    "xegpu.load",
    format = "$source `[` $offsets `]` `,` $mask prop-dict attr-dict `:` type(operands) `->` type($value)",
    traits(AnyTypeOf<XeGPU_GatherScatterBaseAddrType>(source), LoadGather(source, offsets, mask, chunk_size, l1_hint, l2_hint, l3_hint, layout, contiguity, value), ReadsAny, I64Attr(chunk_size), I64Attr(contiguity))
)]
pub struct LoadGatherOp {
    pub source: ValueId,
    pub offsets: ValueId,
    pub mask: ValueId,
    #[attr(int = "i64")]
    pub chunk_size: Option<Attr>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l1_hint: Option<Attr>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l2_hint: Option<Attr>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l3_hint: Option<Attr>,
    pub layout: Option<Attr>,
    #[attr(int = "i64")]
    pub contiguity: Option<Attr>,
    pub value: Ty,
}
