
use mlircontext::Ty;

use crate::mlir;

/// `!quant.any<i8<-8:7>:f32>`
#[mlir::ty(
    "quant.any",
    format = "`<` quant_storage($signed, $storage, $min, $max) (`` `:` `` float_type($expressed)^)? `>`"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnyQuantized {
    pub signed: bool,
    pub storage: Ty,
    pub min: Option<i64>,
    pub max: Option<i64>,
    pub expressed: Option<Ty>,
}
