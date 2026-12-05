//! The legalized function: what the legalizer leaves of LLVM IR for instruction selection, as
//! LLVM's SelectionDAG builder sees it. Every value is one register's worth (a scalar, a pointer,
//! or on a target with vectors a vector register); a call may have several results, a return
//! several values, a block several parameters (a value of the source split in scalars); a
//! constant is an instruction with a result, as the selector materializes it.
//!
//! What a block holds: constants ([`Op::Int`], [`Op::Float`], [`Op::Zero`], [`Op::Undef`], the
//! address of a symbol [`Op::Addr`] or of a thread-local one [`Op::TlsAddr`]), the integer and
//! float arithmetic, compares, `select`, the casts between scalars, loads and stores of a
//! scalar, a pointer plus a byte offset ([`Op::Gep`]), `alloca` of bytes, direct and indirect
//! calls, the branches, `ret`, `unreachable`, `fence`, inline assembly, `va_start`,
//! `stacksave` / `stackrestore`, the float and bit operations a target has ([`Math`]) and the
//! vector lanes' extraction, insertion and shuffles.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::ir::{BinOp, CastOp, FPred, Flags, IPred, InlineAsm, Ordering, Type};

/// A value: a block's parameter or an instruction's result.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Val(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlockId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InstId(pub u32);

/// What the legalizer says of each scalar argument of a call (the callee's address not counted)
/// and each parameter of a function: the argument of the source it is part of, that argument's
/// size and alignment, and how the ABI passes it. A backend places a group as its target's ABI
/// places that argument (a composite is not split between registers and the stack on AAPCS64, a
/// two-word scalar is 8-aligned on the RV32 stack, ...).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ArgAbi {
    pub group: u32,
    pub size: u32,
    pub align: u32,
    pub flags: u8,
}

impl ArgAbi {
    /// A word of a `byval` struct's copy: passed in the stack argument area, never in a register.
    pub const MEMORY: u8 = 1;
    /// The hidden pointer to the result's memory (`sret`): `x8` on AArch64; an i386 callee pops it.
    pub const SRET: u8 = 2;
    pub const SEXT: u8 = 4;
    pub const ZEXT: u8 = 8;
    /// A member of a homogeneous float aggregate (up to four floats of one kind).
    pub const HFA: u8 = 16;
    /// Part of an aggregate (an array or a struct).
    pub const COMPOSITE: u8 = 32;

    pub fn has(self, flag: u8) -> bool {
        self.flags & flag != 0
    }
}

/// The float and bit operations a target selects as instructions, from the intrinsics kept for
/// it ([`crate::intrinsics::Intrinsic::machine`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Math {
    Sqrt,
    Fabs,
    Floor,
    Ceil,
    Trunc,
    Round,
    Rint,
    MinNum,
    MaxNum,
    /// `a * b + c`, rounded once.
    Fma,
    Bswap,
    /// Leading zeros.
    Ctlz,
}

impl Math {
    fn keyword(self) -> &'static str {
        match self {
            Self::Sqrt => "sqrt",
            Self::Fabs => "fabs",
            Self::Floor => "floor",
            Self::Ceil => "ceil",
            Self::Trunc => "ftrunc",
            Self::Round => "round",
            Self::Rint => "rint",
            Self::MinNum => "minnum",
            Self::MaxNum => "maxnum",
            Self::Fma => "fma",
            Self::Bswap => "bswap",
            Self::Ctlz => "ctlz",
        }
    }
}

/// A call's callee: a symbol, or the address its first operand is.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Callee {
    Direct(String),
    Indirect,
}

/// What an instruction is; its operands are [`Inst::args`], its results [`Inst::results`].
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// An integer of the result's width (the low bits of the `u128`).
    Int(u128),
    /// A float's bits.
    Float(u128),
    /// Zero of the result's type: `null`, `0`, `0.0`, a vector of zeros.
    Zero,
    Undef,
    /// The address of a function or a global.
    Addr(String),
    /// The address of a `thread_local` global in the running thread.
    TlsAddr(String),
    Bin(BinOp, Flags),
    FNeg,
    ICmp(IPred),
    FCmp(FPred),
    /// `cond, a, b`
    Select,
    Cast(CastOp),
    /// `addr`; its result is the scalar loaded.
    Load { align: u64, volatile: bool },
    /// `value, addr`
    Store { align: u64, volatile: bool },
    /// `base + offset`: the constant's, or (`None`) the second operand's bytes.
    Gep(Option<i64>),
    /// `bytes`: a frame object of that many bytes (a count that may vary).
    Alloca { align: u64 },
    /// The arguments (after the callee's address, if indirect), each with its [`ArgAbi`]; `fixed`
    /// is how many scalars are the named arguments of a variadic callee.
    Call { callee: Callee, abi: Vec<ArgAbi>, fixed: Option<u32> },
    /// The arguments are the destination's parameters.
    Br(BlockId),
    /// `cond`, the first block's arguments (`then_args` of them), the second's.
    CondBr { then: BlockId, then_args: u32, else_: BlockId },
    Ret,
    Unreachable,
    Fence(Ordering),
    /// The operands, then the results, as the constraints say.
    InlineAsm(Box<InlineAsm>),
    /// `va_list`
    VaStart,
    StackSave,
    StackRestore,
    Math(Math),
    /// `vector, index`
    ExtractElement,
    /// `vector, value, index`
    InsertElement,
    /// `a, b`, the mask
    Shuffle(Vec<i32>),
    /// An instruction a plugin brings to the target, by its name: the operands, then the
    /// results (a call of a plugin's intrinsic kept for the target; the backend asks its
    /// [`crate::codegen::Insts`] for the encoding).
    Ext(String),
}

impl Op {
    pub fn is_terminator(&self) -> bool {
        matches!(self, Self::Br(_) | Self::CondBr { .. } | Self::Ret | Self::Unreachable)
    }

    /// Whether removing it, unused, changes nothing.
    pub fn is_pure(&self) -> bool {
        !matches!(self, Self::Store { .. } | Self::Load { volatile: true, .. } | Self::Call { .. } | Self::Fence(_) | Self::InlineAsm(_) | Self::Ext(_) | Self::VaStart | Self::StackSave | Self::StackRestore | Self::Alloca { .. }) && !self.is_terminator()
    }

    /// Whether it is a constant: made anew where it is used costs nothing but its instruction.
    pub fn is_constant(&self) -> bool {
        matches!(self, Self::Int(_) | Self::Float(_) | Self::Zero | Self::Undef | Self::Addr(_))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Inst {
    pub op: Op,
    pub args: Vec<Val>,
    pub results: Vec<Val>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    pub params: Vec<Val>,
    pub insts: Vec<InstId>,
}

/// A function legalized for a target.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Function {
    pub name: String,
    /// Whether it is seen outside its object file.
    pub global: bool,
    /// The ABI of each parameter of the entry block.
    pub params: Vec<ArgAbi>,
    pub variadic: bool,
    /// A JIT's stencil template (the string attribute `"stencil"`): the backend emits it as a
    /// [`crate::codegen::Stencil`].
    pub stencil: bool,
    /// Each value's type.
    pub values: Vec<Type>,
    pub insts: Vec<Inst>,
    pub blocks: Vec<Block>,
    /// The blocks in their order; the first is the entry.
    pub layout: Vec<BlockId>,
}

impl Function {
    pub fn new(name: String) -> Self {
        Self { name, ..Self::default() }
    }

    pub fn entry(&self) -> BlockId {
        self.layout[0]
    }

    pub fn ty(&self, v: Val) -> &Type {
        &self.values[v.0 as usize]
    }

    pub fn value(&mut self, ty: Type) -> Val {
        self.values.push(ty);
        Val(self.values.len() as u32 - 1)
    }

    /// A new block at the end of the layout, its parameters of `params`' types.
    pub fn block(&mut self, params: &[Type]) -> BlockId {
        let params = params.iter().map(|t| self.value(t.clone())).collect();
        self.blocks.push(Block { params, insts: Vec::new() });
        let b = BlockId(self.blocks.len() as u32 - 1);
        self.layout.push(b);
        b
    }

    /// `op` on `args` with results of `tys`, at the end of `b`.
    pub fn push(&mut self, b: BlockId, op: Op, args: Vec<Val>, tys: &[Type]) -> InstId {
        let results = tys.iter().map(|t| self.value(t.clone())).collect();
        self.insts.push(Inst { op, args, results });
        let i = InstId(self.insts.len() as u32 - 1);
        self.blocks[b.0 as usize].insts.push(i);
        i
    }

    pub fn inst(&self, i: InstId) -> &Inst {
        &self.insts[i.0 as usize]
    }

    pub fn inst_mut(&mut self, i: InstId) -> &mut Inst {
        &mut self.insts[i.0 as usize]
    }

    pub fn blk(&self, b: BlockId) -> &Block {
        &self.blocks[b.0 as usize]
    }

    pub fn blk_mut(&mut self, b: BlockId) -> &mut Block {
        &mut self.blocks[b.0 as usize]
    }

    /// The block's instructions.
    pub fn block_insts(&self, b: BlockId) -> impl Iterator<Item = (InstId, &Inst)> {
        self.blk(b).insts.iter().map(|&i| (i, self.inst(i)))
    }

    /// The block's last instruction.
    pub fn terminator(&self, b: BlockId) -> Option<InstId> {
        self.blk(b).insts.last().copied().filter(|&i| self.inst(i).op.is_terminator())
    }

    /// The blocks `b` branches to.
    pub fn successors(&self, b: BlockId) -> Vec<BlockId> {
        match self.terminator(b).map(|t| &self.inst(t).op) {
            Some(Op::Br(d)) => alloc::vec![*d],
            Some(Op::CondBr { then, else_, .. }) => alloc::vec![*then, *else_],
            _ => Vec::new(),
        }
    }

    /// The arguments a branch passes to its `n`th successor.
    pub fn branch_args(&self, i: InstId, n: usize) -> &[Val] {
        let inst = self.inst(i);
        match (&inst.op, n) {
            (Op::Br(_), 0) => &inst.args,
            (Op::CondBr { then_args, .. }, 0) => &inst.args[1..1 + *then_args as usize],
            (Op::CondBr { then_args, .. }, 1) => &inst.args[1 + *then_args as usize..],
            _ => &[],
        }
    }

    /// The instruction whose result `v` is, if any (not a block parameter).
    pub fn def(&self, v: Val) -> Option<InstId> {
        self.layout.iter().flat_map(|&b| self.blk(b).insts.iter()).copied().find(|&i| self.inst(i).results.contains(&v))
    }

    /// Each value's defining instruction (block parameters have none).
    pub fn defs(&self) -> Vec<Option<InstId>> {
        let mut out = alloc::vec![None; self.values.len()];
        for &b in &self.layout {
            for &i in &self.blk(b).insts {
                for r in &self.inst(i).results {
                    out[r.0 as usize] = Some(i);
                }
            }
        }
        out
    }

    /// How many times each value is an operand.
    pub fn uses(&self) -> Vec<u32> {
        let mut out = alloc::vec![0; self.values.len()];
        for &b in &self.layout {
            for &i in &self.blk(b).insts {
                for a in &self.inst(i).args {
                    out[a.0 as usize] += 1;
                }
            }
        }
        out
    }

    /// Every operand `from` replaced by `to`.
    pub fn replace_uses(&mut self, from: Val, to: Val) {
        for inst in &mut self.insts {
            for a in &mut inst.args {
                if *a == from {
                    *a = to;
                }
            }
        }
    }
}

impl fmt::Display for Val {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "%{}", self.0)
    }
}

impl fmt::Display for BlockId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bb{}", self.0)
    }
}

/// `v, v, ...`
fn list(f: &mut fmt::Formatter<'_>, vs: &[Val]) -> fmt::Result {
    for (n, v) in vs.iter().enumerate() {
        if n > 0 {
            f.write_str(", ")?;
        }
        write!(f, "{v}")?;
    }
    Ok(())
}

impl fmt::Display for Function {
    /// A text for tests and debugging: `%n` values with their types where they are made,
    /// `bbN(%p: t, ...)` blocks.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{} {}(", if self.global { "" } else { "internal " }, if self.variadic { "variadic" } else { "func" }, self.name)?;
        writeln!(f, ") {{")?;
        for &b in &self.layout {
            write!(f, "{b}(")?;
            for (n, p) in self.blk(b).params.iter().enumerate() {
                if n > 0 {
                    f.write_str(", ")?;
                }
                write!(f, "{p}: {}", self.ty(*p))?;
            }
            writeln!(f, "):")?;
            for (_, inst) in self.block_insts(b) {
                f.write_str("  ")?;
                if !inst.results.is_empty() {
                    for (n, r) in inst.results.iter().enumerate() {
                        if n > 0 {
                            f.write_str(", ")?;
                        }
                        write!(f, "{r}: {}", self.ty(*r))?;
                    }
                    f.write_str(" = ")?;
                }
                match &inst.op {
                    Op::Int(v) => write!(f, "int {}", *v as i128)?,
                    Op::Float(v) => write!(f, "float {v:#x}")?,
                    Op::Zero => f.write_str("zero")?,
                    Op::Undef => f.write_str("undef")?,
                    Op::Addr(s) => write!(f, "addr @{s}")?,
                    Op::TlsAddr(s) => write!(f, "tlsaddr @{s}")?,
                    Op::Bin(op, _) => write!(f, "{}", op.keyword())?,
                    Op::FNeg => f.write_str("fneg")?,
                    Op::ICmp(p) => write!(f, "icmp {}", p.keyword())?,
                    Op::FCmp(p) => write!(f, "fcmp {}", p.keyword())?,
                    Op::Select => f.write_str("select")?,
                    Op::Cast(c) => write!(f, "{}", c.keyword())?,
                    Op::Load { align, volatile } => write!(f, "load{} align {align}", if *volatile { " volatile" } else { "" })?,
                    Op::Store { align, volatile } => write!(f, "store{} align {align}", if *volatile { " volatile" } else { "" })?,
                    Op::Gep(Some(o)) => write!(f, "gep +{o}")?,
                    Op::Gep(None) => f.write_str("gep")?,
                    Op::Alloca { align } => write!(f, "alloca align {align}")?,
                    Op::Call { callee: Callee::Direct(s), fixed, .. } => write!(f, "call @{s}{}", fixed.map_or(String::new(), |n| alloc::format!(" fixed {n}")))?,
                    Op::Call { callee: Callee::Indirect, fixed, .. } => write!(f, "call indirect{}", fixed.map_or(String::new(), |n| alloc::format!(" fixed {n}")))?,
                    Op::Br(d) => write!(f, "br {d}")?,
                    Op::CondBr { then, else_, .. } => write!(f, "condbr {then} {else_}")?,
                    Op::Ret => f.write_str("ret")?,
                    Op::Unreachable => f.write_str("unreachable")?,
                    Op::Fence(o) => write!(f, "fence {}", o.keyword())?,
                    Op::InlineAsm(a) => write!(f, "asm {:?}", String::from_utf8_lossy(&a.asm))?,
                    Op::Ext(n) => write!(f, "ext {n}")?,
                    Op::VaStart => f.write_str("va_start")?,
                    Op::StackSave => f.write_str("stacksave")?,
                    Op::StackRestore => f.write_str("stackrestore")?,
                    Op::Math(m) => f.write_str(m.keyword())?,
                    Op::ExtractElement => f.write_str("extractelement")?,
                    Op::InsertElement => f.write_str("insertelement")?,
                    Op::Shuffle(mask) => write!(f, "shuffle {mask:?}")?,
                }
                if !inst.args.is_empty() {
                    f.write_str(" ")?;
                    list(f, &inst.args)?;
                }
                writeln!(f)?;
            }
        }
        writeln!(f, "}}")
    }
}
