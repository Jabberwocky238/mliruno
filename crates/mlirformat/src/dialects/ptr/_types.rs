#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// The ptr ops of a custom form of MLIR's C++


// ---- from ptr.gen.rs ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum AtomicOrdering {
    #[serde(rename = "not_atomic")]
    NotAtomic,
    #[serde(rename = "unordered")]
    Unordered,
    #[serde(rename = "monotonic")]
    Monotonic,
    #[serde(rename = "acquire")]
    Acquire,
    #[serde(rename = "release")]
    Release,
    #[serde(rename = "acq_rel")]
    AcqRel,
    #[serde(rename = "seq_cst")]
    SeqCst,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum PtrAddFlags {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "nusw")]
    Nusw,
    #[serde(rename = "nuw")]
    Nuw,
    #[serde(rename = "inbounds")]
    Inbounds,
}
