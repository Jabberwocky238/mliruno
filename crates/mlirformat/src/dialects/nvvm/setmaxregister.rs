use super::*;

#[mlir::op(
    "nvvm.setmaxregister",
    format = "$action $regCount attr-dict",
    traits(I32Attr(reg_count), SetMaxRegister(reg_count))
)]
pub struct SetMaxRegisterOp {
    #[name = "regCount"]
    #[attr(int = "i32")]
    pub reg_count: Attribute<'static>,
    #[attr(dialect = "nvvm<action")]
    pub action: Attribute<'static>,
}
