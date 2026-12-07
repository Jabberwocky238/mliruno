use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.landingpad",
    generic_only
)]
pub struct LandingpadOp {
    pub operand: Vec<ValueId>,
    pub cleanup: bool,
    pub res: Type<'static>,
}
