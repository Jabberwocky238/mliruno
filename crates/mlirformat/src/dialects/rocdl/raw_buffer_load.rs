use super::*;

#[mlir::op(
    "rocdl.raw.buffer.load",
    format = "$rsrc `,` $offset `,` $soffset `,` $aux attr-dict `:` type($res)"
)]
pub struct RawBufferLoadOp {
    #[dtype(is = "vector<4xi32>")]
    pub rsrc: ValueId,
    #[dtype(is = i32)]
    pub offset: ValueId,
    #[dtype(is = i32)]
    pub soffset: ValueId,
    pub aux: CachePolicy,
    pub res: Type<'static>,
}
