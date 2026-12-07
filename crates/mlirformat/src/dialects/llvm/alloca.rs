use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.alloca",
    generic_only
)]
pub struct AllocaOp {
    #[name = "arraySize"]
    pub array_size: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    pub elem_type: Attribute<'static>,
    pub inalloca: bool,
    pub res: Type<'static>,
}
