#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// The smt ops of a custom form of MLIR's C++


// ---- from smt.gen.rs ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum BVCmpPredicate {
    #[serde(rename = "slt")]
    Slt,
    #[serde(rename = "sle")]
    Sle,
    #[serde(rename = "sgt")]
    Sgt,
    #[serde(rename = "sge")]
    Sge,
    #[serde(rename = "ult")]
    Ult,
    #[serde(rename = "ule")]
    Ule,
    #[serde(rename = "ugt")]
    Ugt,
    #[serde(rename = "uge")]
    Uge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum IntPredicate {
    #[serde(rename = "lt")]
    Lt,
    #[serde(rename = "le")]
    Le,
    #[serde(rename = "gt")]
    Gt,
    #[serde(rename = "ge")]
    Ge,
}
