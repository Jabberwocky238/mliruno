//! What the CPU targets share: the tables `scripts/isel.py` generates from LLVM's fast instruction
//! selectors (`Fast`, the `Isd` nodes, instruction operands), the legalized instructions each
//! node is, and the stencil conventions and liveness the backends use.

mod code;
#[path = "isd.gen.rs"]
mod isd;
mod dag;
mod func;
mod ops;
#[cfg(any(feature = "target.x86", feature = "target.mips32", feature = "target.mips64", feature = "target.riscv32"))]
mod frame;
#[cfg(any(feature = "target.x86_64", feature = "target.aarch64"))]
mod select;
mod template;

use crate::codegen::lir::{Math, Op};
use crate::ir::{BinOp, CastOp, Error, FloatKind, Type};

pub use code::*;
pub use isd::*;
pub use dag::*;
pub use func::Func;
pub use ops::{Edge, Ops};
#[cfg(any(feature = "target.x86", feature = "target.mips32", feature = "target.mips64", feature = "target.riscv32"))]
pub use frame::*;
#[cfg(any(feature = "target.x86_64", feature = "target.aarch64"))]
pub use select::*;
pub use template::*;

/// LLVM's simple value types: the scalar ones, and NEON's 64- and 128-bit vectors (only what a
/// lowering with `Legal::vectors` keeps).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mvt {
    I1,
    I8,
    I16,
    I32,
    I64,
    F32,
    F64,
    V8I8,
    V16I8,
    V4I16,
    V8I16,
    V2I32,
    V4I32,
    V2I64,
    V2F32,
    V4F32,
    V2F64,
}

impl Mvt {
    pub const fn bits(self) -> u32 {
        match self {
            Mvt::I1 => 1,
            Mvt::I8 => 8,
            Mvt::I16 => 16,
            Mvt::I32 | Mvt::F32 => 32,
            Mvt::I64 | Mvt::F64 | Mvt::V8I8 | Mvt::V4I16 | Mvt::V2I32 | Mvt::V2F32 => 64,
            Mvt::V16I8 | Mvt::V8I16 | Mvt::V4I32 | Mvt::V2I64 | Mvt::V4F32 | Mvt::V2F64 => 128,
        }
    }

    /// Whether the value lives in a float register: a float, or a vector.
    pub const fn is_float(self) -> bool {
        !matches!(self, Mvt::I1 | Mvt::I8 | Mvt::I16 | Mvt::I32 | Mvt::I64)
    }

    pub const fn is_vector(self) -> bool {
        self.lanes() > 1
    }

    pub const fn lanes(self) -> u32 {
        match self {
            Mvt::V16I8 => 16,
            Mvt::V8I8 | Mvt::V8I16 => 8,
            Mvt::V4I16 | Mvt::V4I32 | Mvt::V4F32 => 4,
            Mvt::V2I32 | Mvt::V2I64 | Mvt::V2F32 | Mvt::V2F64 => 2,
            _ => 1,
        }
    }

    /// A lane's type (a scalar's own).
    pub const fn elem(self) -> Mvt {
        match self {
            Mvt::V8I8 | Mvt::V16I8 => Mvt::I8,
            Mvt::V4I16 | Mvt::V8I16 => Mvt::I16,
            Mvt::V2I32 | Mvt::V4I32 => Mvt::I32,
            Mvt::V2I64 => Mvt::I64,
            Mvt::V2F32 | Mvt::V4F32 => Mvt::F32,
            Mvt::V2F64 => Mvt::F64,
            t => t,
        }
    }

    /// The vector of `n` lanes of `e`.
    pub fn vector(n: u32, e: Mvt) -> Result<Mvt, Error> {
        Ok(match (n, e) {
            (8, Mvt::I8) => Mvt::V8I8,
            (16, Mvt::I8) => Mvt::V16I8,
            (4, Mvt::I16) => Mvt::V4I16,
            (8, Mvt::I16) => Mvt::V8I16,
            (2, Mvt::I32) => Mvt::V2I32,
            (4, Mvt::I32) => Mvt::V4I32,
            (2, Mvt::I64) => Mvt::V2I64,
            (2, Mvt::F32) => Mvt::V2F32,
            (4, Mvt::F32) => Mvt::V4F32,
            (2, Mvt::F64) => Mvt::V2F64,
            _ => return Err(Error(alloc::format!("vectors of {n} x {e:?} are not supported"))),
        })
    }

    /// The type an integer of this width is selected as: `i1` as `i8`, as LLVM promotes it.
    pub const fn legal(self) -> Mvt {
        match self {
            Mvt::I1 => Mvt::I8,
            t => t,
        }
    }

    /// The narrowest integer type holding `bits`.
    pub fn int(bits: u32) -> Result<Mvt, Error> {
        Ok(match bits {
            1 => Mvt::I1,
            2..=8 => Mvt::I8,
            9..=16 => Mvt::I16,
            17..=32 => Mvt::I32,
            33..=64 => Mvt::I64,
            _ => return Err(Error(alloc::format!("i{bits} is wider than a register"))),
        })
    }
}

impl TryFrom<&Type> for Mvt {
    type Error = Error;

    /// A pointer is an `i64` (a 32-bit target's backend reads it as its own width).
    fn try_from(t: &Type) -> Result<Mvt, Error> {
        match t {
            Type::Int(w) => Mvt::int(*w),
            Type::Float(FloatKind::Float) => Ok(Mvt::F32),
            Type::Float(FloatKind::Double) => Ok(Mvt::F64),
            Type::Ptr(_) => Ok(Mvt::I64),
            Type::Vector { len, scalable: false, elem } => Mvt::vector(*len, Mvt::try_from(&**elem)?),
            t => Err(Error(alloc::format!("values of type {t} are not supported"))),
        }
    }
}

/// A fast-selector pattern's operands: registers, an immediate last, or one immediate (`i`) or
/// float immediate (`f`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kinds {
    R,
    Rr,
    Rrr,
    Ri,
    I,
    #[allow(dead_code, reason = "a float immediate: a fast-selector form no generated table uses yet")]
    F,
}

/// What a pattern emits: an instruction whose result is in the class, or a sub-register.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FastEmit<O, C, S> {
    Inst(O, C),
    Extract(S),
}

/// One pattern of LLVM's fast instruction selector: `node` over `vt` giving `ret`, its operands
/// `kinds` and immediate predicate; the node operands `copies` go to physical registers first,
/// `args` are the ones the instruction takes, in order.
#[derive(Clone, Copy, Debug)]
pub struct Fast<'t, O, C, P, S, R> {
    pub node: Isd,
    pub vt: Mvt,
    pub ret: Mvt,
    pub kinds: Kinds,
    pub pred: Option<P>,
    pub copies: &'t [(u8, R)],
    pub args: &'t [u8],
    pub emit: FastEmit<O, C, S>,
}

impl<'t, O: Copy, C: Copy, P: Copy, S: Copy, R: Copy> Fast<'t, O, C, P, S, R> {
    /// The first pattern for the node, types and kinds whose immediate predicate holds.
    pub fn find(all: &'t [Self], node: Isd, vt: Mvt, ret: Mvt, kinds: Kinds, imm: Option<i64>, holds: impl Fn(P, i64) -> bool) -> Option<&'t Self> {
        all.iter().find(|f| {
            f.node == node && f.vt == vt && f.ret == ret && f.kinds == kinds && f.pred.is_none_or(|p| imm.is_some_and(|i| holds(p, i)))
        })
    }
}

/// An instruction operand as the instruction lists it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperandKind {
    Reg,
    Imm,
    Mem,
    PcRel,
    Cond,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MachineOperand<C, E> {
    pub kind: OperandKind,
    pub class: Option<C>,
    /// How many machine operands it is (a memory reference is five on x86).
    pub subs: u8,
    pub encoder: E,
}

impl Isd {
    /// The node an instruction is, as `SelectionDAGBuilder` builds it, for the instructions a
    /// fast selector's patterns take as they are.
    pub fn of(op: &Op) -> Option<Isd> {
        Some(match op {
            Op::Bin(b, _) => match b {
                BinOp::Add => Isd::Add,
                BinOp::Sub => Isd::Sub,
                BinOp::Mul => Isd::Mul,
                BinOp::And => Isd::And,
                BinOp::Or => Isd::Or,
                BinOp::Xor => Isd::Xor,
                BinOp::Shl => Isd::Shl,
                BinOp::LShr => Isd::Srl,
                BinOp::AShr => Isd::Sra,
                BinOp::SDiv => Isd::Sdiv,
                BinOp::UDiv => Isd::Udiv,
                BinOp::FAdd => Isd::Fadd,
                BinOp::FSub => Isd::Fsub,
                BinOp::FMul => Isd::Fmul,
                BinOp::FDiv => Isd::Fdiv,
                BinOp::URem | BinOp::SRem | BinOp::FRem => return None,
            },
            Op::FNeg => Isd::Fneg,
            Op::Cast(c) => match c {
                CastOp::SExt => Isd::SignExtend,
                CastOp::ZExt => Isd::ZeroExtend,
                CastOp::Trunc => Isd::Truncate,
                CastOp::FPExt => Isd::FpExtend,
                CastOp::FPTrunc => Isd::FpRound,
                CastOp::SIToFP => Isd::SintToFp,
                CastOp::UIToFP => Isd::UintToFp,
                CastOp::FPToSI => Isd::FpToSint,
                CastOp::FPToUI => Isd::FpToUint,
                CastOp::BitCast => Isd::Bitcast,
                CastOp::PtrToInt | CastOp::IntToPtr | CastOp::AddrSpaceCast => return None,
            },
            Op::Math(m) => match m {
                Math::Sqrt => Isd::Fsqrt,
                Math::Fabs => Isd::Fabs,
                Math::Floor => Isd::Ffloor,
                Math::Ceil => Isd::Fceil,
                Math::Trunc => Isd::Ftrunc,
                Math::Round => Isd::Fround,
                Math::Rint => Isd::Frint,
                Math::MinNum => Isd::Fminnum,
                Math::MaxNum => Isd::Fmaxnum,
                Math::Bswap => Isd::Bswap,
                Math::Ctlz => Isd::Ctlz,
                Math::Fma => return None,
            },
            _ => return None,
        })
    }
}
