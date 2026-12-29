use alloc::string::String;

use mlircontext::Ty;

use crate::mlir;

/// `!quant.calibrated<f32<-0.998:1.2321>>`
#[mlir::ty(
    "quant.calibrated",
    format = "`<` float_type($expressed) `<` float($min) `` `:` `` float($max) `>` `>`"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalibratedQuantized {
    pub expressed: Ty,
    pub min: String,
    pub max: String,
}
