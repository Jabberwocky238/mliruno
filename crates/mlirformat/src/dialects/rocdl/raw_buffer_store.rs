#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("rocdl.raw.buffer.store", format = "$vdata `,` $rsrc `,` $offset `,` $soffset `,` custom<CachePolicy>($aux) attr-dict `:` type($vdata)")]
pub struct RawBufferStoreOp<'a> {
    #[slot(vdata_ty)]
    pub vdata: ValueId,
    #[slot(rsrc_ty)]
    pub rsrc: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    #[slot(soffset_ty)]
    pub soffset: ValueId,
    pub aux: Option<Attribute<'a>>,
    pub vdata_ty: Type<'a>,
    #[dtype(is = "vector<4xi32>")]
    pub rsrc_ty: Type<'a>,
    #[dtype(is = i32)]
    pub offset_ty: Type<'a>,
    #[dtype(is = i32)]
    pub soffset_ty: Type<'a>,
}
