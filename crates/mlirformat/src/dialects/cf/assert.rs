use super::*;

#[mlir::op(
    "cf.assert",
    format = "$arg `,` $msg attr-dict",
    traits(WritesAny, I1(arg))
)]
pub struct Assert {
    #[dtype(is = i1)]
    pub arg: ValueId,
    pub msg: String,
}
