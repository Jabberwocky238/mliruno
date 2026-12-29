use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::Ty;

use crate::mlir;

/// 按分位数存的类型 `!quant.quantile<ui4:f32, {-1.0,0.0,1.0}, <0:2>>`
#[mlir::ty(
    "quant.quantile",
    format = "`<` $storage `` `:` `` $quantile `,` `{` floats($quantiles) `}` (`,` ` ` range($min, $max)^)? `>`"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quantile {
    pub storage: Ty,
    pub quantile: Ty,
    pub quantiles: Vec<String>,
    pub min: Option<i64>,
    pub max: Option<i64>,
}
