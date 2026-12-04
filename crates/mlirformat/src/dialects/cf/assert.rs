use super::*;

#[mlir::op("cf.assert", format = "$arg `,` $msg attr-dict", effects(custom))]
pub struct Assert<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub msg: String,
    #[dtype(i1)]
    pub arg_ty: Type<'a>,
}
