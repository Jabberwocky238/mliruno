//! The `vcix` dialect, as upstream's `VCIXOps.td`, `LLVMTypes.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use mlirformat::mlir;
use mlirformat::Attribute;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::Str;
use mlirformat::Type;
use mlirformat::ValueId;
use mlirformat::__Vec as Vec;

mod v_iv;
pub use v_iv::*;
mod v_sv;
pub use v_sv::*;

/// The `vcix` dialect.
#[mlircontext::dialect(
    "vcix",
    ops = [
        BinaryImmOp<'a>,
        BinaryOp<'a>,
    ]
)]
#[derive(mlir::Ops)]
pub enum VcixDialect<'a> {}
