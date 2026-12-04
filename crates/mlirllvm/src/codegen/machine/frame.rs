//! What the backends that keep every value in a frame slot share (i386, MIPS, RV32I): the frame
//! layout, the legalized instructions' operands as they read them, and the code they give.
//!
//! A slot is eight bytes below the frame pointer and holds a value's bytes from its start: each
//! op reads its operands from their slots into scratch registers (an integer narrower than a
//! register zero- or sign-extended as it is read), computes, and stores its result at its width.
//! That is LLVM's fast selector at `-O0` without its register allocator. From `O1`
//! (`Optimism`) the integers get callee-saved registers instead (`Homes`): a linear scan over
//! their live intervals, each value in one register or its slot for the whole function.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::vec::Vec;

use crate::codegen::lir::{BlockId, Function, InstId, Op, Val};
use crate::codegen::OptLevel;
use crate::ir::{Error, FloatKind, IPred, Type};

use super::{Allocas, Constant, Func, Interval, MachineCode, Mvt};

/// How much a slot backend optimizes, chosen when it is made (`X86Emit { optimism }`).
///
/// - `O0`: LLVM's fast selector without a register allocator, every value in its frame slot.
/// - `O1`: registers allocated: each integer value in a callee-saved register for its whole life
///   where one is free (linear scan, the longest-lived spilled), so an op reads and writes
///   registers instead of memory.
/// - `O2`: `O1`, and a value no call crosses may take a register a call clobbers (no save);
///   an integer constant is put where it is read instead of living anywhere (rematerialized);
///   an `icmp` only its `llvm.cond_br` reads is that branch's compare (`blt`, `cmp` + `jl`).
/// - `O3`: `O2`, and floats in registers as well (`xmm3`..`xmm7` where no call crosses them;
///   MIPS's callee-saved and free caller-saved FPU registers); RV32I has none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Optimism {
    #[default]
    O0,
    O1,
    O2,
    O3,
}

impl Optimism {
    /// Whether values get registers.
    pub fn allocates(self) -> bool {
        self >= Optimism::O1
    }

    /// Whether constants are rematerialized, compares fused into branches, and registers a call
    /// clobbers allocated.
    pub fn o2(self) -> bool {
        self >= Optimism::O2
    }

    /// Whether floats get registers too.
    pub fn o3(self) -> bool {
        self >= Optimism::O3
    }
}

impl From<OptLevel> for Optimism {
    fn from(level: OptLevel) -> Optimism {
        match level {
            OptLevel::O0 => Optimism::O0,
            OptLevel::O1 => Optimism::O1,
            OptLevel::O2 => Optimism::O2,
            OptLevel::O3 => Optimism::O3,
        }
    }
}

/// The registers a target allocates: those a call keeps, those it may clobber (that none of the
/// lowering's own temporaries or argument registers are), and the ops that are calls.
#[derive(Clone, Copy)]
pub struct Pools<'p, R> {
    pub kept: &'p [R],
    pub clobbered: &'p [R],
    pub calls_at: &'p dyn Fn(InstId) -> bool,
}

/// A call: the instructions that are calls for a slot backend that makes no libcalls.
pub fn is_call(f: &Func<'_>, i: InstId) -> bool {
    Interval::clobbers(f, i)
}

/// The `icmp`s of `f` that are the compare of the conditional branch right after them and
/// nothing else (`O2` fuses each into that branch).
pub fn fused_compares(f: &Func<'_>) -> BTreeSet<InstId> {
    let mut out = BTreeSet::new();
    for &b in &f.layout {
        if let [.., cmp, br] = f.insts_of(b)[..]
            && matches!(f.op(cmp), Op::ICmp(_))
            && matches!(f.op(br), Op::CondBr { .. })
            && let Some(c) = f.result(cmp)
            && f.args(br).first() == Some(&c)
            && f.users(c).len() == 1
        {
            out.insert(cmp);
        }
    }
    out
}

/// The predicate of the `icmp` `i`.
pub fn icmp_pred(f: &Func<'_>, i: InstId) -> Result<IPred, Error> {
    match f.op(i) {
        Op::ICmp(p) => Ok(*p),
        _ => Err(Error("not an icmp".into())),
    }
}

/// Where a value lives: a register, or its slot (an offset from the frame pointer).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Home<R> {
    Reg(R),
    Slot(i32),
}

/// The registers values live in, and the callee-saved ones the function uses (it saves them).
pub struct Homes<R> {
    pub regs: BTreeMap<Val, R>,
    pub saved: Vec<R>,
}

impl<R: Copy + PartialEq> Homes<R> {
    /// No value in a register (`O0`).
    pub fn none() -> Homes<R> {
        Homes { regs: BTreeMap::new(), saved: Vec::new() }
    }

    /// Linear scan of the live intervals of `f`'s values that `fits` takes: over `kept` (registers
    /// a call keeps, which the function saves) and, from `O2`, for a value no call crosses (one
    /// of `calls_at`'s ops), `clobbered` first (registers a call may change, which it need not
    /// save). A value without a free register takes the one of the active value that lives
    /// longest, if that lives longer than it and the register is one it may have; that value
    /// goes to its slot.
    pub fn of(f: &Func<'_>, optimism: Optimism, pools: Pools<'_, R>, fits: impl Fn(Val) -> bool) -> Result<Homes<R>, Error> {
        if !optimism.allocates() {
            return Ok(Self::none());
        }
        let clobbered = if optimism.o2() { pools.clobbered } else { &[] };
        let mut regs = BTreeMap::new();
        let mut active: Vec<(u32, Val, R)> = Vec::new();
        let mut saved = Vec::new();
        for iv in Interval::of_with(f, &BTreeMap::new(), pools.calls_at)? {
            if !fits(iv.value) {
                continue;
            }
            active.retain(|&(hi, ..)| hi >= iv.lo);
            let allowed = |r: &R| pools.kept.contains(r) || !iv.across_call && clobbered.contains(r);
            let order = if iv.across_call { &[][..] } else { clobbered };
            let free = order.iter().chain(pools.kept).copied().find(|&r| !active.iter().any(|&(.., a)| a == r));
            let r = match free {
                Some(r) => r,
                None => {
                    let victim = (0..active.len()).filter(|&k| allowed(&active[k].2)).max_by_key(|&k| active[k].0);
                    let Some(k) = victim.filter(|&k| active[k].0 > iv.hi) else { continue };
                    let (_, spilled, r) = active.swap_remove(k);
                    regs.remove(&spilled);
                    r
                }
            };
            if pools.kept.contains(&r) && !saved.contains(&r) {
                saved.push(r);
            }
            regs.insert(iv.value, r);
            active.push((iv.hi, iv.value, r));
        }
        Ok(Homes { regs, saved })
    }

    pub fn reg(&self, v: Val) -> Option<R> {
        self.regs.get(&v).copied()
    }

    /// A jump's block-argument copies (`Ops::moves`) as steps in an order that reads each home
    /// before it is written: a copy whose destination no other copy still reads goes first, and
    /// a cycle (`(a, b) -> (b, a)`) is broken by one value through a scratch slot.
    pub fn copies(&self, frame: &Frame, moves: &[(Val, Val)]) -> Result<Vec<Step>, Error> {
        #[derive(Clone, Copy)]
        enum Src {
            Value(Val),
            Scratch(usize),
        }
        let home = |v: Val| -> Result<Home<R>, Error> { Ok(self.reg(v).map_or(Home::Slot(frame.slot(v)?), Home::Reg)) };
        // (source, its home if still there, destination, its home)
        let mut pending: Vec<(Src, Option<Home<R>>, Val, Home<R>)> = Vec::new();
        for &(s, d) in moves {
            let (hs, hd) = (home(s)?, home(d)?);
            if hs != hd {
                pending.push((Src::Value(s), Some(hs), d, hd));
            }
        }
        let mut steps = Vec::new();
        let mut scratch = 0;
        while !pending.is_empty() {
            let free = pending.iter().position(|&(.., hd)| !pending.iter().any(|&(_, hs, ..)| hs == Some(hd)));
            if let Some(i) = free {
                let (s, _, d, _) = pending.remove(i);
                steps.push(match s {
                    Src::Value(v) => Step::Copy(v, d),
                    Src::Scratch(k) => Step::Unstash(k, d),
                });
                continue;
            }
            // Only cycles are left, each of values in their homes.
            let Some(&(Src::Value(v), Some(hv), ..)) = pending.iter().find(|m| matches!(m.0, Src::Value(_))) else {
                return Err(Error("block argument copies that cannot be ordered".into()));
            };
            steps.push(Step::Stash(v, scratch));
            for m in &mut pending {
                if m.1 == Some(hv) {
                    *m = (Src::Scratch(scratch), None, m.2, m.3);
                }
            }
            scratch += 1;
        }
        Ok(steps)
    }
}

/// One step of a jump's block-argument copies (`Homes::copies`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// A value into a block parameter.
    Copy(Val, Val),
    /// A value into scratch slot `k` (`Frame::scratch` + `SLOT * k`), before its home is written.
    Stash(Val, usize),
    /// Scratch slot `k` into a block parameter, of the type of the value stashed there.
    Unstash(usize, Val),
}

/// Where a function's values and `alloca`s are, as offsets from its frame pointer.
pub struct Frame {
    pub blocks: Vec<BlockId>,
    pub slots: BTreeMap<Val, i32>,
    pub allocas: BTreeMap<Val, i32>,
    /// The first of the slots block arguments are copied through when a jump's copies overlap.
    pub scratch: i32,
    /// The bytes from the frame pointer down to the stack pointer, a multiple of 16.
    pub size: i32,
}

/// A slot's bytes.
pub const SLOT: i32 = 8;

impl Frame {
    /// The frame of `f`: `top` bytes below the frame pointer the prologue keeps (saved registers),
    /// then the slots and allocas, then `bottom` bytes at the stack pointer (outgoing arguments).
    /// `bias` is the frame pointer's distance past a 16-byte boundary, which an alloca's alignment counts from.
    pub fn of(f: &Func<'_>, top: i32, bottom: i32, bias: i32) -> Result<Frame, Error> {
        let blocks: Vec<BlockId> = f.layout.clone();
        let mut slots = BTreeMap::new();
        let mut next = -top;
        let mut most = 0;
        for &block in &blocks {
            most = most.max(f.blk(block).params.len());
            for &a in &f.blk(block).params {
                next -= SLOT;
                slots.insert(a, next);
            }
            for &op in f.insts_of(block) {
                for &r in &f.inst(op).results {
                    next -= SLOT;
                    slots.insert(r, next);
                }
            }
        }
        next -= SLOT * i32::try_from(most).map_err(|_| Error("too many block arguments".into()))?;
        let scratch = next;
        let mut allocas = BTreeMap::new();
        for (v, size, align) in Allocas::of(f) {
            let size = i32::try_from(size).map_err(|_| Error("an alloca larger than a frame".into()))?;
            // At least the alignment of its size (up to 8): clang moves a struct coerced to registers
            // with loads of the registers' width (an `i32` of a 2-aligned `{i16, i8}`, an `i64` of a
            // 4-aligned struct), which MIPS traps on misaligned.
            let natural = u32::try_from(size).unwrap_or(1).max(1).next_power_of_two().min(8) as i32;
            let align = i32::try_from(align).unwrap_or(16).min(16).max(natural);
            next = ((next - size + bias) & !(align - 1)) - bias;
            allocas.insert(v, next);
        }
        let size = (-next + bottom + 15) & !15;
        Ok(Frame { blocks, slots, allocas, scratch, size })
    }

    pub fn slot(&self, v: Val) -> Result<i32, Error> {
        self.slots.get(&v).copied().ok_or_else(|| Error("a value defined outside the function".into()))
    }
}

/// A pointer's offset: constant bytes, or a value times `1 << shift` bytes.
#[derive(Clone, Copy, Debug)]
pub enum Index {
    Bytes(i64),
    Scaled(Val, u32),
}

/// The legalized instructions as the slot backends read them; `ptr` is the pointer's type (`i32`
/// or `i64`).
pub struct Ops;

impl Ops {
    pub fn operand(f: &Func<'_>, i: InstId, k: usize) -> Result<Val, Error> {
        f.args(i).get(k).copied().ok_or_else(|| Error(format!("{:?} needs operand {k}", f.op(i))))
    }

    pub fn result(f: &Func<'_>, i: InstId) -> Result<Val, Error> {
        f.result(i).ok_or_else(|| Error(format!("{:?} has no result", f.op(i))))
    }

    /// The value type of `v`, a pointer a `ptr`; wider integers than `ptr` are not supported.
    pub fn mvt(f: &Func<'_>, v: Val, ptr: Mvt) -> Result<Mvt, Error> {
        Self::of_type(f.ty(v), ptr)
    }

    pub fn of_type(t: &Type, ptr: Mvt) -> Result<Mvt, Error> {
        let m = match t {
            Type::Float(FloatKind::Float) => Mvt::F32,
            Type::Float(FloatKind::Double) => Mvt::F64,
            Type::Ptr(_) => ptr,
            t => Mvt::try_from(t)?,
        };
        if !m.is_float() && m.bits() > ptr.bits() {
            return Err(Error(format!("{t} is wider than a register (i{} values are not supported)", m.bits())));
        }
        Ok(m)
    }

    /// The bits of an integer value: its width (a pointer's is `ptr`'s).
    pub fn bits(f: &Func<'_>, v: Val, ptr: Mvt) -> Result<u32, Error> {
        Ok(match f.ty(v) {
            Type::Int(w) => *w,
            t => Self::of_type(t, ptr)?.bits(),
        })
    }

    /// The constant `v` is, sign-extended, if an integer constant defines it.
    pub fn constant(f: &Func<'_>, v: Val) -> Option<i64> {
        let def = f.def_of(v)?;
        let Type::Int(width) = *f.ty(v) else { return None };
        if !matches!(f.op(def), Op::Int(_)) {
            return None;
        }
        let bits = Constant::bits(f, def, Mvt::I64)?.cast_signed();
        Some(if width >= 64 { bits } else { bits << (64 - width) >> (64 - width) })
    }

    /// A conditional branch's condition and its two successors with their arguments.
    pub fn cond_br(f: &Func<'_>, i: InstId) -> Result<(Val, [(BlockId, Vec<Val>); 2]), Error> {
        let Op::CondBr { then, else_, .. } = *f.op(i) else { return Err(Error("not a conditional branch".into())) };
        let c = Self::operand(f, i, 0)?;
        Ok((c, [(then, f.branch_args(i, 0).to_vec()), (else_, f.branch_args(i, 1).to_vec())]))
    }

    /// The copies a jump to `to` with `values` makes: (source, block parameter), the ones that
    /// change.
    pub fn moves(f: &Func<'_>, values: &[Val], to: BlockId) -> Result<Vec<(Val, Val)>, Error> {
        let params = &f.blk(to).params;
        if params.len() != values.len() {
            return Err(Error("a jump with the wrong number of block arguments".into()));
        }
        Ok(values.iter().copied().zip(params.iter().copied()).filter(|(s, d)| s != d).collect())
    }

    /// A pointer plus an offset: its base and the offset.
    pub fn gep(f: &Func<'_>, i: InstId) -> Result<(Val, Index), Error> {
        let Op::Gep(off) = *f.op(i) else { return Err(Error("not a getelementptr".into())) };
        let base = Self::operand(f, i, 0)?;
        Ok((base, match off {
            Some(c) => Index::Bytes(c),
            None => Index::Scaled(Self::operand(f, i, 1)?, 0),
        }))
    }

    /// The machine code of every function of `fs` by `code`, on `x`: in the order they come.
    pub fn codes<X: moremath::Executor + Sync>(fs: &[Function], x: &X, code: &(dyn Fn(&Function) -> Result<MachineCode, Error> + Sync)) -> Result<Vec<MachineCode>, Error> {
        let tasks: Vec<_> = fs.iter().map(|f| move || code(f)).collect();
        moremath::Executor::execute(x, tasks).into_iter().collect()
    }
}
