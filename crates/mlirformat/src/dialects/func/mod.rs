use alloc::string::String;
use alloc::vec;
use alloc::format;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use crate::Attribute;
use crate::FunctionType;
use crate::NamedAttr;
use crate::Op;
use crate::Parse;
use crate::Print;
use crate::Parser;
use crate::Printer;
use crate::R;
use crate::Reborrow;
use crate::RegionId;
use crate::Str;
use crate::Type;
use crate::ValueId;
use crate::mlir;

mod call;
pub use call::*;
mod call_indirect;
pub use call_indirect::*;
mod constant;
pub use constant::*;
mod func;
pub use func::*;
mod r#return;
pub use r#return::*;

#[mlir::dialect(
    "func",
    ops = [FuncOp, Return, Call, Constant, CallIndirect],
    materializer
)]
pub struct FuncDialect;
