use super::*;

#[mlir::op(
    "cf.assert",
    format = "$arg `,` $msg attr-dict"
)]
pub struct Assert {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub msg: String,
    #[dtype(is = i1)]
    pub arg_ty: Type<'static>,
}
