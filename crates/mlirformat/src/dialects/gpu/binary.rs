use super::*;

#[mlir::op(
    "gpu.binary",
    format = "$sym_name ` ` (`<` $offloadingHandler^ `>`)? attr-dict $objects"
)]
pub struct BinaryOp {
    #[attr(symbol)]
    pub sym_name: Attribute<'static>,
    #[name = "offloadingHandler"]
    #[attr(default = "#gpu.select_object")]
    pub offloading_handler: Option<Attribute<'static>>,
    pub objects: Attribute<'static>,
}
