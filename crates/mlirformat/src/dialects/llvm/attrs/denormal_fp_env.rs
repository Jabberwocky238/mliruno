use crate::mlir;
use crate::dialects::llvm::DenormalModeKind;

/// 非规格化数的处理
#[mlir::attr(
    "llvm.denormal_fpenv",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct DenormalFPEnv {
    pub default_output_mode: DenormalModeKind,
    pub default_input_mode: DenormalModeKind,
    pub float_output_mode: DenormalModeKind,
    pub float_input_mode: DenormalModeKind,
}
