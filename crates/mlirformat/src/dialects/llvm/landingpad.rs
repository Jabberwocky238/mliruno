use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.landingpad", generic_only,
    results(res)
)]
pub struct LandingpadOp {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub cleanup: bool,
    pub operand_ty: Vec<Type<'static>>,
    pub res: Type<'static>,
}
