#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// The memref ops of a custom form of MLIR's C++


// ---- from memref.gen.rs ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum AtomicRMWKind {
    #[serde(rename = "addf")]
    Addf,
    #[serde(rename = "addi")]
    Addi,
    #[serde(rename = "andi")]
    Andi,
    #[serde(rename = "assign")]
    Assign,
    #[serde(rename = "maximumf")]
    Maximumf,
    #[serde(rename = "maxnumf")]
    Maxnumf,
    #[serde(rename = "maxs")]
    Maxs,
    #[serde(rename = "maxu")]
    Maxu,
    #[serde(rename = "minimumf")]
    Minimumf,
    #[serde(rename = "minnumf")]
    Minnumf,
    #[serde(rename = "mins")]
    Mins,
    #[serde(rename = "minu")]
    Minu,
    #[serde(rename = "mulf")]
    Mulf,
    #[serde(rename = "muli")]
    Muli,
    #[serde(rename = "ori")]
    Ori,
    #[serde(rename = "xori")]
    Xori,
}
