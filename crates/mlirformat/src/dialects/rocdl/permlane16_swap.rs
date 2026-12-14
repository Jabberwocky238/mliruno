use super::*;

#[mlir::op(
    "rocdl.permlane16.swap",
    format = "attr-dict $old `,` $src `,` $fi `,` $boundControl `:` `(` type($old) `,` type($src) `)` `->` type($res)",
    traits(I32(old), I32(src), AnyTypeOf<ROCDL_I32PairStruct>(res), I1Attr(fi), I1Attr(bound_control))
)]
pub struct Permlane16SwapOp {
    pub old: ValueId,
    pub src: ValueId,
    #[attr(int = "i1")]
    pub fi: Attribute<'static>,
    #[name = "boundControl"]
    #[attr(int = "i1")]
    pub bound_control: Attribute<'static>,
    #[dtype(stripped = "!llvm.struct")]
    pub res: Type<'static>,
}
