use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use crate::BlockId;
use crate::Attribute;
use crate::Dim;
use crate::Op;
use crate::Parse;
use crate::Print;
use crate::Parser;
use crate::Printer;
use crate::R;
use crate::Shaped;
use crate::ShapedKind;
use crate::Str;
use crate::Type;
use crate::ValueId;
use crate::mlir;

mod _syntax;
use _syntax::*;
mod _types;
pub use _types::*;
mod assert;
pub use assert::*;
mod br;
pub use br::*;
mod switch;
pub use switch::*;

#[mlir::dialect(
    "cf",
    ops = [Br, CondBr, Assert, Switch],
    dependents = ["arith"]
)]
pub struct CfDialect;
