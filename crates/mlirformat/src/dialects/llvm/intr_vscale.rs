#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("llvm.intr.vscale", results(res))]
pub struct vscale<'a> {
    pub res: Type<'a>,
}
