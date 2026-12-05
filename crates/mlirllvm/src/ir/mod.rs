//! LLVM IR in memory (LLVM's `IR/`): types, constants, instructions, functions, modules; read
//! from `.ll` text ([`parse`]) and written back (`Display`).
//!
//! A function keeps its instructions and blocks in arenas ([`Function::insts`],
//! [`Function::blocks`]) and their order apart ([`Function::layout`], [`Block::insts`]); an
//! operand is a [`Value`]: an instruction's result, a parameter or a constant.

mod declare;
#[path = "intrinsic_attrs.gen.rs"]
mod intrinsic_attrs;
mod float;
mod func;
mod inst;
mod lex;
mod module;
mod parse;
mod print;
mod ty;
mod upgrade;
pub(crate) use upgrade::intrinsic_base;
mod value;

use alloc::string::String;
use core::fmt;

pub(crate) use declare::declaration;
use declare::memory_meet;
pub(crate) use float::{classify, exact_inverse, from_f64, max_exponent};
pub use func::{Attr, Block, BlockId, CallAttrs, Function, Param, ParamAttrs};
pub use inst::{Atomic, BinOp, Bundles, Call, CastOp, FPred, FastMath, Flags, IPred, Inst, InstId, Op, Ordering, RmwOp, Tail};
pub use module::{Global, Module};
pub use parse::parse;
pub use ty::{FloatKind, FunctionType, TargetType, Type};
pub use value::{ConstExpr, ConstKind, Constant, GepFlags, InlineAsm, IntFlags, Value, sign_extend, truncate};

/// An error of reading, checking or compiling LLVM IR.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(pub String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(feature = "std")]
impl std::error::Error for Error {}

#[cfg(test)]
mod tests;
