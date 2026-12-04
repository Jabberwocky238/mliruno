//! What the CPU targets share: the tables `scripts/isel.py` generates from LLVM's fast instruction
//! selectors (`Fast`, the `Isd` nodes, instruction operands), the llvm dialect ops each node is,
//! and the stencil conventions and liveness both backends use.

mod code;
#[path = "isd.gen.rs"]
mod isd;
mod dag;
#[cfg(any(feature = "target.x86", feature = "target.mips32", feature = "target.mips64", feature = "target.riscv32"))]
mod frame;
#[cfg(any(feature = "target.x86_64", feature = "target.aarch64"))]
mod select;
mod template;

use mlirformat::llvm_types::LlvmType;
use mlirformat::{Error, FloatKind, Type};

use crate::{Body, OpId};

pub use code::*;
pub use isd::*;
pub use dag::*;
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

impl TryFrom<&Type<'_>> for Mvt {
    type Error = Error;

    fn try_from(t: &Type<'_>) -> Result<Mvt, Error> {
        match t {
            Type::Integer { width, .. } => Mvt::int(*width),
            Type::Index => Ok(Mvt::I64),
            Type::Float(FloatKind::F32) => Ok(Mvt::F32),
            Type::Float(FloatKind::F64) => Ok(Mvt::F64),
            t if matches!(LlvmType::try_from(t), Ok(LlvmType::Ptr(_))) => Ok(Mvt::I64),
            Type::Shaped(s) if s.kind == mlirformat::ShapedKind::Vector => {
                let n = s.dims().unwrap_or_default().iter().product::<i64>();
                Mvt::vector(u32::try_from(n).unwrap_or(0), Mvt::try_from(&*s.elem)?)
            }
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
    /// The node an llvm dialect op is, as `SelectionDAGBuilder` builds it, for the ops a fast
    /// selector's patterns take as they are.
    pub fn of(body: &Body<'_>, op: OpId) -> Option<Isd> {
        Some(match &*body[op].name() {
            "llvm.add" => Isd::Add,
            "llvm.sub" => Isd::Sub,
            "llvm.mul" => Isd::Mul,
            "llvm.and" => Isd::And,
            "llvm.or" => Isd::Or,
            "llvm.xor" => Isd::Xor,
            "llvm.shl" => Isd::Shl,
            "llvm.lshr" => Isd::Srl,
            "llvm.ashr" => Isd::Sra,
            "llvm.sdiv" => Isd::Sdiv,
            "llvm.udiv" => Isd::Udiv,
            "llvm.fadd" => Isd::Fadd,
            "llvm.fsub" => Isd::Fsub,
            "llvm.fmul" => Isd::Fmul,
            "llvm.fdiv" => Isd::Fdiv,
            "llvm.fneg" => Isd::Fneg,
            "llvm.sext" => Isd::SignExtend,
            "llvm.zext" => Isd::ZeroExtend,
            "llvm.trunc" => Isd::Truncate,
            "llvm.fpext" => Isd::FpExtend,
            "llvm.fptrunc" => Isd::FpRound,
            "llvm.sitofp" => Isd::SintToFp,
            "llvm.uitofp" => Isd::UintToFp,
            "llvm.fptosi" => Isd::FpToSint,
            "llvm.fptoui" => Isd::FpToUint,
            "llvm.bitcast" => Isd::Bitcast,
            "llvm.intr.sqrt" => Isd::Fsqrt,
            "llvm.intr.fabs" => Isd::Fabs,
            "llvm.intr.floor" => Isd::Ffloor,
            "llvm.intr.ceil" => Isd::Fceil,
            "llvm.intr.trunc" => Isd::Ftrunc,
            "llvm.intr.round" => Isd::Fround,
            "llvm.intr.rint" => Isd::Frint,
            "llvm.intr.minnum" => Isd::Fminnum,
            "llvm.intr.maxnum" => Isd::Fmaxnum,
            "llvm.intr.bswap" => Isd::Bswap,
            "llvm.intr.ctlz" => Isd::Ctlz,
            _ => return None,
        })
    }
}
