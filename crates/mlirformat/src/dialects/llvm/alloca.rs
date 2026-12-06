use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.alloca", generic_only,
    results(res)
)]
pub struct AllocaOp {
    #[slot(array_size_ty, name = "arraySize")]
    pub array_size: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    pub elem_type: Attribute<'static>,
    pub inalloca: bool,
    pub array_size_ty: Type<'static>,
    pub res: Type<'static>,
}
