//! Instructions (LLVM's `Instruction`): what each one is ([`Op`]), its operands ([`Inst::args`],
//! in the order LLVM IR writes them) and its result's type.
//!
//! The operands of each kind, in `args`:
//!
//! | op | args |
//! |---|---|
//! | `Ret` | the value, if any |
//! | `CondBr` | the condition |
//! | `Switch` | the value (the cases' values are in the op) |
//! | `IndirectBr` | the address |
//! | `Resume` | the value |
//! | `Bin`, `ICmp`, `FCmp` | the two operands |
//! | `FNeg`, `Cast`, `Freeze` | the operand |
//! | `Select` | the condition, the true value, the false value |
//! | `Alloca` | the count, if written |
//! | `Load` | the pointer |
//! | `Store` | the value, the pointer |
//! | `Gep` | the base, the indices |
//! | `Call`, `Invoke` | the callee, the arguments |
//! | `LandingPad` | the clauses' values |
//! | `Phi` | the incoming values (their blocks are in the op) |
//! | `ExtractValue` | the aggregate |
//! | `InsertValue` | the aggregate, the element |
//! | `ExtractElement` | the vector, the index |
//! | `InsertElement` | the vector, the element, the index |
//! | `ShuffleVector` | the two vectors |
//! | `VaArg` | the `va_list` pointer |
//! | `AtomicRmw` | the pointer, the value |
//! | `CmpXchg` | the pointer, the expected value, the new value |

use alloc::string::String;
use alloc::vec::Vec;

use super::func::{BlockId, CallAttrs};
use super::ty::Type;
use super::value::{Constant, GepFlags, IntFlags, Value};

/// An instruction of a function: an index into its `insts`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InstId(pub u32);

/// An instruction.
#[derive(Clone, Debug, PartialEq)]
pub struct Inst {
    pub op: Op,
    /// The result's type (`void` when there is none).
    pub ty: Type,
    pub args: Vec<Value>,
    /// Its name (`%x`); `None` for a numbered one, which the printer numbers.
    pub name: Option<String>,
}

/// What an instruction is, and what of it is not an operand.
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    Ret,
    Br(BlockId),
    CondBr(BlockId, BlockId),
    Switch { default: BlockId, cases: Vec<(Constant, BlockId)> },
    /// `indirectbr ptr %a, [label %x, ...]`: to the block the address is of, one of these.
    IndirectBr(Vec<BlockId>),
    Unreachable,
    Resume,
    Bin(BinOp, Flags),
    FNeg(FastMath),
    ICmp(IPred, bool),
    FCmp(FPred, FastMath),
    Cast(CastOp, Flags),
    Select(FastMath),
    Alloca { elem: Type, align: Option<u64>, addrspace: u32 },
    Load { align: Option<u64>, volatile: bool, atomic: Option<Atomic> },
    Store { align: Option<u64>, volatile: bool, atomic: Option<Atomic> },
    Gep { elem: Type, flags: GepFlags },
    Call(Call),
    Invoke { call: Call, normal: BlockId, unwind: BlockId },
    LandingPad { cleanup: bool, catch: Vec<bool> },
    Phi { blocks: Vec<BlockId>, fmf: FastMath },
    ExtractValue(Vec<u32>),
    InsertValue(Vec<u32>),
    ExtractElement,
    InsertElement,
    ShuffleVector(Vec<i32>),
    Freeze,
    VaArg,
    AtomicRmw { op: RmwOp, align: Option<u64>, volatile: bool, atomic: Atomic },
    CmpXchg { align: Option<u64>, volatile: bool, weak: bool, success: Atomic, failure: Ordering },
    Fence(Atomic),
}

impl Op {
    /// Whether it ends a block.
    pub fn is_terminator(&self) -> bool {
        matches!(self, Self::Ret | Self::Br(_) | Self::CondBr(..) | Self::Switch { .. } | Self::IndirectBr(_) | Self::Unreachable | Self::Resume | Self::Invoke { .. })
    }

    /// The blocks it branches to.
    pub fn successors(&self) -> Vec<BlockId> {
        match self {
            Self::Br(b) => alloc::vec![*b],
            Self::CondBr(t, f) => alloc::vec![*t, *f],
            Self::Switch { default, cases } => core::iter::once(*default).chain(cases.iter().map(|c| c.1)).collect(),
            Self::IndirectBr(bs) => bs.clone(),
            Self::Invoke { normal, unwind, .. } => alloc::vec![*normal, *unwind],
            _ => Vec::new(),
        }
    }

    /// The blocks it branches to, to rewrite.
    pub fn successors_mut(&mut self) -> Vec<&mut BlockId> {
        match self {
            Self::Br(b) => alloc::vec![b],
            Self::CondBr(t, f) => alloc::vec![t, f],
            Self::Switch { default, cases } => core::iter::once(default).chain(cases.iter_mut().map(|c| &mut c.1)).collect(),
            Self::IndirectBr(bs) => bs.iter_mut().collect(),
            Self::Invoke { normal, unwind, .. } => alloc::vec![normal, unwind],
            _ => Vec::new(),
        }
    }
}

/// The flags of a binary instruction or a cast: an integer one's `nuw` / `nsw` / `exact` /
/// `disjoint` / `nneg`, a float one's fast-math flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Flags {
    pub int: IntFlags,
    pub nneg: bool,
    pub fmf: FastMath,
}

/// Fast-math flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct FastMath {
    pub reassoc: bool,
    pub nnan: bool,
    pub ninf: bool,
    pub nsz: bool,
    pub arcp: bool,
    pub contract: bool,
    pub afn: bool,
}

impl FastMath {
    /// All of them: `fast`.
    pub fn is_fast(self) -> bool {
        self.reassoc && self.nnan && self.ninf && self.nsz && self.arcp && self.contract && self.afn
    }

    pub fn is_empty(self) -> bool {
        self == Self::default()
    }

    pub fn fast() -> Self {
        Self { reassoc: true, nnan: true, ninf: true, nsz: true, arcp: true, contract: true, afn: true }
    }
}

/// A call or an invoke: what is not an operand.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Call {
    /// The callee's function type.
    pub fty: Type,
    pub tail: Tail,
    /// The calling convention, as written (`fastcc`, `cc 10`); empty for C's.
    pub cc: String,
    pub fmf: FastMath,
    pub attrs: CallAttrs,
    /// A `musttail` call of a varargs function forwarding its own variable arguments (`...`
    /// last in its argument list).
    pub forwards_varargs: bool,
}

/// `tail`, `musttail`, `notail` of a call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tail {
    #[default]
    None,
    Tail,
    MustTail,
    NoTail,
}

/// An atomic access's ordering, and its scope (`syncscope("...")`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Atomic {
    pub ordering: Ordering,
    pub scope: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Ordering {
    Unordered,
    Monotonic,
    Acquire,
    Release,
    AcqRel,
    SeqCst,
}

macro_rules! keywords {
    ($(#[$m:meta])* $name:ident { $($v:ident = $k:literal),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $name { $($v),* }

        impl $name {
            /// Its keyword in LLVM IR.
            pub fn keyword(self) -> &'static str {
                match self { $(Self::$v => $k),* }
            }

            /// The one whose keyword is `w`.
            pub fn parse(w: &str) -> Option<Self> {
                match w { $($k => Some(Self::$v),)* _ => None }
            }

            /// Every one.
            pub fn all() -> &'static [Self] {
                &[$(Self::$v),*]
            }
        }
    };
}

keywords!(
    /// The binary instructions.
    BinOp {
        Add = "add", Sub = "sub", Mul = "mul", UDiv = "udiv", SDiv = "sdiv", URem = "urem", SRem = "srem",
        Shl = "shl", LShr = "lshr", AShr = "ashr", And = "and", Or = "or", Xor = "xor",
        FAdd = "fadd", FSub = "fsub", FMul = "fmul", FDiv = "fdiv", FRem = "frem",
    }
);

impl BinOp {
    pub fn is_float(self) -> bool {
        matches!(self, Self::FAdd | Self::FSub | Self::FMul | Self::FDiv | Self::FRem)
    }

    pub fn is_shift(self) -> bool {
        matches!(self, Self::Shl | Self::LShr | Self::AShr)
    }

    /// Whether `a op b` is `b op a`.
    pub fn is_commutative(self) -> bool {
        matches!(self, Self::Add | Self::Mul | Self::And | Self::Or | Self::Xor | Self::FAdd | Self::FMul)
    }
}

keywords!(
    /// The casts.
    CastOp {
        Trunc = "trunc", ZExt = "zext", SExt = "sext", FPTrunc = "fptrunc", FPExt = "fpext",
        FPToUI = "fptoui", FPToSI = "fptosi", UIToFP = "uitofp", SIToFP = "sitofp",
        PtrToInt = "ptrtoint", IntToPtr = "inttoptr", BitCast = "bitcast", AddrSpaceCast = "addrspacecast",
    }
);

keywords!(
    /// `icmp`'s predicates.
    IPred { Eq = "eq", Ne = "ne", Ugt = "ugt", Uge = "uge", Ult = "ult", Ule = "ule", Sgt = "sgt", Sge = "sge", Slt = "slt", Sle = "sle" }
);

impl IPred {
    /// The predicate of the operands swapped (`a < b` is `b > a`).
    pub fn swapped(self) -> Self {
        match self {
            Self::Eq | Self::Ne => self,
            Self::Ugt => Self::Ult,
            Self::Uge => Self::Ule,
            Self::Ult => Self::Ugt,
            Self::Ule => Self::Uge,
            Self::Sgt => Self::Slt,
            Self::Sge => Self::Sle,
            Self::Slt => Self::Sgt,
            Self::Sle => Self::Sge,
        }
    }

    /// The predicate that is true when this one is false.
    pub fn inverse(self) -> Self {
        match self {
            Self::Eq => Self::Ne,
            Self::Ne => Self::Eq,
            Self::Ugt => Self::Ule,
            Self::Uge => Self::Ult,
            Self::Ult => Self::Uge,
            Self::Ule => Self::Ugt,
            Self::Sgt => Self::Sle,
            Self::Sge => Self::Slt,
            Self::Slt => Self::Sge,
            Self::Sle => Self::Sgt,
        }
    }

    pub fn is_signed(self) -> bool {
        matches!(self, Self::Sgt | Self::Sge | Self::Slt | Self::Sle)
    }
}

keywords!(
    /// `fcmp`'s predicates.
    FPred {
        False = "false", Oeq = "oeq", Ogt = "ogt", Oge = "oge", Olt = "olt", Ole = "ole", One = "one", Ord = "ord",
        Uno = "uno", Ueq = "ueq", Ugt = "ugt", Uge = "uge", Ult = "ult", Ule = "ule", Une = "une", True = "true",
    }
);

keywords!(
    /// `atomicrmw`'s operations.
    RmwOp {
        Xchg = "xchg", Add = "add", Sub = "sub", And = "and", Nand = "nand", Or = "or", Xor = "xor",
        Max = "max", Min = "min", UMax = "umax", UMin = "umin", FAdd = "fadd", FSub = "fsub", FMax = "fmax", FMin = "fmin",
        FMaximum = "fmaximum", FMinimum = "fminimum", UIncWrap = "uinc_wrap", UDecWrap = "udec_wrap",
        USubCond = "usub_cond", USubSat = "usub_sat",
    }
);

impl Ordering {
    pub fn keyword(self) -> &'static str {
        match self {
            Self::Unordered => "unordered",
            Self::Monotonic => "monotonic",
            Self::Acquire => "acquire",
            Self::Release => "release",
            Self::AcqRel => "acq_rel",
            Self::SeqCst => "seq_cst",
        }
    }

    pub fn parse(w: &str) -> Option<Self> {
        Some(match w {
            "unordered" => Self::Unordered,
            "monotonic" => Self::Monotonic,
            "acquire" => Self::Acquire,
            "release" => Self::Release,
            "acq_rel" => Self::AcqRel,
            "seq_cst" => Self::SeqCst,
            _ => return None,
        })
    }
}
