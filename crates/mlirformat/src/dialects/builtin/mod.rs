use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use crate::Attribute;
use crate::NamedAttr;
use crate::Op;
use crate::Parse;
use crate::Print;
use crate::Parser;
use crate::Printer;
use crate::R;
use crate::RegionId;
use crate::Type;
use crate::ValueId;
use crate::mlir;

mod _types;
pub use _types::*;
mod module;
pub use module::*;

#[mlir::dialect(
    "builtin",
    ops = [ModuleOp, UnrealizedConversionCast]
)]
pub struct BuiltinDialect;
