use super::*;

/// `ml_program.token`：新的顺序令牌（`!ml_program.token`）
#[mlir::op(
    "ml_program.token",
    format = "attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<MLProgram_TokenType>(token))
)]
pub struct TokenOp {
    #[dtype(is = "!ml_program.token")]
    pub token: Ty,
}
