use super::*;

#[mlir::op(
    "nvvm.mapa",
    format = "$a`,` $b attr-dict `:` type($a) `->` type($res)",
    traits(AnyTypeOf<(LLVM_PointerInAddressSpace<0>, LLVM_PointerInAddressSpace<3>)>(a), I32(b), AnyTypeOf<(LLVM_PointerInAddressSpace<0>, LLVM_PointerInAddressSpace<7>)>(res), Mapa(a, res))
)]
pub struct MapaOp {
    pub a: ValueId,
    #[dtype(is = i32)]
    pub b: ValueId,
    pub res: Type<'static>,
}
