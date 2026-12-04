use crate::Str;
use core::fmt;
use core::fmt::Write;
use alloc::format;
use crate::Attribute;
use crate::Extended;
use crate::Op;
use crate::Parse;
use crate::Print;
use crate::Parser;
use crate::Printer;
use crate::R;
use crate::Type;
use crate::ValueId;
use crate::mlir;

mod add;
pub use add::*;
mod and;
pub use and::*;
mod bool_constant;
pub use bool_constant::*;
mod casts;
pub use casts::*;
mod castu;
pub use castu::*;
mod ceildivs;
pub use ceildivs::*;
mod ceildivu;
pub use ceildivu::*;
mod cmp;
pub use cmp::*;
mod constant;
pub use constant::*;
mod divs;
pub use divs::*;
mod divu;
pub use divu::*;
mod floordivs;
pub use floordivs::*;
mod maxs;
pub use maxs::*;
mod maxu;
pub use maxu::*;
mod mins;
pub use mins::*;
mod minu;
pub use minu::*;
mod mul;
pub use mul::*;
mod or;
pub use or::*;
mod rems;
pub use rems::*;
mod remu;
pub use remu::*;
mod shl;
pub use shl::*;
mod shrs;
pub use shrs::*;
mod shru;
pub use shru::*;
mod sizeof;
pub use sizeof::*;
mod sub;
pub use sub::*;
mod xor;
pub use xor::*;

#[mlir::dialect(
    "index",
    ops = [AddOp, SubOp, MulOp, DivSOp, DivUOp, CeilDivSOp, CeilDivUOp, FloorDivSOp, RemSOp, RemUOp, MaxSOp, MaxUOp, MinSOp, MinUOp, ShlOp, ShrSOp, ShrUOp, AndOp, OrOp, XOrOp, CastSOp, CastUOp, ConstantOp, BoolConstantOp, SizeOfOp, CmpOp],
    materializer
)]
pub struct IndexDialect;
