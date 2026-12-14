use super::*;

#[mlir::op(
    "rocdl.iglp.opt",
    format = "$variant attr-dict",
    traits(IglpOpt(variant))
)]
pub struct IglpOptOp {
    #[attr(int = "i32")]
    pub variant: Attribute<'static>,
}
