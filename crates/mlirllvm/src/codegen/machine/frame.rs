//! What the backends that keep every value in a frame slot share (i386, MIPS, RV32I): the frame
//! layout, the llvm dialect ops' operands as they read them, and the code they give.
//!
//! A slot is eight bytes below the frame pointer and holds a value's bytes from its start: each
//! op reads its operands from their slots into scratch registers (an integer narrower than a
//! register zero- or sign-extended as it is read), computes, and stores its result at its width.
//! That is LLVM's fast selector at `-O0` without its register allocator. From `O1`
//! (`Optimism`) the integers get callee-saved registers instead (`Homes`): a linear scan over
//! their live intervals, each value in one register or its slot for the whole function.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlirformat::llvm_types::LlvmType;
use mlirformat::{Attribute, Error, FloatKind, Type};

use super::{Allocas, Constant, Interval, Mvt, Template};
use mlirpass::OptLevel;
use crate::{BlockId, Body, OpId, ValueId};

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
    pub calls_at: &'p dyn Fn(OpId) -> bool,
}

/// An `llvm.call`: the ops that are calls for a slot backend that makes no libcalls.
pub fn is_call(body: &Body<'_>, op: OpId) -> bool {
    Interval::clobbers(body, op)
}

/// The `icmp`s of `f` that are the compare of the `llvm.cond_br` right after them and nothing
/// else (`O2` fuses each into that branch).
pub fn fused_compares(body: &Body<'_>, f: OpId) -> BTreeSet<OpId> {
    let region = body[f].regions[0];
    let mut reads: BTreeMap<ValueId, usize> = BTreeMap::new();
    for &b in body[region].blocks.iter() {
        for op in body.block_ops(b) {
            for &v in body[op].operands.iter() {
                *reads.entry(v).or_default() += 1;
            }
        }
    }
    let mut out = BTreeSet::new();
    for &b in body[region].blocks.iter() {
        let ops = body.block_ops(b);
        if let [.., cmp, br] = ops[..]
            && body[cmp].name == "llvm.icmp"
            && body[br].name == "llvm.cond_br"
            && let Some(&c) = body[cmp].results.first()
            && body[br].operands.first() == Some(&c)
            && reads.get(&c) == Some(&1)
        {
            out.insert(cmp);
        }
    }
    out
}

/// Where a value lives: a register, or its slot (an offset from the frame pointer).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Home<R> {
    Reg(R),
    Slot(i32),
}

/// The registers values live in, and the callee-saved ones the function uses (it saves them).
pub struct Homes<R> {
    pub regs: BTreeMap<ValueId, R>,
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
    pub fn of(body: &Body<'_>, f: OpId, optimism: Optimism, pools: Pools<'_, R>, fits: impl Fn(ValueId) -> bool) -> Result<Homes<R>, Error> {
        if !optimism.allocates() {
            return Ok(Self::none());
        }
        let clobbered = if optimism.o2() { pools.clobbered } else { &[] };
        let region = body[f].regions[0];
        let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
        let mut regs = BTreeMap::new();
        let mut active: Vec<(u32, ValueId, R)> = Vec::new();
        let mut saved = Vec::new();
        for iv in Interval::of_with(body, &blocks, &BTreeMap::new(), pools.calls_at)? {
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

    pub fn reg(&self, v: ValueId) -> Option<R> {
        self.regs.get(&v).copied()
    }

    /// A jump's block-argument copies (`Ops::moves`) as steps in an order that reads each home
    /// before it is written: a copy whose destination no other copy still reads goes first, and
    /// a cycle (`(a, b) -> (b, a)`) is broken by one value through a scratch slot.
    pub fn copies(&self, frame: &Frame, moves: &[(ValueId, ValueId)]) -> Result<Vec<Step>, Error> {
        #[derive(Clone, Copy)]
        enum Src {
            Value(ValueId),
            Scratch(usize),
        }
        let home = |v: ValueId| -> Result<Home<R>, Error> { Ok(self.reg(v).map_or(Home::Slot(frame.slot(v)?), Home::Reg)) };
        // (source, its home if still there, destination, its home)
        let mut pending: Vec<(Src, Option<Home<R>>, ValueId, Home<R>)> = Vec::new();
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
    /// A value into a block argument.
    Copy(ValueId, ValueId),
    /// A value into scratch slot `k` (`Frame::scratch` + `SLOT * k`), before its home is written.
    Stash(ValueId, usize),
    /// Scratch slot `k` into a block argument, of the type of the value stashed there.
    Unstash(usize, ValueId),
}

/// A function's machine code: its symbol, bytes and the places a symbol's address goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineCode {
    pub name: String,
    pub bytes: Vec<u8>,
    pub relocs: Vec<MachineReloc>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineReloc {
    pub offset: usize,
    pub symbol: String,
    pub kind: RelocKind,
}

/// How the address of a callee is written at a relocation's offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelocKind {
    /// Four bytes, the absolute address (`R_386_32`: `mov eax, imm32`).
    Abs32,
    /// `lui` / `addiu` (`R_MIPS_HI16`, `R_MIPS_LO16`): the address's halves, the low one signed.
    MipsHiLo,
    /// `lui` / `daddiu` / `dsll` / `daddiu` / `dsll` / `daddiu` (`R_MIPS_HIGHEST`, `R_MIPS_HIGHER`,
    /// `R_MIPS_HI16`, `R_MIPS_LO16`).
    MipsAbs64,
    /// `auipc` / `jalr` (`R_RISCV_CALL_PLT`): the distance from the `auipc`.
    RiscvCall,
}

impl MachineReloc {
    /// Writes `address` (the callee's) into `code` as `kind` says, the code placed at `base`.
    pub fn apply(&self, code: &mut [u8], base: u64, address: u64, big_endian: bool) {
        let at = self.offset;
        let word = |code: &[u8], i: usize| {
            let b = [code[i], code[i + 1], code[i + 2], code[i + 3]];
            if big_endian { u32::from_be_bytes(b) } else { u32::from_le_bytes(b) }
        };
        let put = |code: &mut [u8], i: usize, w: u32| code[i..i + 4].copy_from_slice(&if big_endian { w.to_be_bytes() } else { w.to_le_bytes() });
        // The 16-bit pieces as `lui` / `addiu` add them: each one with the carries of the signed ones below.
        let half = |v: u64, shift: u32| {
            let carry: u64 = (16..=shift).step_by(16).map(|k| 1u64 << (k - 1)).sum();
            ((v.wrapping_add(carry) >> shift) & 0xffff) as u32
        };
        match self.kind {
            RelocKind::Abs32 => code[at..at + 4].copy_from_slice(&(address as u32).to_le_bytes()),
            RelocKind::MipsHiLo => {
                for (i, shift) in [(0, 16), (4, 0)] {
                    let w = word(code, at + i);
                    put(code, at + i, (w & 0xffff_0000) | half(address, shift));
                }
            }
            RelocKind::MipsAbs64 => {
                for (i, shift) in [(0, 48), (4, 32), (12, 16), (20, 0)] {
                    let w = word(code, at + i);
                    put(code, at + i, (w & 0xffff_0000) | half(address, shift));
                }
            }
            RelocKind::RiscvCall => {
                let rel = address.wrapping_sub(base + at as u64);
                let hi = (rel.wrapping_add(0x800) >> 12) as u32 & 0xfffff;
                let lo = (rel as u32) & 0xfff;
                let auipc = word(code, at);
                put(code, at, (auipc & 0xfff) | hi << 12);
                let jalr = word(code, at + 4);
                put(code, at + 4, (jalr & 0x000f_ffff) | lo << 20);
            }
        }
    }
}

/// Where a function's values and `llvm.alloca`s are, as offsets from its frame pointer.
pub struct Frame {
    pub blocks: Vec<BlockId>,
    pub slots: BTreeMap<ValueId, i32>,
    pub allocas: BTreeMap<ValueId, i32>,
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
    pub fn of(body: &Body<'_>, f: OpId, top: i32, bottom: i32, bias: i32) -> Result<Frame, Error> {
        let region = body[f].regions[0];
        let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
        let mut slots = BTreeMap::new();
        let mut next = -top;
        let mut most = 0;
        for &block in &blocks {
            most = most.max(body[block].args.len());
            for &a in body[block].args.iter() {
                next -= SLOT;
                slots.insert(a, next);
            }
            for op in body.block_ops(block) {
                if !body[op].regions.is_empty() {
                    return Err(Error(format!("{} has regions", body[op].name)));
                }
                for &r in body[op].results.iter() {
                    next -= SLOT;
                    slots.insert(r, next);
                }
            }
        }
        next -= SLOT * i32::try_from(most).map_err(|_| Error("too many block arguments".into()))?;
        let scratch = next;
        let mut allocas = BTreeMap::new();
        for (v, size, align) in Allocas::of(body, &blocks)? {
            let size = i32::try_from(size).map_err(|_| Error("an llvm.alloca larger than a frame".into()))?;
            let align = i32::try_from(align).unwrap_or(16).min(16);
            next = ((next - size + bias) & !(align - 1)) - bias;
            allocas.insert(v, next);
        }
        let size = (-next + bottom + 15) & !15;
        Ok(Frame { blocks, slots, allocas, scratch, size })
    }

    pub fn slot(&self, v: ValueId) -> Result<i32, Error> {
        self.slots.get(&v).copied().ok_or_else(|| Error("a value defined outside the function".into()))
    }
}

/// A `getelementptr`'s offset: constant bytes, or an index times `1 << shift` bytes.
#[derive(Clone, Copy, Debug)]
pub enum Index {
    Bytes(i64),
    Scaled(ValueId, u32),
}

/// The llvm dialect ops as the slot backends read them; `ptr` is the pointer's type (`i32` or `i64`).
pub struct Ops;

impl Ops {
    pub fn operand(body: &Body<'_>, op: OpId, i: usize) -> Result<ValueId, Error> {
        body[op].operands.get(i).copied().ok_or_else(|| Error(format!("{} needs operand {i}", body[op].name)))
    }

    pub fn result(body: &Body<'_>, op: OpId) -> Result<ValueId, Error> {
        body[op].results.first().copied().ok_or_else(|| Error(format!("{} has no result", body[op].name)))
    }

    /// The value type of `v`, a pointer or index a `ptr`; wider integers than `ptr` are not supported.
    pub fn mvt(body: &Body<'_>, v: ValueId, ptr: Mvt) -> Result<Mvt, Error> {
        Self::of_type(&body[v].ty, ptr)
    }

    pub fn of_type(t: &Type<'_>, ptr: Mvt) -> Result<Mvt, Error> {
        let m = match t {
            Type::Index => ptr,
            Type::Float(FloatKind::F32) => Mvt::F32,
            Type::Float(FloatKind::F64) => Mvt::F64,
            t if matches!(LlvmType::try_from(t), Ok(LlvmType::Ptr(_))) => ptr,
            t => Mvt::try_from(t)?,
        };
        if !m.is_float() && m.bits() > ptr.bits() {
            return Err(Error(format!("{t} is wider than a register (i{} values are not supported)", m.bits())));
        }
        Ok(m)
    }

    /// The bits of an integer value: its width (a pointer's is `ptr`'s).
    pub fn bits(body: &Body<'_>, v: ValueId, ptr: Mvt) -> Result<u32, Error> {
        Ok(match &body[v].ty {
            Type::Integer { width, .. } => *width,
            t => Self::of_type(t, ptr)?.bits(),
        })
    }

    /// The constant `v` is, sign-extended, if an `llvm.mlir.constant` defines it as an integer.
    pub fn constant(body: &Body<'_>, v: ValueId) -> Option<i64> {
        let def = body.def_op(v)?;
        if body[def].name != "llvm.mlir.constant" || !matches!(body[v].ty, Type::Integer { .. }) {
            return None;
        }
        let bits = Constant::bits(body, def, Mvt::I64).ok()?.cast_signed();
        let width = match body[v].ty {
            Type::Integer { width, .. } => width,
            _ => 64,
        };
        Some(if width >= 64 { bits } else { bits << (64 - width) >> (64 - width) })
    }

    /// An `llvm.cond_br`'s condition and its two successors with their arguments.
    pub fn cond_br(body: &Body<'_>, op: OpId) -> Result<(ValueId, [(BlockId, Vec<ValueId>); 2]), Error> {
        let succ: Vec<BlockId> = body[op].successors.iter().copied().collect();
        let [t, f] = succ[..] else { return Err(Error("llvm.cond_br needs two successors".into())) };
        let sizes: Vec<usize> = match body[op].get("operandSegmentSizes") {
            Some(Attribute::DenseArray { values, .. }) => values.iter().map(|v| v.parse::<usize>().unwrap_or(0)).collect(),
            _ => alloc::vec![1, 0, 0],
        };
        let ops: Vec<ValueId> = body[op].operands.iter().copied().collect();
        let (nt, nf) = (sizes.get(1).copied().unwrap_or(0), sizes.get(2).copied().unwrap_or(0));
        let c = *ops.first().ok_or_else(|| Error("llvm.cond_br without a condition".into()))?;
        Ok((c, [(t, ops[1..=nt].to_vec()), (f, ops[1 + nt..1 + nt + nf].to_vec())]))
    }

    /// The copies a jump to `to` with `values` makes: (source, block argument), the ones that change.
    pub fn moves(body: &Body<'_>, values: &[ValueId], to: BlockId) -> Result<Vec<(ValueId, ValueId)>, Error> {
        let args: Vec<ValueId> = body[to].args.iter().copied().collect();
        if args.len() != values.len() {
            return Err(Error("a jump with the wrong number of block arguments".into()));
        }
        Ok(values.iter().copied().zip(args).filter(|(s, d)| s != d).collect())
    }

    /// A `getelementptr` of one index over a scalar: its base and the offset.
    pub fn gep(body: &Body<'_>, op: OpId, ptr: Mvt) -> Result<(ValueId, Index), Error> {
        let elem = match body[op].get("elem_type") {
            Some(Attribute::Type(t)) => t.clone(),
            _ => return Err(Error("getelementptr without an element type".into())),
        };
        let size = Self::of_type(&elem, ptr).map_err(|_| Error(format!("getelementptr over {elem} is not supported")))?.bits().div_ceil(8);
        let raw: Vec<i64> = match body[op].get("rawConstantIndices") {
            Some(Attribute::DenseArray { values, .. }) => values.iter().map(|v| v.parse::<i64>().map_err(|_| Error(format!("bad index {v}")))).collect::<Result<_, _>>()?,
            _ => return Err(Error("getelementptr without indices".into())),
        };
        let [index] = raw[..] else { return Err(Error("getelementptr with more than one index is not supported".into())) };
        let base = Self::operand(body, op, 0)?;
        const DYNAMIC: i64 = i32::MIN as i64;
        Ok((base, if index == DYNAMIC { Index::Scaled(Self::operand(body, op, 1)?, size.trailing_zeros()) } else { Index::Bytes(index * i64::from(size)) }))
    }

    /// A direct call's callee.
    pub fn callee(body: &Body<'_>, op: OpId) -> Result<String, Error> {
        Ok(Template::callee(body, op).ok_or_else(|| Error("an indirect call is not supported".into()))?.into())
    }

    /// The function's name.
    pub fn name(body: &Body<'_>, f: OpId) -> Result<String, Error> {
        Ok(body[f].get_str("sym_name").ok_or_else(|| Error("a function without a name".into()))?.into())
    }

    /// Every `llvm.func` with a body below `op`.
    pub fn functions(body: &Body<'_>, op: OpId, out: &mut Vec<OpId>) {
        if body[op].name == "llvm.func" {
            if let Some(&region) = body[op].regions.first()
                && !body[region].blocks.is_empty()
            {
                out.push(op);
            }
            return;
        }
        for &region in body[op].regions.iter() {
            for &block in body[region].blocks.iter() {
                for child in body.block_ops(block) {
                    Self::functions(body, child, out);
                }
            }
        }
    }
}
