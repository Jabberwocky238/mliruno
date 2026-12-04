#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.lifetime.end", format = "$ptr attr-dict `:` qualified(type($ptr))")]
pub struct LifetimeEndOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    pub ptr_ty: Type<'a>,
}
