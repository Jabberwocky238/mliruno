use super::*;

#[mlir::op(
    "sparse_tensor.sort",
    format = "$algorithm $n `,` $xy (`jointly` $ys^)? attr-dict `:` type($xy) (`jointly` type($ys)^)?",
    traits(Index(n), Strided1DMemRefOf<(AnyInteger, Index)>(xy), Strided1DMemRefOf<AnyType>(ys)),
    verify(Sort(n, xy, ys, perm_map, ny))
)]
pub struct SortOp {
    #[dtype(is = index)]
    pub n: ValueId,
    pub xy: ValueId,
    pub ys: Vec<ValueId>,
    pub perm_map: Attribute<'static>,
    pub ny: Option<Attribute<'static>>,
    pub algorithm: SortKind,
}
