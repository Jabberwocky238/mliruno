use super::*;

#[mlir::op(
    "nvvm.mapa",
    format = "$a`,` $b attr-dict `:` type($a) `->` type($res)"
)]
pub struct MapaOp {
    pub a: ValueId,
    #[dtype(is = i32)]
    pub b: ValueId,
    pub res: Type<'static>,
}
