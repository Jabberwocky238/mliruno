//! AArch64 machine code from the llvm dialect, selected as LLVM's fast instruction selector does:
//! the patterns of one node and their instructions are `isel.gen.rs` (`scripts/isel.py`, from
//! LLVM's `AArch64` TableGen, its pseudo instructions expanded as `AArch64ExpandPseudo` does);
//! what `AArch64FastISel.cpp` writes by hand (memory, compares, branches, calls, multiplication,
//! remainders, 32-bit shifts) is here, and the encoding is `encode.rs`.
//!
//! Every value lives in a 64-bit register or frame slot, an integer narrower than 64 bits
//! zero-extended; `stencil` functions are a JIT's stencils (`StencilEmit`).

mod dag;
mod encode;
#[path = "isel.gen.rs"]
mod isel;

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlirformat::Error;
use mlirformat::llvm::{FCmpPredicate, ICmpPredicate};

use super::machine::{Allocas, Callee, Constant, Interval, Ops, Pred, Template};
use crate::codegen::{ArgAbi, CodeModel, Fast, FastEmit, Isd, Kinds, MachineCode, MachineReloc, Mvt, RelocKind};
use crate::{Body, BlockId, Emit, Hole, HoleKind, OpId, OptLevel, Stencil, StencilEmit, ValueId};
use encode::{A, Asm, Cond, Placed};
use isel::{Class, EXPAND, FAST, ImmPred, Opcode, Reg};

/// AArch64 code at an optimization level: `O0` is LLVM's fast selector, `O1` and up its
/// SelectionDAG patterns (the IR passes of a level are `OptLevel::pipeline`'s, run before).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AArch64Emit {
    pub level: OptLevel,
    /// How far a callee may be: `Large` for a JIT, `Small` for an object file.
    pub code_model: CodeModel,
}

impl Emit for AArch64Emit {
    type Output = Vec<MachineCode>;

    fn emit<X: moremath::Executor + Sync>(&self, body: &Body<'_>, op: OpId, x: &X) -> Result<Vec<MachineCode>, Error> {
        Ops::codes(body, op, x, &|f| code(body, f, self.level, self.code_model))
    }
}

impl AArch64Emit {
    /// Every instruction the selector emits, each encoded once with sample operands: the LLVM
    /// instruction a disassembler should read back (a codegen-only one's twin) and the bytes.
    pub fn encodings() -> Vec<(String, Vec<u8>)> {
        Opcode::ALL
            .iter()
            .filter(|op| op.desc().encoding.is_some())
            .map(|&op| {
                let mut asm = Asm::default();
                asm.inst(op, &op.sample());
                let name = Opcode::TWINS.iter().find(|(o, _)| *o == op).map_or(op.name(), |(_, t)| t);
                (name.to_string(), asm.bytes)
            })
            .collect()
    }
}

impl StencilEmit for AArch64Emit {
    fn stencils(&self, body: &Body<'_>, root: OpId) -> Result<Vec<Stencil>, Error> {
        let mut out = Vec::new();
        for (name, f) in Template::stencils(body, root) {
            let mut lower = Lower::new(body, f, self.level).map_err(|e| Error(format!("aarch64: stencil @{name}: {}", e.0)))?;
            lower.function(f).map_err(|e| Error(format!("aarch64: stencil @{name}: {}", e.0)))?;
            let holes = lower.stencil.map(|st| st.holes).unwrap_or_default();
            out.push(Stencil { name, code: lower.asm.bytes, holes });
        }
        Ok(out)
    }
}

/// One function's code.
fn code(body: &Body<'_>, f: OpId, level: OptLevel, model: CodeModel) -> Result<MachineCode, Error> {
    let name = body[f].get_str("sym_name").ok_or_else(|| Error("aarch64: a function without a name".into()))?.to_string();
    let mut lower = Lower::new(body, f, level).map_err(|e| Error(format!("aarch64: @{name}: {}", e.0)))?;
    lower.model = model;
    lower.function(f).map_err(|e| Error(format!("aarch64: @{name}: {}", e.0)))?;
    Ok(MachineCode { name, bytes: lower.asm.bytes, relocs: lower.relocs })
}

impl ImmPred {
    fn holds(self, _: i64) -> bool {
        match self {}
    }
}

impl Class {
    fn members<'t>(self) -> &'t [Reg] {
        Class::MEMBERS[self as usize]
    }

    fn is_float(self) -> bool {
        Class::FLOAT[self as usize]
    }

    /// The member of the class that is part of `unit`.
    fn of(self, unit: Reg) -> Reg {
        let unit = unit.unit();
        self.members().iter().copied().find(|r| r.unit() == unit).unwrap_or_else(|| panic!("{self:?} has no part of {unit:?}"))
    }

    /// The float register class of a value of `t` (a float or a vector).
    fn float(t: Mvt) -> Class {
        match t {
            Mvt::F32 => Class::FPR32,
            t if t.bits() == 128 => Class::FPR128,
            _ => Class::FPR64,
        }
    }
}

impl Reg {
    fn is_fpr(self) -> bool {
        Class::FPR128.members().contains(&self.unit())
    }

    fn args<'t>(t: Mvt) -> &'t [Reg] {
        Reg::ARGS.iter().find(|(m, _)| *m == t).map_or(&[], |(_, r)| r)
    }

    fn rets<'t>(t: Mvt) -> &'t [Reg] {
        Reg::RETS.iter().find(|(m, _)| *m == t).map_or(&[], |(_, r)| r)
    }
}

impl Opcode {
    /// Sample operands: registers of each class (a tied pair the same), small immediates.
    fn sample(self) -> Vec<A> {
        let desc = self.desc();
        let mut out: Vec<A> = Vec::new();
        for (i, o) in desc.operands.iter().enumerate() {
            let tied = desc.tied.iter().find(|&&(a, _)| usize::from(a) == i).map(|&(_, b)| usize::from(b));
            out.push(match (tied, o.kind, o.class) {
                (Some(t), _, _) => out[t],
                (_, super::OperandKind::Reg, Some(c)) => A::R(c.members()[(i * SAMPLE_STRIDE + 1) % c.members().len()]),
                (_, super::OperandKind::PcRel, _) => A::Rel,
                _ => A::I(SAMPLE_IMM),
            });
        }
        out
    }
}

/// Where an argument goes: a register, or the stack (bytes past the outgoing area's start).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Reg(Reg),
    /// At this offset of the stack arguments, in this many bytes.
    Stack(i32, u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Loc {
    Slot(i32),
    Gpr(Reg),
    Fpr(Reg),
    /// A constant made again wherever it is read (its bits), never held.
    Remat(u64),
}

struct Pool;

impl Pool {
    /// Values not live across a call.
    const SCRATCH: [Reg; 6] = [Reg::X9, Reg::X10, Reg::X11, Reg::X12, Reg::X13, Reg::X14];
    /// Callee-saved, for values live across calls (a stencil's caller saved them).
    const SAVED: [Reg; 4] = [Reg::X19, Reg::X20, Reg::X21, Reg::X22];
    /// The rest of AAPCS64's callee-saved registers, a function's own (a stencil's caller saves
    /// only `SAVED`, and `x23` is its context).
    const SAVED_MORE: [Reg; 6] = [Reg::X23, Reg::X24, Reg::X25, Reg::X26, Reg::X27, Reg::X28];
    const FLOATS: [Reg; 8] = [Reg::D16, Reg::D17, Reg::D18, Reg::D19, Reg::D20, Reg::D21, Reg::D22, Reg::D23];
    /// Caller-saved floats no instruction sequence here uses as a temporary.
    const FLOATS_MORE: [Reg; 5] = [Reg::D24, Reg::D25, Reg::D26, Reg::D27, Reg::D28];
    /// AAPCS64's callee-saved floats (their low 64 bits): floats live across calls.
    const FLOATS_SAVED: [Reg; 8] = [Reg::D8, Reg::D9, Reg::D10, Reg::D11, Reg::D12, Reg::D13, Reg::D14, Reg::D15];
    /// What one op computes in (never allocated): the result and two more operands.
    const TEMPS: [Reg; 3] = [Reg::X16, Reg::X17, Reg::X15];
    const FTEMPS: [Reg; 3] = [Reg::D30, Reg::D31, Reg::D29];
    /// Addresses of frame slots out of a load's reach, and a stencil's slot offsets.
    const INDEX: Reg = Reg::X8;
    /// A stencil's context and frame registers.
    const CTX: Reg = Reg::X23;
    const FRAME: Reg = Reg::FP;
}

fn align8(x: i32) -> i32 {
    (x + 7) & !7
}

/// Sample operands: registers a few apart, an immediate every field holds.
const SAMPLE_STRIDE: usize = 3;
const SAMPLE_IMM: i64 = 1;

/// `ldur` / `stur` offsets: a signed nine-bit byte offset.
const UNSCALED: core::ops::RangeInclusive<i32> = -256..=255;
/// What `add` / `sub` take as an immediate, unshifted.
const IMM12: i64 = 1 << 12;
/// The largest frame step one `sub sp, sp, #imm` takes, a multiple of 16.
const FRAME_STEP: i32 = 4080;
/// Words from a literal load to its literal, and from the branch over it to what follows.
const LITERAL_AHEAD: i64 = 2;
const PAST_QUAD: i64 = 3;
const PAST_WORD: i64 = 2;
/// The `brk` immediate of `llvm.unreachable`.
const TRAP: i64 = 1;
/// `stp` / `ldp` of the frame record: 16 bytes, in units of 8.
const RECORD_WORDS: i64 = 2;
/// The frame record's bytes: the caller's stack arguments start past them.
const RECORD: i32 = 16;
/// AAPCS64's register save area: eight `x` registers, eight `q` registers.
const SAVE_AREA: i32 = 8 * 8 + 8 * 16;
/// `dmb ish`.
const DMB_ISH: u32 = 0xd503_3bbf;

struct Lower<'b, 'a> {
    body: &'b Body<'a>,
    asm: Asm,
    slots: BTreeMap<ValueId, Loc>,
    saved: Vec<(Reg, i32)>,
    frame: i32,
    blocks: BTreeMap<BlockId, usize>,
    fixups: Vec<(Placed, BlockId)>,
    relocs: Vec<MachineReloc>,
    /// How calls reach their callee.
    model: CodeModel,
    stencil: Option<Stenciled>,
    /// Each `llvm.alloca`'s frame offset.
    allocas: BTreeMap<ValueId, i32>,
    /// The SelectionDAG selection (`O1` and up).
    selected: Option<super::machine::Selected<Reg>>,
    /// Apple's arm64 ABI (variadic arguments on the stack, a `char *` `va_list`), not AAPCS64's.
    apple: bool,
    /// What the legalizer says of the parameters (`legal.params`).
    params: Vec<ArgAbi>,
    /// Whether the function is variadic, and the bytes of the stack its fixed arguments take.
    variadic: bool,
    stack_in: i32,
    /// AAPCS64's register save area of a variadic function: `x0`..`x7`, then `q0`..`q7`.
    save_area: i32,
    /// Where the last instruction ended, the register it wrote and how many low bits of it can
    /// be other than zero: a zero-extension to as many right after it is a no-op.
    known: Option<(usize, Reg, u32)>,
    /// The block emitted after the current one: a jump to it falls through.
    next: Option<BlockId>,
    /// Constants only ever taken as immediates: not materialized.
    unread: alloc::collections::BTreeSet<ValueId>,
    /// The `llvm.cond_br` back to a loop header with copies on that edge only, by the header: its
    /// copies emitted right before the header, the branch taken to them ([`pad_of`](Self::pad_of)).
    pads: BTreeMap<BlockId, OpId>,
    /// Where each such branch's copies were emitted.
    pad_at: BTreeMap<OpId, usize>,
    /// The callee-saved pair whose save makes the frame ([`bottom_pair`](Self::bottom_pair)).
    bottom: Option<(Reg, Reg)>,
    /// The `llvm.return` a sibling call ([`sibcall`](Self::sibcall)) already left by.
    tail_ret: Option<OpId>,
    /// No frame at all ([`frameless`](Self::frameless)).
    leaf: bool,
}

struct Stenciled {
    holes: Vec<Hole>,
    slots: BTreeMap<ValueId, String>,
    ends: Vec<Placed>,
}

impl<'b, 'a> Lower<'b, 'a> {
    fn new(body: &'b Body<'a>, f: OpId, level: OptLevel) -> Result<Self, Error> {
        let stencil = Template::slots(body, f).map(|slots| Stenciled { holes: Vec::new(), slots, ends: Vec::new() });
        let region = body[f].regions()[0];
        let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
        for &block in &blocks {
            for op in body.block_ops(block) {
                if !body[op].regions().is_empty() {
                    return Err(Error(format!("{} has regions", body[op].name())));
                }
            }
        }
        let mut selected = (level != OptLevel::O0).then(|| super::machine::Selector::<dag::AArch64>::select(body, &blocks, stencil.as_ref().map(|s| &s.slots)));
        if let Some(sel) = &mut selected {
            Self::fold_splats(body, &blocks, sel);
        }
        let none = BTreeMap::new();
        let mut intervals = Interval::of(body, &blocks, selected.as_ref().map_or(&none, |s| &s.folded))?;
        // a constant every use of which took it as an immediate is never in a register
        let unread = selected.as_ref().map(|s| Self::unread_constants(body, &blocks, s)).unwrap_or_default();
        intervals.retain(|iv| !unread.contains(&iv.value));
        // an op folded into another is never computed on its own
        if let Some(sel) = &selected {
            let folded: alloc::collections::BTreeSet<ValueId> = sel.folded.keys().flat_map(|&o| body[o].results.iter().copied()).collect();
            intervals.retain(|iv| !folded.contains(&iv.value));
        }
        // an `f32` lives in a float register as an `f64` does (`Interval` marks `f64` alone)
        // and so does a vector, a 128-bit one (`wide`) in all of it: across a call in memory,
        // as AAPCS64 saves the low 64 bits of `d8`-`d15` alone
        let mut wide = alloc::collections::BTreeSet::new();
        for iv in &mut intervals {
            let t = Mvt::try_from(&body[iv.value].ty).ok();
            iv.float |= t.is_some_and(Mvt::is_float);
            if t.is_some_and(|t| t.bits() == 128) {
                wide.insert(iv.value);
            }
        }
        let mut fixed = BTreeMap::new();
        if let Some(st) = &stencil {
            let args = &body[blocks[0]].args;
            if args.len() != 2 {
                return Err(Error("a stencil takes the context and the frame".into()));
            }
            fixed.insert(args[0], Loc::Gpr(Pool::CTX));
            fixed.insert(args[1], Loc::Gpr(Pool::FRAME));
            intervals.retain(|iv| !st.slots.contains_key(&iv.value) && !fixed.contains_key(&iv.value));
        }
        // constants: made where they are read rather than kept in a frame slot, or a register
        // another value would rather have
        let mut remat = BTreeMap::new();
        for iv in &intervals {
            if let Some(d) = body.def_op(iv.value)
                && body[d].name() == "llvm.mlir.constant"
                && let Ok(t) = Mvt::try_from(&body[iv.value].ty)
                && let Ok(bits) = Constant::bits(body, d, t)
            {
                remat.insert(iv.value, bits);
            }
            // a null pointer, a zero
            if body.def_op(iv.value).is_some_and(|d| body[d].name() == "llvm.mlir.zero") {
                remat.insert(iv.value, 0);
            }
        }
        // a block argument and the values jumps pass it: one register where they can share it
        let mut hints: BTreeMap<ValueId, Vec<ValueId>> = BTreeMap::new();
        for &b in &blocks {
            let Some(t) = body.block_ops(b).last().copied() else { continue };
            let ops: Vec<ValueId> = body[t].operands().iter().copied().collect();
            let edges: Vec<(BlockId, &[ValueId])> = match &*body[t].name() {
                "llvm.br" => body[t].successors().first().map(|&s| alloc::vec![(s, &ops[..])]).unwrap_or_default(),
                "llvm.cond_br" if body[t].successors().len() == 2 => {
                    let sizes: Vec<usize> = crate::targets::operand_segments(body, t).unwrap_or_else(|| alloc::vec![1, 0, 0]);
                    let (nt, nf) = (sizes.get(1).copied().unwrap_or(0), sizes.get(2).copied().unwrap_or(0));
                    if 1 + nt + nf > ops.len() {
                        Vec::new()
                    } else {
                        alloc::vec![(body[t].successors()[0], &ops[1..=nt]), (body[t].successors()[1], &ops[1 + nt..1 + nt + nf])]
                    }
                }
                _ => Vec::new(),
            };
            for (s, vals) in edges {
                for (&v, &a) in vals.iter().zip(body[s].args.iter()) {
                    hints.entry(v).or_default().push(a);
                    hints.entry(a).or_default().push(v);
                }
            }
        }
        let weights = Self::weights(body, &blocks);
        let homes = if stencil.is_some() { BTreeMap::new() } else { Self::arg_homes(body, &blocks) };
        let (mut slots, used) = Self::allocate(&intervals, stencil.is_some(), &remat, &hints, &wide, &weights, &homes);
        for (v, bits) in &remat {
            slots.entry(*v).or_insert(Loc::Remat(*bits));
        }
        slots.extend(fixed);
        let mut next = if stencil.is_some() { Template::SPILL_TOP } else { 0 };
        let mut saved = Vec::new();
        for r in used {
            next -= 8;
            saved.push((r, next));
        }
        for iv in &intervals {
            if let alloc::collections::btree_map::Entry::Vacant(e) = slots.entry(iv.value) {
                // a 128-bit vector: 16 bytes, aligned
                next = if wide.contains(&iv.value) { (next - 16) & !15 } else { next - 8 };
                e.insert(Loc::Slot(next));
            }
        }
        if stencil.is_some() && next < Template::SPILL_TOP - 8 * Template::SPILL_WORDS {
            return Err(Error("a stencil spills more than its words".into()));
        }
        let mut allocas = BTreeMap::new();
        for (v, size, align) in Allocas::of(body, &blocks)? {
            if stencil.is_some() {
                return Err(Error("a stencil allocates no stack".into()));
            }
            let size = i32::try_from(size).map_err(|_| Error("an llvm.alloca larger than a frame".into()))?;
            let align = i32::try_from(align).unwrap_or(1);
            next = (next - size) & !(align - 1);
            allocas.insert(v, next);
        }
        let apple = matches!(body[body.root].get("llvm.target_triple"), Some(mlirformat::Attribute::Str { lit, .. }) if lit.contains("apple") || lit.contains("darwin"));
        let variadic = matches!(body[f].get("function_type"), Some(mlirformat::Attribute::Type(t)) if matches!(mlirformat::llvm_types::LlvmType::try_from(&t), Ok(mlirformat::llvm_types::LlvmType::Func { vararg: true, .. })));
        let mut save_area = 0;
        if variadic && !apple {
            next = (next - SAVE_AREA) & !15;
            save_area = next;
        }
        let frame = (-next + 15) & !15;
        Ok(Lower { body, asm: Asm::default(), slots, saved, frame, blocks: BTreeMap::new(), fixups: Vec::new(), relocs: Vec::new(), model: CodeModel::Large, stencil, allocas, selected, apple, variadic, stack_in: 0, save_area, params: ArgAbi::of(body, f, "legal.params").unwrap_or_default(), known: None, next: None, unread, pads: BTreeMap::new(), pad_at: BTreeMap::new(), bottom: None, tail_ret: None, leaf: false })
    }

    /// The `llvm.mlir.constant` results no instruction reads from a register: every op that
    /// uses one is a selected pattern that took it as an immediate (or folded into one that did).
    /// A lane put in a vector only for a shuffle to repeat it (the splat idiom): the shuffle's
    /// `dup` takes the scalar, the `insertelement` is folded into it.
    fn fold_splats(body: &Body<'_>, blocks: &[BlockId], sel: &mut super::machine::Selected<Reg>) {
        for &b in blocks {
            for op in body.block_ops(b) {
                // a shuffle the selector matched (or folded) is not ours to emit
                let Some(sh) = body[op].typed::<mlirformat::llvm::ShuffleVectorOp>().filter(|_| !sel.roots.contains_key(&op) && !sel.folded.contains_key(&op)) else { continue };
                let mask: Vec<i64> = match &sh.mask {
                    mlirformat::Attribute::DenseArray { values, .. } => values.iter().map(|v| v.parse::<i64>().unwrap_or(-1)).collect(),
                    _ => continue,
                };
                let a = body[op].operands()[0];
                let Some(ins) = body.def_op(a).filter(|&d| body[d].is::<mlirformat::llvm::InsertElementOp>() && body.value_block(a) == Some(b)) else { continue };
                let Some(k) = super::machine::Ops::constant(body, body[ins].operands()[2]) else { continue };
                // the scalar in a register of its own (not a load folded into the insert)
                if sel.roots.contains_key(&ins) || body.def_op(body[ins].operands()[1]).is_some_and(|d| sel.folded.contains_key(&d)) {
                    continue;
                }
                if body[a].uses.single().is_none_or(|u| u.op != op) || !mask.iter().all(|&m| m == k) || Mvt::try_from(&body[a].ty).map_or(true, |t| i64::from(t.lanes()) <= k) {
                    continue;
                }
                sel.folded.insert(ins, op);
            }
        }
    }

    /// The scalar a folded `insertelement` ([`fold_splats`](Self::fold_splats)) puts in `v`.
    fn splat_scalar(&self, v: ValueId) -> Option<ValueId> {
        let d = self.body.def_op(v)?;
        self.selected.as_ref().is_some_and(|s| s.folded.contains_key(&d)).then(|| self.body[d].operands()[1])
    }

    fn unread_constants(body: &Body<'_>, blocks: &[BlockId], sel: &super::machine::Selected<Reg>) -> alloc::collections::BTreeSet<ValueId> {
        use super::machine::Cap;
        fn caps(m: &dag::Match, read: &mut alloc::collections::BTreeSet<ValueId>) {
            for c in &m.caps {
                match *c {
                    Cap::Val(v) | Cap::Shifted(v, _) => {
                        read.insert(v);
                    }
                    Cap::Addr(a) => {
                        let (super::machine::Base::Val(v) | super::machine::Base::Slot(v)) = a.base;
                        read.insert(v);
                        if let Some((i, _)) = a.index {
                            read.insert(i);
                        }
                    }
                    _ => {}
                }
            }
            read.extend(m.phys.iter().map(|&(_, v)| v));
            if let Some(f) = &m.flags {
                caps(f, read);
            }
        }
        let mut read = alloc::collections::BTreeSet::new();
        let mut constants = alloc::collections::BTreeSet::new();
        for &b in blocks {
            for op in body.block_ops(b) {
                if body[op].name() == "llvm.mlir.constant" || body[op].name() == "llvm.mlir.zero" {
                    constants.extend(body[op].results.iter().copied());
                }
                if sel.folded.contains_key(&op) {
                    continue;
                }
                match sel.roots.get(&op) {
                    // a branch's block arguments are copied as they are
                    Some(m) if body[op].name() == "llvm.cond_br" => {
                        caps(m, &mut read);
                        read.extend(body[op].operands().iter().skip(1).copied());
                    }
                    Some(m) => caps(m, &mut read),
                    None => read.extend(body[op].operands().iter().copied()),
                }
            }
        }
        constants.retain(|c| !read.contains(c));
        constants
    }

    /// Linear scan (Poletto and Sarkar): each interval in order of its start takes a free
    /// register it may live in; with none free, the active interval that ends last gives up its
    /// register (to a frame slot) when it ends after this one. Values live across a call take
    /// callee-saved registers, which the prologue saves (`used`).
    /// Whether `a` and `b` are live at once somewhere: their ranges overlap, but where one is
    /// last read by the op that defines the other (the op reads its operands before it writes),
    /// never two results of one op.
    fn conflict(a: &Interval, b: &Interval) -> bool {
        let (mut i, mut j) = (0, 0);
        while i < a.ranges.len() && j < b.ranges.len() {
            let ((p, q), (r, t)) = (a.ranges[i], b.ranges[j]);
            let (lo, hi) = (p.max(r), q.min(t));
            if lo < hi {
                return true;
            }
            if lo == hi {
                let x = lo;
                let a_ends = q == x && a.def != x && b.def == x;
                let b_ends = t == x && b.def != x && a.def == x;
                if !(a_ends || b_ends) {
                    return true;
                }
            }
            if q < t {
                i += 1;
            } else {
                j += 1;
            }
        }
        false
    }

    /// Linear scan over the intervals in order of their start, a location free for one when
    /// nothing in it is live with it ([`conflict`](Self::conflict): the holes between blocks
    /// count). A value goes to the location a block argument it is passed to, or passes on, has
    /// when that one is free; a constant without a free register is made where it is read; else
    /// the one value in a register that is live with this one and ends last gives it up.
    /// Each value's spill weight (LLVM's `VirtRegAuxInfo`): its definition and reads, each
    /// eight times more in each loop around it. A loop: the blocks from a header to a block
    /// below it that jumps back to it, in layout order.
    fn weights(body: &Body<'_>, blocks: &[BlockId]) -> BTreeMap<ValueId, u64> {
        let at: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(k, &b)| (b, k)).collect();
        let mut depth = alloc::vec![0u32; blocks.len()];
        for (j, &b) in blocks.iter().enumerate() {
            let Some(t) = body.block_ops(b).last().copied() else { continue };
            let mut heads: Vec<usize> = body[t].successors().iter().filter_map(|s| at.get(s).copied()).filter(|&h| h <= j).collect();
            heads.sort_unstable();
            heads.dedup();
            for h in heads {
                for d in &mut depth[h..=j] {
                    *d += 1;
                }
            }
        }
        let mut w: BTreeMap<ValueId, u64> = BTreeMap::new();
        for (k, &b) in blocks.iter().enumerate() {
            let f = 8u64.pow(depth[k].min(6));
            for &a in body[b].args.iter() {
                *w.entry(a).or_default() += f;
            }
            for op in body.block_ops(b) {
                for &v in body[op].operands().iter().chain(body[op].results.iter()) {
                    *w.entry(v).or_default() += f;
                }
            }
        }
        w
    }

    /// The values made only to be a direct call's integer argument in `x0`-`x3` (a plain ABI,
    /// not variadic): that register, for the value to be made in it (the moves to the argument
    /// registers are one at a time: no other value is ever read from it).
    fn arg_homes(body: &Body<'_>, blocks: &[BlockId]) -> BTreeMap<ValueId, Reg> {
        let mut out = BTreeMap::new();
        for &b in blocks {
            for op in body.block_ops(b) {
                // the one integer a function returns: made in `x0`
                if body[op].is::<mlirformat::llvm::ReturnOp>()
                    && let [v] = body[op].operands()[..]
                    && Mvt::try_from(&body[v].ty).is_ok_and(|t| !t.is_float() && t.bits() <= 64)
                    && matches!(body[v].def, crate::Def::Result(..))
                    && body[v].uses.single().is_some_and(|u| u.op == op)
                    && !body.def_op(v).is_some_and(|d| body[d].is::<mlirformat::llvm::ConstantOp>())
                {
                    out.insert(v, Reg::X0);
                }
                if !body[op].is::<mlirformat::llvm::CallOp>() || body[op].get("callee").is_none() || body[op].get("legal.fixed").is_some() {
                    continue;
                }
                let abi = ArgAbi::of(body, op, "legal.args").unwrap_or_default();
                if abi.iter().any(|a| a.has(ArgAbi::MEMORY) || a.has(ArgAbi::SRET) || a.has(ArgAbi::HFA) || a.has(ArgAbi::COMPOSITE)) {
                    continue;
                }
                let mut k = 0usize;
                for &v in body[op].operands().iter() {
                    let Ok(t) = Mvt::try_from(&body[v].ty) else { break };
                    if t.is_float() {
                        continue;
                    }
                    if t.bits() > 64 {
                        break;
                    }
                    if k < 4
                        && matches!(body[v].def, crate::Def::Result(..))
                        && body[v].uses.single().is_some_and(|u| u.op == op)
                        && !body.def_op(v).is_some_and(|d| body[d].is::<mlirformat::llvm::ConstantOp>())
                    {
                        out.insert(v, Reg::args(Mvt::I64)[k]);
                    }
                    k += 1;
                }
            }
        }
        out
    }

    fn allocate(intervals: &[Interval], stencil: bool, remat: &BTreeMap<ValueId, u64>, hints: &BTreeMap<ValueId, Vec<ValueId>>, wide: &alloc::collections::BTreeSet<ValueId>, weights: &BTreeMap<ValueId, u64>, homes: &BTreeMap<ValueId, Reg>) -> (BTreeMap<ValueId, Loc>, Vec<Reg>) {
        // the cost of keeping an interval out of a register, per position it spans; a constant
        // (made again where read) at half
        let density = |k: usize| -> u64 {
            let iv = &intervals[k];
            let w = weights.get(&iv.value).copied().unwrap_or(1) * 1024 / u64::from(iv.hi - iv.lo + 1);
            if remat.contains_key(&iv.value) { w / 2 } else { w }
        };
        let mut locs = BTreeMap::new();
        // the intervals given a register that may still be live: (index, location)
        let mut held: Vec<(usize, Loc)> = Vec::new();
        let mut used: Vec<Reg> = Vec::new();
        let saved = |r: Reg| Pool::SAVED.contains(&r) || Pool::SAVED_MORE.contains(&r) || Pool::FLOATS_SAVED.contains(&r);
        for (n, iv) in intervals.iter().enumerate() {
            held.retain(|&(k, _)| intervals[k].hi >= iv.lo);
            let mut pool: Vec<Loc> = Vec::new();
            if iv.float {
                if !iv.across_call {
                    pool.extend(Pool::FLOATS.iter().map(|&x| Loc::Fpr(x)));
                    if !stencil {
                        pool.extend(Pool::FLOATS_MORE.iter().map(|&x| Loc::Fpr(x)));
                    }
                }
                if !stencil && !(iv.across_call && wide.contains(&iv.value)) {
                    pool.extend(Pool::FLOATS_SAVED.iter().map(|&x| Loc::Fpr(x)));
                }
            } else {
                if !iv.across_call {
                    // its argument register first, when it is one
                    pool.extend(homes.get(&iv.value).map(|&r| Loc::Gpr(r)));
                    pool.extend(Pool::SCRATCH.iter().map(|&r| Loc::Gpr(r)));
                }
                // a constant across a call is made again after it rather than saved
                if !(iv.across_call && remat.contains_key(&iv.value)) {
                    pool.extend(Pool::SAVED.iter().map(|&r| Loc::Gpr(r)));
                    if !stencil {
                        pool.extend(Pool::SAVED_MORE.iter().map(|&r| Loc::Gpr(r)));
                    }
                }
            }
            // the intervals in `l` live with this one
            let rivals = |held: &[(usize, Loc)], l: Loc| held.iter().filter(|&&(k, h)| h == l && Self::conflict(&intervals[k], iv)).map(|&(k, _)| k).collect::<Vec<_>>();
            let is_free = |held: &[(usize, Loc)], l: Loc| pool.contains(&l) && rivals(held, l).is_empty();
            let hinted = hints.get(&iv.value).into_iter().flatten().filter_map(|h| locs.get(h).copied()).find(|&l| is_free(&held, l));
            let free = hinted.or_else(|| pool.iter().copied().find(|&l| is_free(&held, l)));
            let pick = match free {
                Some(l) => Some(l),
                None => {
                    // a location only one interval keeps from this one, the cheapest to keep out
                    // of a register (spill weight over length), when cheaper than this one
                    let mut best: Option<(u64, usize, Loc)> = None;
                    for &l in &pool {
                        let r = rivals(&held, l);
                        let [k] = r[..] else { continue };
                        let d = density(k);
                        if best.is_none_or(|(bd, ..)| d < bd) {
                            best = Some((d, k, l));
                        }
                    }
                    best.filter(|&(d, ..)| d < density(n)).map(|(_, k, l)| {
                        locs.remove(&intervals[k].value);
                        held.retain(|&(h, _)| h != k);
                        l
                    })
                }
            };
            if let Some(l) = pick {
                if let Loc::Gpr(r) | Loc::Fpr(r) = l
                    && !stencil
                    && saved(r)
                    && !used.contains(&r)
                {
                    used.push(r);
                }
                locs.insert(iv.value, l);
                held.push((n, l));
            }
        }
        (locs, used)
    }

    fn inst(&mut self, op: Opcode, ops: &[A]) -> Placed {
        let p = self.asm.inst(op, ops);
        self.known = match ops.first() {
            Some(&A::R(r)) if op.desc().outs >= 1 && r != Reg::WZR && r != Reg::WSP && !r.is_fpr() => Self::zero_above(op, ops, r).map(|n| (self.asm.here(), r.unit(), n)),
            _ => None,
        };
        if matches!(op, Opcode::LDRXui | Opcode::LDRWui) && self.pair_loads() {
            self.known = None;
        }
        p
    }

    /// The two loads just emitted, of neighbouring words off one base, as one `ldp` (LLVM's
    /// `AArch64LoadStoreOptimizer`): whether they were. Not when the first writes the base, a
    /// block starts at the second, or either carries a relocation.
    fn pair_loads(&mut self) -> bool {
        let here = self.asm.here();
        if self.stencil.is_some() || here < 8 {
            return false;
        }
        let word = |at: usize| u32::from_le_bytes([self.asm.bytes[at], self.asm.bytes[at + 1], self.asm.bytes[at + 2], self.asm.bytes[at + 3]]);
        let (a, b) = (word(here - 8), word(here - 4));
        let ldp = match (a & 0xffc0_0000, b & 0xffc0_0000) {
            (0xf940_0000, 0xf940_0000) => 0xa940_0000u32,
            (0xb940_0000, 0xb940_0000) => 0x2940_0000u32,
            _ => return false,
        };
        let field = |w: u32| (w & 31, (w >> 5) & 31, (w >> 10) & 0xfff);
        let ((t1, n1, i1), (t2, n2, i2)) = (field(a), field(b));
        if n1 != n2 || t1 == n1 || t1 == t2 || t1 == 31 || t2 == 31 || i1.abs_diff(i2) != 1 {
            return false;
        }
        let (lo, hi, i) = if i1 < i2 { (t1, t2, i1) } else { (t2, t1, i2) };
        if i > 63 || self.blocks.values().any(|&at| at == here - 4) || self.pad_at.values().any(|&at| at == here - 4) || self.relocs.iter().rev().take(4).any(|r| r.offset >= here - 8) {
            return false;
        }
        let w = ldp | (i << 15) | (hi << 10) | (n1 << 5) | lo;
        self.asm.bytes.truncate(here - 4);
        self.asm.bytes[here - 8..here - 4].copy_from_slice(&w.to_le_bytes());
        true
    }

    /// How many low bits of its result `op` can set: a byte or halfword load, `cset`, `ubfx`
    /// from bit 0, and any write of a `w` register (which clears the upper half).
    fn zero_above(op: Opcode, ops: &[A], dst: Reg) -> Option<u32> {
        let name = op.name();
        if name.starts_with("LDRBB") || name.starts_with("LDURBB") {
            return Some(8);
        }
        if name.starts_with("LDRHH") || name.starts_with("LDURHH") {
            return Some(16);
        }
        match (op, ops) {
            (Opcode::CSINCWr, [_, A::R(Reg::WZR), A::R(Reg::WZR), _]) => return Some(1),
            (Opcode::UBFMXri | Opcode::UBFMWri, [_, _, A::I(0), A::I(imms)]) => return u32::try_from(*imms + 1).ok(),
            _ => {}
        }
        Class::GPR32.members().contains(&dst).then_some(32)
    }

    fn slot(&self, v: ValueId) -> Result<Loc, Error> {
        self.slots.get(&v).copied().ok_or_else(|| Error("a value defined outside the function".into()))
    }

    fn mvt(&self, v: ValueId) -> Result<Mvt, Error> {
        Mvt::try_from(&self.body[v].ty)
    }

    fn int_bits(&self, v: ValueId) -> Result<u32, Error> {
        match &self.body[v].ty {
            mlirformat::Type::Integer { width, .. } => Ok(*width),
            _ => Ok(64),
        }
    }

    /// `[fp + d]` as an unscaled base and offset (`x8` holds the address past their reach).
    fn frame_at(&mut self, d: i32) -> (Reg, i64) {
        if UNSCALED.contains(&d) {
            return (Pool::FRAME, d.into());
        }
        // `sub x8, fp, #k`, the rest in the unscaled offset
        let k = d.unsigned_abs() & !0xff;
        if d < 0 && i64::from(k) < IMM12 {
            self.inst(Opcode::SUBXri, &[A::R(Pool::INDEX), A::R(Pool::FRAME), A::I(k.into())]);
            return (Pool::INDEX, i64::from(d) + i64::from(k));
        }
        self.materialize(Pool::INDEX, i64::from(d).cast_unsigned());
        self.inst(Opcode::ADDXrs, &[A::R(Pool::INDEX), A::R(Pool::FRAME), A::R(Pool::INDEX), A::I(0)]);
        (Pool::INDEX, 0)
    }

    fn load_slot(&mut self, dst: Reg, t: Mvt, d: i32) {
        let (base, off) = self.frame_at(d);
        let op = match (dst.is_fpr(), t) {
            (true, Mvt::F32) => Opcode::LDURSi,
            (true, t) if t.bits() == 128 => Opcode::LDURQi,
            (true, _) => Opcode::LDURDi,
            (false, _) => Opcode::LDURXi,
        };
        let dst = if dst.is_fpr() { Class::float(t).of(dst) } else { dst.unit() };
        self.inst(op, &[A::R(dst), A::R(base), A::I(off)]);
    }

    /// A stack argument of `n` bytes at frame offset `d` into `dst`: a narrower integer zero-extended.
    fn load_sized(&mut self, dst: Reg, t: Mvt, n: u8, d: i32) {
        if dst.is_fpr() || n == 8 {
            return self.load_slot(dst, if dst.is_fpr() { t } else { Mvt::I64 }, d);
        }
        let (base, off) = self.frame_at(d);
        let op = match n {
            1 => Opcode::LDURBBi,
            2 => Opcode::LDURHHi,
            _ => Opcode::LDURWi,
        };
        self.inst(op, &[A::R(Class::GPR32.of(dst)), A::R(base), A::I(off)]);
    }

    fn store_slot(&mut self, src: Reg, t: Mvt, d: i32) {
        let (base, off) = self.frame_at(d);
        let op = match (src.is_fpr(), t) {
            (true, Mvt::F32) => Opcode::STURSi,
            (true, t) if t.bits() == 128 => Opcode::STURQi,
            (true, _) => Opcode::STURDi,
            (false, _) => Opcode::STURXi,
        };
        let src = if src.is_fpr() { Class::float(t).of(src) } else { src.unit() };
        self.inst(op, &[A::R(src), A::R(base), A::I(off)]);
    }

    /// `v` in the register of `class` part of `temp`, or of the register it lives in.
    fn read(&mut self, v: ValueId, temp: Reg, class: Class) -> Result<Reg, Error> {
        let float = class.is_float();
        let t = self.mvt(v)?;
        Ok(match self.slot(v)? {
            Loc::Gpr(u) if !float => class.of(u),
            Loc::Fpr(x) if float => class.of(x),
            Loc::Gpr(u) => {
                self.copy(temp, u);
                class.of(temp)
            }
            Loc::Fpr(x) => {
                self.copy(temp, x);
                class.of(temp)
            }
            Loc::Slot(d) => {
                self.load_slot(temp, if float { t } else { Mvt::I64 }, d);
                class.of(temp)
            }
            Loc::Remat(bits) => {
                self.remat(temp, bits, float);
                class.of(temp)
            }
        })
    }

    /// A constant's `bits` into `dst` (a float through `x8`, which holds addresses of far frame
    /// slots only while one is read or written).
    fn remat(&mut self, dst: Reg, bits: u64, float: bool) {
        if !dst.is_fpr() {
            return self.materialize(dst, bits);
        }
        if bits == 0 {
            return self.copy(dst, Reg::XZR);
        }
        let _ = float;
        self.materialize(Pool::INDEX, bits);
        self.copy(dst, Pool::INDEX);
    }

    /// `v` into exactly `unit`.
    fn read_into(&mut self, v: ValueId, unit: Reg) -> Result<(), Error> {
        let t = self.mvt(v)?;
        let float = t.is_float();
        let class = if float { Class::float(t) } else { Class::GPR64 };
        let temp = match (float, unit.is_fpr()) {
            (a, b) if a == b => unit,
            (true, _) => Pool::FTEMPS[1],
            (false, _) => Pool::TEMPS[2],
        };
        let r = self.read(v, temp, class)?;
        self.copy(unit, r);
        Ok(())
    }

    fn copy(&mut self, dst: Reg, src: Reg) {
        let (d, s) = (dst.unit(), src.unit());
        if d == s {
            return;
        }
        match (d.is_fpr(), s.is_fpr()) {
            // all 128 bits (a vector's), as `mov v.16b`
            (true, true) => self.inst(Opcode::ORRv16i8, &[A::R(d), A::R(s), A::R(s)]),
            (true, false) => self.inst(Opcode::FMOVXDr, &[A::R(Class::FPR64.of(d)), A::R(s)]),
            (false, true) => self.inst(Opcode::FMOVDXr, &[A::R(d), A::R(Class::FPR64.of(s))]),
            (false, false) if d == Reg::SP || s == Reg::SP => self.inst(Opcode::ADDXri, &[A::R(d), A::R(s), A::I(0)]),
            (false, false) => self.inst(Opcode::ORRXrs, &[A::R(d), A::R(Reg::XZR), A::R(s), A::I(0)]),
        };
    }

    /// Where to compute the result `v`: the register it lives in, else `temp`. Only for a
    /// sequence that reads every operand before it writes this.
    fn out(&self, v: ValueId, temp: Reg) -> Reg {
        match self.slots.get(&v) {
            Some(&Loc::Gpr(u)) if !temp.is_fpr() => u,
            Some(&Loc::Fpr(u)) if temp.is_fpr() => u,
            _ => temp,
        }
    }

    /// The result `v` from `src` (an integer zero-extended past its width first).
    fn write(&mut self, v: ValueId, src: Reg) -> Result<(), Error> {
        let t = self.mvt(v)?;
        // into another register: the extension made there (`mov w`, `ubfx`), not in place first
        if !t.is_float()
            && let Loc::Gpr(u) = self.slot(v)?
            && u.unit() != src.unit()
        {
            let bits = self.int_bits(v)?;
            let known = self.known.is_some_and(|(at, k, n)| at == self.asm.here() && k == src.unit() && n <= bits);
            match bits {
                32 if !known => {
                    self.inst(Opcode::ORRWrs, &[A::R(Class::GPR32.of(u)), A::R(Reg::WZR), A::R(Class::GPR32.of(src)), A::I(0)]);
                    return Ok(());
                }
                n if n < 32 && !known => {
                    self.inst(Opcode::UBFMXri, &[A::R(u.unit()), A::R(src.unit()), A::I(0), A::I(i64::from(n - 1))]);
                    return Ok(());
                }
                _ => {}
            }
        }
        let src = if t.is_float() { src } else { self.zext(src, self.int_bits(v)?) };
        match self.slot(v)? {
            Loc::Slot(d) => self.store_slot(src, t, d),
            Loc::Gpr(u) | Loc::Fpr(u) => self.copy(u, src),
            Loc::Remat(_) => {}
        }
        Ok(())
    }

    /// `r`'s bits past `bits` cleared, in `r`'s 64-bit register (`ubfm`, `mov w`).
    fn zext(&mut self, r: Reg, bits: u32) -> Reg {
        let u = r.unit();
        match bits {
            64.. => {}
            _ if self.known.is_some_and(|(at, k, n)| at == self.asm.here() && k == u && n <= bits) => {}
            32 => {
                let w = Class::GPR32.of(u);
                self.inst(Opcode::ORRWrs, &[A::R(w), A::R(Reg::WZR), A::R(w), A::I(0)]);
            }
            n => {
                self.inst(Opcode::UBFMXri, &[A::R(u), A::R(u), A::I(0), A::I(i64::from(n - 1))]);
            }
        }
        u
    }

    /// `r` sign-extended from `bits` in place.
    fn sext(&mut self, r: Reg, bits: u32) {
        if bits < 64 {
            let u = r.unit();
            self.inst(Opcode::SBFMXri, &[A::R(u), A::R(u), A::I(0), A::I(i64::from(bits - 1))]);
        }
    }

    /// `expandMOVImm`, its plainest form: `movz` the lowest non-zero chunk, `movk` the rest.
    /// `bits` into `dst` in the fewest instructions (`AArch64_IMM::expandMOVImm`, its simple
    /// cases): `orr` of a bitmask immediate, or `movz` / `movn` and `movk`s, in the `w` form
    /// (which clears the upper half) when the upper half is zero.
    fn materialize(&mut self, dst: Reg, bits: u64) {
        let d = dst.unit();
        let narrow = bits >> 32 == 0;
        let (n, reg, zr) = if narrow { (2, Class::GPR32.of(d), Reg::WZR) } else { (4, d, Reg::XZR) };
        let chunks: Vec<u64> = (0..n).map(|i| (bits >> (16 * i)) & 0xffff).collect();
        let movz = chunks.iter().filter(|&&c| c != 0).count().max(1);
        let movn = chunks.iter().filter(|&&c| c != 0xffff).count().max(1);
        if movz > 1 && movn > 1 && let Some(enc) = dag::Logical::encode(bits, if narrow { 32 } else { 64 }) {
            self.inst(if narrow { Opcode::ORRWri } else { Opcode::ORRXri }, &[A::R(reg), A::R(zr), A::I(enc.cast_signed())]);
            return;
        }
        let (first, keep, skip) = if movn < movz {
            (if narrow { Opcode::MOVNWi } else { Opcode::MOVNXi }, true, 0xffff)
        } else {
            (if narrow { Opcode::MOVZWi } else { Opcode::MOVZXi }, false, 0)
        };
        let movk = if narrow { Opcode::MOVKWi } else { Opcode::MOVKXi };
        if chunks.iter().all(|&c| c == skip) {
            // zero (`movz #0`), or every bit set (`movn #0`)
            self.inst(first, &[A::R(reg), A::I(0), A::I(0)]);
            return;
        }
        let mut done = false;
        for (i, &c) in chunks.iter().enumerate() {
            let shift = 16 * i as i64;
            if c == skip {
                continue;
            }
            if !done {
                let imm = if keep { !c & 0xffff } else { c };
                self.inst(first, &[A::R(reg), A::I(imm as i64), A::I(shift)]);
                done = true;
            } else {
                self.inst(movk, &[A::R(reg), A::R(reg), A::I(c as i64), A::I(shift)]);
            }
        }
    }

    /// A literal eight bytes in the code (`ldr d, #8; b #12; .quad`): where they are.
    fn literal64(&mut self, dst: Reg) -> usize {
        self.inst(Opcode::LDRXl, &[A::R(dst.unit()), A::I(LITERAL_AHEAD)]);
        self.inst(Opcode::B, &[A::I(PAST_QUAD)]);
        let at = self.asm.here();
        self.asm.bytes.extend_from_slice(&[0; 8]);
        at
    }

    /// A stencil frame slot's offset into `x8` (`ldrsw x8, #8; b #8; .word`), its hole named.
    fn frame_index(&mut self, name: String) {
        self.inst(Opcode::LDRSWl, &[A::R(Pool::INDEX), A::I(LITERAL_AHEAD)]);
        self.inst(Opcode::B, &[A::I(PAST_WORD)]);
        let at = self.asm.here();
        self.asm.word(0);
        self.hole(at, HoleKind::Disp32, name);
    }

    fn hole(&mut self, at: usize, kind: HoleKind, name: String) {
        if let Some(st) = self.stencil.as_mut() {
            st.holes.push(Hole { at, kind, name });
        }
    }

    fn frame_slot(&self, v: ValueId) -> Option<String> {
        self.stencil.as_ref().and_then(|st| st.slots.get(&v).cloned())
    }

    fn operand(&self, op: OpId, i: usize) -> Result<ValueId, Error> {
        self.body[op].operands().get(i).copied().ok_or_else(|| Error(format!("{} needs operand {i}", self.body[op].name())))
    }

    fn result(&self, op: OpId) -> Result<ValueId, Error> {
        self.body[op].results.first().copied().ok_or_else(|| Error(format!("{} has no result", self.body[op].name())))
    }

    fn function(&mut self, f: OpId) -> Result<(), Error> {
        let body = self.body;
        let region = body[f].regions()[0];
        let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
        if self.stencil.is_none() {
            self.prologue(&blocks)?;
        }
        if self.stencil.is_none() {
            self.pads = self.pads(&blocks);
        }
        for (i, &block) in blocks.iter().enumerate() {
            if let Some(&br) = self.pads.get(&block) {
                // the loop's back edge copies, falling into its header
                self.pad_at.insert(br, self.asm.here());
                let ((to, values), _) = self.pad_edge(br)?;
                self.pass(&values, to)?;
                self.known = None;
            }
            self.blocks.insert(block, self.asm.here());
            // a block before a pad jumps over it
            self.next = blocks.get(i + 1).copied().filter(|b| !self.pads.contains_key(b));
            for op in body.block_ops(block) {
                self.op(op)?;
            }
        }
        for (p, block) in core::mem::take(&mut self.fixups) {
            let target = self.blocks[&block];
            self.asm.patch(p, target);
        }
        if let Some(st) = self.stencil.as_mut() {
            let mut ends = core::mem::take(&mut st.ends);
            if let Some(last) = ends.iter().position(|p| p.at + 4 == self.asm.here()) {
                let p = ends.swap_remove(last);
                self.asm.bytes.truncate(p.at);
            }
            let end = self.asm.here();
            for p in ends {
                self.asm.patch(p, end);
            }
        }
        Ok(())
    }

    fn prologue(&mut self, blocks: &[BlockId]) -> Result<(), Error> {
        self.leaf = self.frameless(blocks)?;
        self.bottom = self.bottom_pair(blocks);
        if self.leaf {
        } else if let Some((a, b)) = self.bottom {
            // the frame made by the first save (`AArch64FrameLowering`): the pair at its bottom,
            // the frame record at its top
            let f = i64::from(self.frame);
            self.inst(Opcode::STPXpre, &[A::R(Reg::SP), A::R(a), A::R(b), A::R(Reg::SP), A::I(-(f + 16) / 8)]);
            self.inst(Opcode::STPXi, &[A::R(Pool::FRAME), A::R(Reg::LR), A::R(Reg::SP), A::I(f / 8)]);
            self.inst(Opcode::ADDXri, &[A::R(Pool::FRAME), A::R(Reg::SP), A::I(f)]);
        } else {
            self.inst(Opcode::STPXpre, &[A::R(Reg::SP), A::R(Pool::FRAME), A::R(Reg::LR), A::R(Reg::SP), A::I(-RECORD_WORDS)]);
            self.copy(Pool::FRAME, Reg::SP);
            let mut left = self.frame;
            while left > 0 {
                let step = left.min(FRAME_STEP);
                self.inst(Opcode::SUBXri, &[A::R(Reg::SP), A::R(Reg::SP), A::I(step.into())]);
                left -= step;
            }
        }
        self.save_restore(true);
        if self.save_area != 0 {
            for (i, &r) in Reg::args(Mvt::I64).iter().enumerate() {
                self.store_slot(r, Mvt::I64, self.save_area + 8 * i as i32);
            }
            for (i, &r) in Reg::args(Mvt::F64).iter().enumerate() {
                self.store_slot(r, Mvt::F64, self.save_area + 64 + 16 * i as i32);
            }
        }
        let args: Vec<ValueId> = self.body[blocks[0]].args.iter().copied().collect();
        let abi = self.params.clone();
        let (places, stack) = self.places(&args, args.len(), &abi)?;
        self.stack_in = stack;
        // `x8` first: a far frame slot's address is made in it
        let mut order: Vec<usize> = (0..args.len()).collect();
        order.sort_by_key(|&k| !matches!(places[k], Place::Reg(Reg::X8)));
        for k in order {
            let arg = args[k];
            match places[k] {
                Place::Reg(Reg::X8) => {
                    self.copy(Pool::TEMPS[1], Reg::X8);
                    self.write(arg, Pool::TEMPS[1])?;
                }
                Place::Reg(r) => self.write(arg, r)?,
                Place::Stack(off, n) => {
                    let t = self.mvt(arg)?;
                    let temp = if t.is_float() { Pool::FTEMPS[0] } else { Pool::TEMPS[0] };
                    self.load_sized(temp, t, n, RECORD + off);
                    self.write(arg, temp)?;
                }
            }
        }
        Ok(())
    }

    /// The callee-saved registers to their slots, or back: two of a class in adjacent slots by
    /// one `stp` / `ldp`.
    fn save_restore(&mut self, save: bool) {
        let skip = self.bottom;
        let mut list: Vec<(Reg, i32)> = self.saved.iter().copied().filter(|&(r, _)| skip.is_none_or(|(a, b)| r != a && r != b)).collect();
        list.sort_by_key(|&(_, at)| at);
        let mut i = 0;
        while i < list.len() {
            let (r, at) = list[i];
            if let Some(&(r2, at2)) = list.get(i + 1)
                && at2 == at + 8
                && r.is_fpr() == r2.is_fpr()
                && at % 8 == 0
                && (-64..64).contains(&(at / 8))
            {
                let op = match (save, r.is_fpr()) {
                    (true, false) => Opcode::STPXi,
                    (true, true) => Opcode::STPDi,
                    (false, false) => Opcode::LDPXi,
                    (false, true) => Opcode::LDPDi,
                };
                self.inst(op, &[A::R(r), A::R(r2), A::R(Pool::FRAME), A::I((at / 8).into())]);
                i += 2;
                continue;
            }
            if save {
                self.store_slot(r, Mvt::I64, at);
            } else {
                self.load_slot(r, Mvt::I64, at);
            }
            i += 1;
        }
    }

    fn epilogue(&mut self) {
        self.leave();
        self.inst(Opcode::RET, &[A::R(Reg::LR)]);
    }

    /// The return `op` is followed by, when the call can be a jump (LLVM's sibling call): a
    /// direct call whose results are returned as they are, its arguments all in registers (none
    /// in memory, not variadic, no hidden result pointer), from a function with no frame object
    /// the callee might hold the address of, and no variadic arguments of its own.
    fn sibcall(&self, op: OpId, callee: Option<&str>, stack: i32, abi: &[ArgAbi]) -> Option<OpId> {
        // (`O1` and up: the selector's runs)
        if self.selected.is_none() || self.stencil.is_some() || self.model != CodeModel::Small || callee.is_none() || stack != 0 || self.variadic || !self.allocas.is_empty() || self.body[op].get("legal.fixed").is_some() {
            return None;
        }
        if abi.iter().any(|a| a.has(ArgAbi::SRET) || a.has(ArgAbi::MEMORY)) {
            return None;
        }
        let b = self.body[op].parent?;
        let ops = self.body.block_ops(b);
        let i = ops.iter().position(|&o| o == op)?;
        let ret = *ops.get(i + 1)?;
        if !self.body[ret].is::<mlirformat::llvm::ReturnOp>() || self.body[ret].operands()[..] != self.body[op].results[..] {
            return None;
        }
        let region = self.body[b].parent?;
        let blocks: Vec<BlockId> = self.body[region].blocks.iter().copied().collect();
        if blocks.iter().any(|&b| self.body.block_ops(b).iter().any(|&o| self.body[o].is::<mlirformat::llvm::AllocaOp>())) {
            return None;
        }
        Some(ret)
    }

    /// Whether the function needs no frame (a leaf, as `"frame-pointer"="non-leaf"` lets it):
    /// no frame slot, callee-saved register, variadic save area or argument in memory, and no
    /// call but sibling calls (`O1` and up).
    fn frameless(&self, blocks: &[BlockId]) -> Result<bool, Error> {
        if self.selected.is_none() || self.stencil.is_some() || self.frame != 0 || !self.saved.is_empty() || self.variadic || self.save_area != 0 {
            return Ok(false);
        }
        let params: Vec<ValueId> = self.body[blocks[0]].args.iter().copied().collect();
        if self.places(&params, params.len(), &self.params)?.1 != 0 {
            return Ok(false);
        }
        for &b in blocks {
            for op in self.body.block_ops(b) {
                // (a thread-local's address on Apple: a call of its getter)
                if self.body[op].is::<mlirformat::llvm::AllocaOp>() || self.body[op].is::<mlirformat::llvm::ThreadlocalAddressOp>() {
                    return Ok(false);
                }
                if !self.body[op].is::<mlirformat::llvm::CallOp>() {
                    continue;
                }
                let Some(c) = self.body[op].typed::<mlirformat::llvm::CallOp>() else { return Ok(false) };
                let Some(callee) = c.callee.as_ref().and_then(|a| crate::Attrs::as_symbol(a).ok()).map(String::from) else { return Ok(false) };
                let args: Vec<ValueId> = self.body[op].operands().iter().copied().collect();
                let abi = ArgAbi::of(self.body, op, "legal.args").unwrap_or_default();
                let (_, stack) = self.places(&args, args.len(), &abi)?;
                if Template::callee(self.body, op).is_some_and(|t| t != callee) || self.sibcall(op, Some(&callee), stack, &abi).is_none() {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// The frame undone: the callee-saved registers, the stack and frame pointers and the link
    /// register as the caller had them.
    fn leave(&mut self) {
        if self.leaf {
            return;
        }
        self.save_restore(false);
        if let Some((a, b)) = self.bottom {
            let f = i64::from(self.frame);
            self.inst(Opcode::LDPXi, &[A::R(Pool::FRAME), A::R(Reg::LR), A::R(Reg::SP), A::I(f / 8)]);
            self.inst(Opcode::LDPXpost, &[A::R(Reg::SP), A::R(a), A::R(b), A::R(Reg::SP), A::I((f + 16) / 8)]);
        } else {
            self.copy(Reg::SP, Pool::FRAME);
            self.inst(Opcode::LDPXpost, &[A::R(Reg::SP), A::R(Pool::FRAME), A::R(Reg::LR), A::R(Reg::SP), A::I(RECORD_WORDS)]);
        }
    }

    /// The callee-saved pair in the frame's bottom 16 bytes, when the stack pointer stays where
    /// the prologue leaves it (no `alloca` of a size known only when run, no `stackrestore`)
    /// and the frame is in a pre-indexed `stp`'s reach: the prologue's first save makes the
    /// frame, the epilogue's last restore frees it.
    fn bottom_pair(&self, blocks: &[BlockId]) -> Option<(Reg, Reg)> {
        if self.stencil.is_some() || self.save_area != 0 || self.frame == 0 || self.frame + 16 > 512 {
            return None;
        }
        let f = -self.frame;
        let at = |o: i32| self.saved.iter().find(|&&(r, a)| a == o && !r.is_fpr()).map(|&(r, _)| r);
        let (a, b) = (at(f)?, at(f + 8)?);
        let moves = blocks.iter().flat_map(|&b| self.body.block_ops(b)).any(|o| {
            let d = &self.body[o];
            (d.is::<mlirformat::llvm::AllocaOp>() && !self.allocas.contains_key(&d.results[0])) || d.is::<mlirformat::llvm::StackRestoreOp>()
        });
        (!moves).then_some((a, b))
    }

    fn op(&mut self, op: OpId) -> Result<(), Error> {
        let body = self.body;
        if let Some(&r) = body[op].results.first()
            && self.frame_slot(r).is_some()
        {
            return Ok(());
        }
        let name: &str = &body[op].name();
        if body[op].results.first().is_some_and(|r| self.unread.contains(r) || matches!(self.slots.get(r), Some(Loc::Remat(_)))) {
            return Ok(());
        }
        if self.selected.as_ref().is_some_and(|s| s.folded.contains_key(&op)) {
            return Ok(());
        }
        if let Some(m) = self.selected.as_mut().and_then(|s| s.roots.remove(&op)) {
            return self.emit_match(op, &m);
        }
        if let Some(node) = Isd::of(body, op)
            && self.fast(op, node)?
        {
            return Ok(());
        }
        match name {
            "llvm.mlir.constant" => self.constant(op),
            "llvm.mlir.zero" | "llvm.mlir.undef" | "llvm.mlir.poison" if self.mvt(self.result(op)?).is_ok_and(Mvt::is_vector) => {
                // `movi v.2d, #0` (a poison one as well: any value will do)
                let r = self.result(op)?;
                let d = self.out(r, Pool::FTEMPS[0]);
                self.inst(Opcode::MOVIv2d_ns, &[A::R(Class::FPR128.of(d)), A::I(0)]);
                self.write(r, d)
            }
            "llvm.mlir.zero" | "llvm.mlir.undef" | "llvm.mlir.poison" => {
                let r = self.result(op)?;
                self.materialize(Pool::TEMPS[0], 0);
                self.write_bits(r, Pool::TEMPS[0])
            }
            "llvm.add" | "llvm.sub" | "llvm.and" | "llvm.or" | "llvm.xor" | "llvm.mul" | "llvm.shl" | "llvm.lshr" | "llvm.ashr" | "llvm.sdiv" | "llvm.udiv" | "llvm.srem" | "llvm.urem" => self.int(op, name),
            "llvm.icmp" => self.icmp(op),
            "llvm.shufflevector" => self.shuffle(op),
            "llvm.insertelement" => self.insert_lane(op),
            "llvm.extractelement" => self.extract_lane(op),
            "llvm.fcmp" => self.fcmp(op),
            "llvm.select" => self.select(op),
            "llvm.zext" | "llvm.sext" | "llvm.trunc" | "llvm.ptrtoint" | "llvm.inttoptr" | "llvm.bitcast" => self.int_cast(op, name == "llvm.sext"),
            "llvm.sitofp" | "llvm.uitofp" => self.int_to_float(op, name == "llvm.sitofp"),
            "llvm.fptosi" | "llvm.fptoui" => self.float_to_int(op, name == "llvm.fptosi"),
            "llvm.load" => self.load(op),
            "llvm.store" => self.store(op),
            "llvm.getelementptr" => self.gep(op),
            "llvm.alloca" => self.alloca(op),
            "llvm.call" => self.call(op),
            "llvm.mlir.addressof" => self.addressof(op),
            "llvm.intr.stackrestore" => {
                let p = self.read(self.operand(op, 0)?, Pool::TEMPS[0], Class::GPR64)?;
                self.copy(Reg::SP, p);
                Ok(())
            }
            "llvm.fence" => {
                self.asm.word(DMB_ISH);
                Ok(())
            }
            "llvm.intr.vastart" => self.va_start(op),
            "llvm.intr.threadlocal.address" => self.tls_address(op),
            "llvm.inline_asm" => self.inline_asm(op),
            "llvm.fpext" | "llvm.fptrunc" => {
                let r = self.result(op)?;
                let a = self.operand(op, 0)?;
                let ext = name == "llvm.fpext";
                let (from, to) = if ext { (Class::FPR32, Class::FPR64) } else { (Class::FPR64, Class::FPR32) };
                let x = self.read(a, Pool::FTEMPS[1], from)?;
                let d = to.of(Pool::FTEMPS[0]);
                self.inst(if ext { Opcode::FCVTDSr } else { Opcode::FCVTSDr }, &[A::R(d), A::R(x)]);
                self.write(r, d)
            }
            "llvm.intr.fmuladd" | "llvm.intr.fma" => {
                let r = self.result(op)?;
                let single = matches!(body[r].ty, mlirformat::Type::Float(mlirformat::FloatKind::F32));
                let (class, inst) = if single { (Class::FPR32, Opcode::FMADDSrrr) } else { (Class::FPR64, Opcode::FMADDDrrr) };
                let x = self.read(self.operand(op, 0)?, Pool::FTEMPS[0], class)?;
                let y = self.read(self.operand(op, 1)?, Pool::FTEMPS[1], class)?;
                let z = self.read(self.operand(op, 2)?, Pool::FTEMPS[2], class)?;
                let d = class.of(Pool::FTEMPS[0]);
                self.inst(inst, &[A::R(d), A::R(x), A::R(y), A::R(z)]);
                self.write(r, d)
            }
            "llvm.fneg" => {
                let r = self.result(op)?;
                let a = self.operand(op, 0)?;
                let t = self.mvt(r)?;
                let c = Class::float(t);
                let x = self.read(a, Pool::FTEMPS[1], c)?;
                let d = c.of(Pool::FTEMPS[0]);
                self.inst(if t == Mvt::F32 { Opcode::FNEGSr } else { Opcode::FNEGDr }, &[A::R(d), A::R(x)]);
                self.write(r, d)
            }
            "llvm.intr.stacksave" => {
                let r = self.result(op)?;
                self.copy(Pool::TEMPS[0], Reg::SP);
                self.write(r, Pool::TEMPS[0])
            }
            "llvm.br" => self.branch(op),
            "llvm.cond_br" => self.cond_branch(op),
            "llvm.return" => self.ret(op),
            "llvm.unreachable" => {
                if self.stencil.is_none() {
                    self.inst(Opcode::BRK, &[A::I(TRAP)]);
                }
                Ok(())
            }
            other => Err(Error(format!("{other} is not supported"))),
        }
    }

    /// Nodes that read the sign bit: an `i1` or `i7` is not the `i8` it is selected as.
    fn signed(node: Isd) -> bool {
        matches!(node, Isd::SignExtend | Isd::Sra | Isd::Sdiv | Isd::SintToFp)
    }

    fn exact(&self, v: ValueId) -> Result<bool, Error> {
        let t = self.mvt(v)?;
        Ok(t.is_float() || self.int_bits(v)? == t.bits())
    }

    /// A node a pattern of the fast selector takes: `false` if none does.
    fn fast(&mut self, op: OpId, node: Isd) -> Result<bool, Error> {
        let args: Vec<ValueId> = self.body[op].operands().iter().copied().collect();
        let Some(&first) = args.first() else { return Ok(false) };
        let r = self.result(op)?;
        let (vt, ret) = (self.mvt(first)?.legal(), self.mvt(r)?.legal());
        // the fast selector's patterns are the scalars'
        if vt.is_vector() || ret.is_vector() {
            return Ok(false);
        }
        if Self::signed(node) && (!self.exact(first)? || !self.exact(r)?) {
            return Ok(false);
        }
        let kinds = match args.len() {
            1 => Kinds::R,
            2 => Kinds::Rr,
            _ => Kinds::Rrr,
        };
        let Some(f) = Fast::find(FAST, node, vt, ret, kinds, None, ImmPred::holds) else { return Ok(false) };
        let (opcode, class) = match f.emit {
            FastEmit::Inst(o, c) => (o, c),
            FastEmit::Extract(_) => {
                self.read_into(first, Pool::TEMPS[0])?;
                self.write(r, Pool::TEMPS[0])?;
                return Ok(true);
            }
        };
        let (opcode, extra) = match EXPAND.iter().find(|(p, _)| *p == opcode) {
            Some(&(_, real)) => (real, true),
            None => (opcode, false),
        };
        if opcode.desc().encoding.is_none() {
            return Ok(false);
        }
        let desc = opcode.desc();
        let dst_unit = if class.is_float() { Pool::FTEMPS[0] } else { Pool::TEMPS[0] };
        let mut temps = Pool::TEMPS.iter().chain(&Pool::FTEMPS).copied().filter(|t| *t != dst_unit).collect::<Vec<_>>();
        let mut ops: Vec<A> = Vec::new();
        let outs = usize::from(desc.outs);
        if outs == 1 {
            ops.push(A::R(class.of(dst_unit)));
        }
        for (n, &a) in f.args.iter().enumerate() {
            let o = desc.operands[outs + n];
            let c = o.class.unwrap_or(class);
            let pos = temps.iter().position(|t| t.is_fpr() == c.is_float()).ok_or_else(|| Error("out of temporaries".into()))?;
            let t = temps.remove(pos);
            let reg = self.read(args[usize::from(a)], t, c)?;
            ops.push(A::R(reg));
        }
        if extra {
            ops.push(A::I(0));
        }
        self.inst(opcode, &ops);
        self.write(r, class.of(dst_unit))?;
        Ok(true)
    }

    fn constant(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.result(op)?;
        if self.unread.contains(&r) {
            return Ok(());
        }
        let t = self.mvt(r)?;
        let bits = Constant::bits(self.body, op, t)?;
        if let (false, Loc::Gpr(u)) = (t.is_float(), self.slot(r)?) {
            self.materialize(u, bits);
            return Ok(());
        }
        self.materialize(Pool::TEMPS[0], bits);
        if t.is_float() {
            self.copy(Pool::FTEMPS[0], Pool::TEMPS[0]);
            self.write(r, Pool::FTEMPS[0])
        } else {
            self.write_bits(r, Pool::TEMPS[0])
        }
    }

    /// A constant lane of a vector (`insertelement`): the vector, its lane replaced (`ins`).
    fn insert_lane(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.result(op)?;
        let (v, x, i) = (self.operand(op, 0)?, self.operand(op, 1)?, self.operand(op, 2)?);
        let lane = super::machine::Ops::constant(self.body, i).ok_or_else(|| Error("insertelement at a lane not constant".into()))?;
        let (t, e) = (self.mvt(r)?, self.mvt(x)?);
        let vr = self.read(v, Pool::FTEMPS[1], Class::float(t))?;
        let xr = if e.is_float() { self.read(x, Pool::FTEMPS[2], Class::float(e))? } else { self.read(x, Pool::TEMPS[0], Class::GPR64)? };
        let d = self.out(r, Pool::FTEMPS[0]);
        let d = Class::FPR128.of(if d.unit() == xr.unit() { Pool::FTEMPS[0] } else { d });
        self.copy(d, vr);
        let es = e.bits().max(8) / 8;
        if e.is_float() {
            let ins = if es == 4 { Opcode::INSvi32lane } else { Opcode::INSvi64lane };
            self.inst(ins, &[A::R(d), A::R(d), A::I(lane), A::R(Class::FPR128.of(xr)), A::I(0)]);
        } else {
            let (ins, c) = match es {
                1 => (Opcode::INSvi8gpr, Class::GPR32),
                2 => (Opcode::INSvi16gpr, Class::GPR32),
                4 => (Opcode::INSvi32gpr, Class::GPR32),
                _ => (Opcode::INSvi64gpr, Class::GPR64),
            };
            self.inst(ins, &[A::R(d), A::R(d), A::I(lane), A::R(c.of(xr))]);
        }
        self.write(r, d)
    }

    /// A constant lane of a vector (`extractelement`): `umov`, or `dup` of a float lane.
    fn extract_lane(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.result(op)?;
        let (v, i) = (self.operand(op, 0)?, self.operand(op, 1)?);
        let lane = super::machine::Ops::constant(self.body, i).ok_or_else(|| Error("extractelement at a lane not constant".into()))?;
        let (t, e) = (self.mvt(v)?, self.mvt(r)?);
        let vr = Class::FPR128.of(self.read(v, Pool::FTEMPS[1], Class::float(t))?);
        let es = e.bits().max(8) / 8;
        if e.is_float() {
            let c = Class::float(e);
            let d = c.of(self.out(r, Pool::FTEMPS[0]));
            self.inst(if es == 4 { Opcode::DUPi32 } else { Opcode::DUPi64 }, &[A::R(d), A::R(vr), A::I(lane)]);
            return self.write(r, d);
        }
        let d = self.out(r, Pool::TEMPS[0]);
        let (umov, c) = match es {
            1 => (Opcode::UMOVvi8, Class::GPR32),
            2 => (Opcode::UMOVvi16, Class::GPR32),
            4 => (Opcode::UMOVvi32, Class::GPR32),
            _ => (Opcode::UMOVvi64, Class::GPR64),
        };
        self.inst(umov, &[A::R(c.of(d)), A::R(vr), A::I(lane)]);
        self.write_bits(r, d)
    }

    /// `shufflevector` (`AArch64ISelLowering::LowerVECTOR_SHUFFLE`, its common masks): a copy,
    /// a `dup` of a lane, a reversal (`rev64`, and `ext` of the halves), an `ext`, a `zip` / `uzp`
    /// / `trn`, else each lane moved on its own (`ins`).
    fn shuffle(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.result(op)?;
        let (a, b) = (self.operand(op, 0)?, self.operand(op, 1)?);
        let (t, ta) = (self.mvt(r)?, self.mvt(a)?);
        let Some(sh) = self.body[op].typed::<mlirformat::llvm::ShuffleVectorOp>() else { return Err(Error("not a shufflevector".into())) };
        let mask: Vec<i64> = match &sh.mask {
            mlirformat::Attribute::DenseArray { values, .. } => values.iter().map(|v| v.parse::<i64>().unwrap_or(-1)).collect(),
            m => return Err(Error(format!("a shuffle mask {m}"))),
        };
        let n = ta.lanes() as i64;
        let es = t.elem().bits() / 8;
        if t.lanes() as usize != mask.len() || t.elem() != ta.elem() {
            return Err(Error(format!("a shuffle of {ta:?} to {t:?}")));
        }
        let q = t.bits() == 128;
        let fits = |m: &[i64], f: &dyn Fn(i64) -> i64| m.iter().enumerate().all(|(i, &x)| x < 0 || x == f(i as i64));
        let ca = Class::float(ta);
        let d = self.out(r, Pool::FTEMPS[0]);
        let (d, cd) = (Class::float(t).of(d), Class::float(t));
        // the splat of a scalar: `dup` of its register
        if let Some(s) = self.splat_scalar(a) {
            let e = t.elem();
            if e.is_float() {
                let x = self.read(s, Pool::FTEMPS[1], Class::float(e))?;
                let op = match (es, q) {
                    (4, false) => Opcode::DUPv2i32lane,
                    (4, true) => Opcode::DUPv4i32lane,
                    _ => Opcode::DUPv2i64lane,
                };
                self.inst(op, &[A::R(d), A::R(Class::FPR128.of(x)), A::I(0)]);
            } else {
                let x = self.read(s, Pool::TEMPS[0], Class::GPR64)?;
                let (op, c) = match (es, q) {
                    (1, false) => (Opcode::DUPv8i8gpr, Class::GPR32),
                    (1, true) => (Opcode::DUPv16i8gpr, Class::GPR32),
                    (2, false) => (Opcode::DUPv4i16gpr, Class::GPR32),
                    (2, true) => (Opcode::DUPv8i16gpr, Class::GPR32),
                    (4, false) => (Opcode::DUPv2i32gpr, Class::GPR32),
                    (4, true) => (Opcode::DUPv4i32gpr, Class::GPR32),
                    _ => (Opcode::DUPv2i64gpr, Class::GPR64),
                };
                self.inst(op, &[A::R(d), A::R(c.of(x))]);
            }
            return self.write(r, d);
        }
        let x = self.read(a, Pool::FTEMPS[1], ca)?;
        // `b` read only when a lane is taken from it
        let y = if mask.iter().any(|&m| m >= n) { self.read(b, Pool::FTEMPS[2], ca)? } else { x };
        let by = |w: u32, ops: [Opcode; 4]| ops[w.trailing_zeros() as usize];
        let half = mask.len() as i64 / 2;
        let lanes = mask.len() as i64;
        // (opcode family by lane size, 64-bit and 128-bit forms)
        let pick = |fam: [[Opcode; 2]; 4]| fam[es.trailing_zeros() as usize][usize::from(q)];
        if fits(&mask, &|i| i) && ta == t {
            self.copy(d, x);
        } else if let Some(k) = mask.iter().copied().find(|&m| m >= 0).filter(|&k| mask.iter().all(|&m| m < 0 || m == k)) {
            // a splat of one lane
            let (src, lane) = if k < n { (x, k) } else { (y, k - n) };
            let op = pick([[Opcode::DUPv8i8lane, Opcode::DUPv16i8lane], [Opcode::DUPv4i16lane, Opcode::DUPv8i16lane], [Opcode::DUPv2i32lane, Opcode::DUPv4i32lane], [Opcode::DUPv2i64lane, Opcode::DUPv2i64lane]]);
            self.inst(op, &[A::R(d), A::R(Class::FPR128.of(src)), A::I(lane)]);
        } else if n == lanes && fits(&mask, &|i| lanes - 1 - i) {
            // a reversal: of each doubleword's lanes, then of the doublewords
            if es < 8 {
                let rev = pick([[Opcode::REV64v8i8, Opcode::REV64v16i8], [Opcode::REV64v4i16, Opcode::REV64v8i16], [Opcode::REV64v2i32, Opcode::REV64v4i32], [Opcode::REV64v2i32, Opcode::REV64v4i32]]);
                self.inst(rev, &[A::R(d), A::R(cd.of(x))]);
                if q {
                    self.inst(Opcode::EXTv16i8, &[A::R(d), A::R(d), A::R(d), A::I(8)]);
                }
            } else {
                self.inst(Opcode::EXTv16i8, &[A::R(d), A::R(cd.of(x)), A::R(cd.of(x)), A::I(8)]);
            }
        } else if n == lanes && let Some(k) = (1..n).find(|&k| fits(&mask, &|i| k + i)) {
            // lanes `k..` of `a` and then `b`'s first ones
            let ext = if q { Opcode::EXTv16i8 } else { Opcode::EXTv8i8 };
            self.inst(ext, &[A::R(d), A::R(cd.of(x)), A::R(cd.of(y)), A::I(k * i64::from(es))]);
        } else if n == lanes && let Some(k) = (1..n).find(|&k| fits(&mask, &|i| (k + i) % n)) {
            let ext = if q { Opcode::EXTv16i8 } else { Opcode::EXTv8i8 };
            self.inst(ext, &[A::R(d), A::R(cd.of(x)), A::R(cd.of(x)), A::I(k * i64::from(es))]);
        } else if n == lanes && let Some(fam) = [
            (&(|i: i64| if i % 2 == 0 { i / 2 } else { lanes + i / 2 }) as &dyn Fn(i64) -> i64, [[Opcode::ZIP1v8i8, Opcode::ZIP1v16i8], [Opcode::ZIP1v4i16, Opcode::ZIP1v8i16], [Opcode::ZIP1v2i32, Opcode::ZIP1v4i32], [Opcode::ZIP1v2i64, Opcode::ZIP1v2i64]]),
            (&(|i: i64| if i % 2 == 0 { half + i / 2 } else { lanes + half + i / 2 }), [[Opcode::ZIP2v8i8, Opcode::ZIP2v16i8], [Opcode::ZIP2v4i16, Opcode::ZIP2v8i16], [Opcode::ZIP2v2i32, Opcode::ZIP2v4i32], [Opcode::ZIP2v2i64, Opcode::ZIP2v2i64]]),
            (&(|i: i64| 2 * i), [[Opcode::UZP1v8i8, Opcode::UZP1v16i8], [Opcode::UZP1v4i16, Opcode::UZP1v8i16], [Opcode::UZP1v2i32, Opcode::UZP1v4i32], [Opcode::UZP1v2i64, Opcode::UZP1v2i64]]),
            (&(|i: i64| 2 * i + 1), [[Opcode::UZP2v8i8, Opcode::UZP2v16i8], [Opcode::UZP2v4i16, Opcode::UZP2v8i16], [Opcode::UZP2v2i32, Opcode::UZP2v4i32], [Opcode::UZP2v2i64, Opcode::UZP2v2i64]]),
            (&(|i: i64| if i % 2 == 0 { i } else { lanes + i - 1 }), [[Opcode::TRN1v8i8, Opcode::TRN1v16i8], [Opcode::TRN1v4i16, Opcode::TRN1v8i16], [Opcode::TRN1v2i32, Opcode::TRN1v4i32], [Opcode::TRN1v2i64, Opcode::TRN1v2i64]]),
            (&(|i: i64| if i % 2 == 0 { i + 1 } else { lanes + i }), [[Opcode::TRN2v8i8, Opcode::TRN2v16i8], [Opcode::TRN2v4i16, Opcode::TRN2v8i16], [Opcode::TRN2v2i32, Opcode::TRN2v4i32], [Opcode::TRN2v2i64, Opcode::TRN2v2i64]]),
        ]
        .into_iter()
        .find(|(f, _)| fits(&mask, *f))
        .map(|(_, fam)| pick(fam))
        {
            self.inst(fam, &[A::R(d), A::R(cd.of(x)), A::R(cd.of(y))]);
        } else {
            // lane by lane, into `d30`, from `a` where the lane is already `a`'s
            let tmp = Class::FPR128.of(Pool::FTEMPS[0]);
            if tmp.unit() != x.unit() {
                self.copy(tmp, x);
            }
            let ins = by(es, [Opcode::INSvi8lane, Opcode::INSvi16lane, Opcode::INSvi32lane, Opcode::INSvi64lane]);
            for (i, &m) in mask.iter().enumerate() {
                if m < 0 || (m == i as i64 && m < n) {
                    continue;
                }
                let (src, lane) = if m < n { (x, m) } else { (y, m - n) };
                // `a`'s own lane, overwritten before it is read: the copy of `a` lane `m` holds it
                // only while `m` is not written yet, so read `a`'s lanes from `x` itself
                self.inst(ins, &[A::R(tmp), A::R(tmp), A::I(i as i64), A::R(Class::FPR128.of(src)), A::I(lane)]);
            }
            return self.write(r, tmp);
        }
        self.write(r, d)
    }

    /// An integer result already zero-extended in `src`'s 64-bit register.
    fn write_bits(&mut self, v: ValueId, src: Reg) -> Result<(), Error> {
        match self.slot(v)? {
            Loc::Slot(d) => self.store_slot(src, Mvt::I64, d),
            Loc::Gpr(u) | Loc::Fpr(u) => self.copy(u, src),
            Loc::Remat(_) => {}
        }
        Ok(())
    }

    /// Integer arithmetic the patterns leave: 32- and 64-bit forms on operands sign-extended
    /// first where the sign matters, `madd` for products, `msub` for remainders.
    fn int(&mut self, op: OpId, name: &str) -> Result<(), Error> {
        let r = self.result(op)?;
        let (a, b) = (self.operand(op, 0)?, self.operand(op, 1)?);
        let bits = self.int_bits(r)?;
        let wide = bits > 32;
        let (d, x, y) = (Pool::TEMPS[0], Pool::TEMPS[1], Pool::TEMPS[2]);
        self.read_into(a, x)?;
        self.read_into(b, y)?;
        let signed = matches!(name, "llvm.ashr" | "llvm.sdiv" | "llvm.srem");
        if signed && bits != 32 && bits != 64 {
            self.sext(x, bits);
            if name != "llvm.ashr" {
                self.sext(y, bits);
            }
        }
        let c = if wide { Class::GPR64 } else { Class::GPR32 };
        let (rd, rx, ry) = (c.of(d), c.of(x), c.of(y));
        let zr = if c == Class::GPR64 { Reg::XZR } else { Reg::WZR };
        let x64 = c == Class::GPR64;
        let pick = |w: Opcode, xx: Opcode| if x64 { xx } else { w };
        match name {
            "llvm.add" => self.inst(pick(Opcode::ADDWrs, Opcode::ADDXrs), &[A::R(rd), A::R(rx), A::R(ry), A::I(0)]),
            "llvm.sub" => self.inst(pick(Opcode::SUBWrs, Opcode::SUBXrs), &[A::R(rd), A::R(rx), A::R(ry), A::I(0)]),
            "llvm.and" => self.inst(pick(Opcode::ANDWrs, Opcode::ANDXrs), &[A::R(rd), A::R(rx), A::R(ry), A::I(0)]),
            "llvm.or" => self.inst(pick(Opcode::ORRWrs, Opcode::ORRXrs), &[A::R(rd), A::R(rx), A::R(ry), A::I(0)]),
            "llvm.xor" => self.inst(pick(Opcode::EORWrs, Opcode::EORXrs), &[A::R(rd), A::R(rx), A::R(ry), A::I(0)]),
            "llvm.mul" => self.inst(pick(Opcode::MADDWrrr, Opcode::MADDXrrr), &[A::R(rd), A::R(rx), A::R(ry), A::R(zr)]),
            "llvm.shl" => self.inst(pick(Opcode::LSLVWr, Opcode::LSLVXr), &[A::R(rd), A::R(rx), A::R(ry)]),
            "llvm.lshr" => self.inst(pick(Opcode::LSRVWr, Opcode::LSRVXr), &[A::R(rd), A::R(rx), A::R(ry)]),
            "llvm.ashr" => self.inst(pick(Opcode::ASRVWr, Opcode::ASRVXr), &[A::R(rd), A::R(rx), A::R(ry)]),
            "llvm.sdiv" => self.inst(pick(Opcode::SDIVWr, Opcode::SDIVXr), &[A::R(rd), A::R(rx), A::R(ry)]),
            "llvm.udiv" => self.inst(pick(Opcode::UDIVWr, Opcode::UDIVXr), &[A::R(rd), A::R(rx), A::R(ry)]),
            "llvm.srem" | "llvm.urem" => {
                let div = if name == "llvm.srem" { pick(Opcode::SDIVWr, Opcode::SDIVXr) } else { pick(Opcode::UDIVWr, Opcode::UDIVXr) };
                self.inst(div, &[A::R(rd), A::R(rx), A::R(ry)]);
                self.inst(pick(Opcode::MSUBWrrr, Opcode::MSUBXrrr), &[A::R(rd), A::R(rd), A::R(ry), A::R(rx)])
            }
            other => return Err(Error(format!("{other} is not supported"))),
        };
        self.write(r, d)
    }

    fn icmp_cond(p: ICmpPredicate) -> Cond {
        match p {
            ICmpPredicate::Eq => Cond::Eq,
            ICmpPredicate::Ne => Cond::Ne,
            ICmpPredicate::Slt => Cond::Lt,
            ICmpPredicate::Sle => Cond::Le,
            ICmpPredicate::Sgt => Cond::Gt,
            ICmpPredicate::Sge => Cond::Ge,
            ICmpPredicate::Ult => Cond::Lo,
            ICmpPredicate::Ule => Cond::Ls,
            ICmpPredicate::Ugt => Cond::Hi,
            ICmpPredicate::Uge => Cond::Hs,
        }
    }

    /// `cset`: `csinc d, wzr, wzr, !cond`.
    fn cset(&mut self, d: Reg, c: Cond) {
        let w = Class::GPR32.of(d);
        self.inst(Opcode::CSINCWr, &[A::R(w), A::R(Reg::WZR), A::R(Reg::WZR), A::I(c.invert() as i64)]);
    }

    /// `AArch64FastISel::emitCmp`: 64-bit `subs` on operands sign-extended for a signed compare.
    fn icmp(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.result(op)?;
        let p = Pred::of::<ICmpPredicate>(self.body, op)?;
        let (a, b) = (self.operand(op, 0)?, self.operand(op, 1)?);
        let bits = self.int_bits(a)?;
        let (x, y) = (Pool::TEMPS[1], Pool::TEMPS[2]);
        self.read_into(a, x)?;
        self.read_into(b, y)?;
        if matches!(p, ICmpPredicate::Slt | ICmpPredicate::Sle | ICmpPredicate::Sgt | ICmpPredicate::Sge) {
            self.sext(x, bits);
            self.sext(y, bits);
        }
        self.inst(Opcode::SUBSXrs, &[A::R(Reg::XZR), A::R(x), A::R(y), A::I(0)]);
        self.cset(Pool::TEMPS[0], Self::icmp_cond(p));
        self.write(r, Pool::TEMPS[0])
    }

    /// `changeFCMPPredToAArch64CC`: one condition, or two or-ed.
    fn fcmp(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.result(op)?;
        let pred = Pred::of::<FCmpPredicate>(self.body, op)?;
        let (one, two) = match pred {
            FCmpPredicate::False | FCmpPredicate::True => {
                self.materialize(Pool::TEMPS[0], u64::from(pred == FCmpPredicate::True));
                return self.write_bits(r, Pool::TEMPS[0]);
            }
            FCmpPredicate::Oeq => (Cond::Eq, None),
            FCmpPredicate::Ogt => (Cond::Gt, None),
            FCmpPredicate::Oge => (Cond::Ge, None),
            FCmpPredicate::Olt => (Cond::Mi, None),
            FCmpPredicate::Ole => (Cond::Ls, None),
            FCmpPredicate::One => (Cond::Mi, Some(Cond::Gt)),
            FCmpPredicate::Ord => (Cond::Vc, None),
            FCmpPredicate::Uno => (Cond::Vs, None),
            FCmpPredicate::Ueq => (Cond::Eq, Some(Cond::Vs)),
            FCmpPredicate::Ugt => (Cond::Hi, None),
            FCmpPredicate::Uge => (Cond::Pl, None),
            FCmpPredicate::Ult => (Cond::Lt, None),
            FCmpPredicate::Ule => (Cond::Le, None),
            FCmpPredicate::Une => (Cond::Ne, None),
        };
        let (a, b) = (self.operand(op, 0)?, self.operand(op, 1)?);
        let t = self.mvt(a)?;
        let c = Class::float(t);
        let x = self.read(a, Pool::FTEMPS[0], c)?;
        let y = self.read(b, Pool::FTEMPS[1], c)?;
        self.inst(if t == Mvt::F32 { Opcode::FCMPSrr } else { Opcode::FCMPDrr }, &[A::R(x), A::R(y)]);
        self.cset(Pool::TEMPS[0], one);
        if let Some(two) = two {
            self.cset(Pool::TEMPS[1], two);
            let (d, s) = (Class::GPR32.of(Pool::TEMPS[0]), Class::GPR32.of(Pool::TEMPS[1]));
            self.inst(Opcode::ORRWrs, &[A::R(d), A::R(d), A::R(s), A::I(0)]);
        }
        self.write(r, Pool::TEMPS[0])
    }

    /// `cmp w, #0` and `csel` / `fcsel` on `ne`.
    fn select(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.result(op)?;
        let (c, t, f) = (self.operand(op, 0)?, self.operand(op, 1)?, self.operand(op, 2)?);
        let ty = self.mvt(r)?;
        let cond = self.read(c, Pool::TEMPS[2], Class::GPR32)?;
        self.inst(Opcode::SUBSWri, &[A::R(Reg::WZR), A::R(cond), A::I(0)]);
        if ty.is_float() {
            let class = Class::float(ty);
            let x = self.read(t, Pool::FTEMPS[0], class)?;
            let y = self.read(f, Pool::FTEMPS[1], class)?;
            let d = class.of(Pool::FTEMPS[0]);
            self.inst(if ty == Mvt::F32 { Opcode::FCSELSrrr } else { Opcode::FCSELDrrr }, &[A::R(d), A::R(x), A::R(y), A::I(Cond::Ne as i64)]);
            return self.write(r, d);
        }
        let x = self.read(t, Pool::TEMPS[0], Class::GPR64)?;
        let y = self.read(f, Pool::TEMPS[1], Class::GPR64)?;
        let d = Pool::TEMPS[0];
        self.inst(Opcode::CSELXr, &[A::R(d), A::R(x), A::R(y), A::I(Cond::Ne as i64)]);
        self.write(r, d)
    }

    fn int_cast(&mut self, op: OpId, signed: bool) -> Result<(), Error> {
        let r = self.result(op)?;
        let a = self.operand(op, 0)?;
        let (from, to) = (self.mvt(a)?, self.mvt(r)?);
        // the same bits in a register of the other kind, or as another vector
        if self.body[op].name() == "llvm.bitcast" && from.bits() == to.bits() && (from.is_float() || to.is_float()) {
            let ca = if from.is_float() { Class::float(from) } else { Class::GPR64 };
            let x = self.read(a, if from.is_float() { Pool::FTEMPS[1] } else { Pool::TEMPS[1] }, ca)?;
            let u = self.out(r, if to.is_float() { Pool::FTEMPS[0] } else { Pool::TEMPS[0] });
            self.copy(u, x);
            return self.write(r, u);
        }
        if from.is_float() != to.is_float() {
            return Err(Error(format!("{} from {from:?} to {to:?} is not supported", self.body[op].name())));
        }
        // a zero-extension or a pointer cast: the register already holds it so
        if !signed && !from.is_float() && self.int_bits(a)? <= self.int_bits(r)? {
            let x = self.read(a, Pool::TEMPS[0], Class::GPR64)?;
            return self.write_bits(r, x);
        }
        let unit = self.out(r, if from.is_float() { Pool::FTEMPS[0] } else { Pool::TEMPS[0] });
        self.read_into(a, unit)?;
        if signed {
            self.sext(unit, self.int_bits(a)?);
        }
        self.write(r, unit)
    }

    /// Through the 64-bit conversions, the integer extended to 64 bits first.
    fn int_to_float(&mut self, op: OpId, signed: bool) -> Result<(), Error> {
        let r = self.result(op)?;
        let a = self.operand(op, 0)?;
        let to = self.mvt(r)?;
        let x = Pool::TEMPS[0];
        self.read_into(a, x)?;
        if signed {
            self.sext(x, self.int_bits(a)?);
        }
        let opcode = match (signed, to) {
            (true, Mvt::F32) => Opcode::SCVTFUXSri,
            (true, _) => Opcode::SCVTFUXDri,
            (false, Mvt::F32) => Opcode::UCVTFUXSri,
            (false, _) => Opcode::UCVTFUXDri,
        };
        let d = Class::float(to).of(Pool::FTEMPS[0]);
        self.inst(opcode, &[A::R(d), A::R(x)]);
        self.write(r, d)
    }

    /// Through the 64-bit conversions.
    fn float_to_int(&mut self, op: OpId, signed: bool) -> Result<(), Error> {
        let r = self.result(op)?;
        let a = self.operand(op, 0)?;
        let from = self.mvt(a)?;
        let x = self.read(a, Pool::FTEMPS[0], Class::float(from))?;
        let opcode = match (signed, from) {
            (true, Mvt::F32) => Opcode::FCVTZSUXSr,
            (true, _) => Opcode::FCVTZSUXDr,
            (false, Mvt::F32) => Opcode::FCVTZUUXSr,
            (false, _) => Opcode::FCVTZUUXDr,
        };
        self.inst(opcode, &[A::R(Pool::TEMPS[0]), A::R(x)]);
        self.write(r, Pool::TEMPS[0])
    }

    /// The load or store of `t` with an unsigned scaled offset, and with a register offset.
    fn access(t: Mvt, load: bool) -> (Opcode, Opcode, Option<Class>) {
        match (t, load) {
            (Mvt::I1 | Mvt::I8, true) => (Opcode::LDRBBui, Opcode::LDRBBroX, Some(Class::GPR32)),
            (Mvt::I16, true) => (Opcode::LDRHHui, Opcode::LDRHHroX, Some(Class::GPR32)),
            (Mvt::I32, true) => (Opcode::LDRWui, Opcode::LDRWroX, Some(Class::GPR32)),
            (Mvt::I64, true) => (Opcode::LDRXui, Opcode::LDRXroX, Some(Class::GPR64)),
            (Mvt::F32, true) => (Opcode::LDRSui, Opcode::LDRSroX, Some(Class::FPR32)),
            (Mvt::F64, true) => (Opcode::LDRDui, Opcode::LDRDroX, Some(Class::FPR64)),
            (Mvt::I1 | Mvt::I8, false) => (Opcode::STRBBui, Opcode::STRBBroX, Some(Class::GPR32)),
            (Mvt::I16, false) => (Opcode::STRHHui, Opcode::STRHHroX, Some(Class::GPR32)),
            (Mvt::I32, false) => (Opcode::STRWui, Opcode::STRWroX, Some(Class::GPR32)),
            (Mvt::I64, false) => (Opcode::STRXui, Opcode::STRXroX, Some(Class::GPR64)),
            (Mvt::F32, false) => (Opcode::STRSui, Opcode::STRSroX, Some(Class::FPR32)),
            (Mvt::F64, false) => (Opcode::STRDui, Opcode::STRDroX, Some(Class::FPR64)),
            (t, true) if t.bits() == 128 => (Opcode::LDRQui, Opcode::LDRQroX, Some(Class::FPR128)),
            (t, false) if t.bits() == 128 => (Opcode::STRQui, Opcode::STRQroX, Some(Class::FPR128)),
            (_, true) => (Opcode::LDRDui, Opcode::LDRDroX, Some(Class::FPR64)),
            (_, false) => (Opcode::STRDui, Opcode::STRDroX, Some(Class::FPR64)),
        }
    }

    fn load(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.result(op)?;
        let addr = self.operand(op, 0)?;
        let t = self.mvt(r)?;
        let (ui, ro, class) = Self::access(t, true);
        let class = class.unwrap_or(Class::GPR64);
        let dst = class.of(self.out(r, if t.is_float() { Pool::FTEMPS[0] } else { Pool::TEMPS[0] }));
        match self.frame_slot(addr) {
            Some(name) => {
                self.frame_index(name);
                self.inst(ro, &[A::R(dst), A::R(Pool::FRAME), A::R(Pool::INDEX), A::I(0)]);
            }
            None => {
                let p = self.read(addr, Pool::TEMPS[1], Class::GPR64)?;
                self.inst(ui, &[A::R(dst), A::R(p), A::I(0)]);
            }
        }
        self.write(r, dst)
    }

    fn store(&mut self, op: OpId) -> Result<(), Error> {
        let (v, addr) = (self.operand(op, 0)?, self.operand(op, 1)?);
        let t = self.mvt(v)?;
        let (ui, ro, class) = Self::access(t, false);
        let class = class.unwrap_or(Class::GPR64);
        let src = self.read(v, if t.is_float() { Pool::FTEMPS[0] } else { Pool::TEMPS[0] }, class)?;
        match self.frame_slot(addr) {
            Some(name) => {
                self.frame_index(name);
                self.inst(ro, &[A::R(src), A::R(Pool::FRAME), A::R(Pool::INDEX), A::I(0)]);
            }
            None => {
                let p = self.read(addr, Pool::TEMPS[1], Class::GPR64)?;
                self.inst(ui, &[A::R(src), A::R(p), A::I(0)]);
            }
        }
        Ok(())
    }

    /// The address of the frame area the alloca has.
    fn alloca(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.result(op)?;
        let Some(&at) = self.allocas.get(&r) else { return self.dynamic_alloca(op) };
        let d = Pool::TEMPS[0];
        self.materialize(d, i64::from(at).cast_unsigned());
        self.inst(Opcode::ADDXrs, &[A::R(d), A::R(Pool::FRAME), A::R(d), A::I(0)]);
        self.write(r, d)
    }

    fn gep(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.result(op)?;
        let elem = match self.body[op].get("elem_type") {
            Some(mlirformat::Attribute::Type(t)) => t.clone(),
            _ => return Err(Error("getelementptr without an element type".into())),
        };
        let size = i64::from(Mvt::try_from(&elem).map_err(|_| Error(format!("getelementptr over {elem} is not supported")))?.bits().div_ceil(8));
        let raw: Vec<i64> = match self.body[op].get("rawConstantIndices") {
            Some(mlirformat::Attribute::DenseArray { values, .. }) => values.iter().map(|v| v.parse::<i64>().map_err(|_| Error(format!("bad index {v}")))).collect::<Result<_, _>>()?,
            _ => return Err(Error("getelementptr without indices".into())),
        };
        let [index] = raw[..] else { return Err(Error("getelementptr with more than one index is not supported".into())) };
        let (d, i, s) = (self.out(r, Pool::TEMPS[0]), Pool::TEMPS[1], Pool::TEMPS[2]);
        const DYNAMIC: i64 = i32::MIN as i64;
        // a constant offset added to the base where it is
        if index != DYNAMIC && (1..IMM12).contains(&(index * size).abs()) {
            let off = index * size;
            let b = self.read(self.operand(op, 0)?, d, Class::GPR64)?;
            let (o, k) = if off > 0 { (Opcode::ADDXri, off) } else { (Opcode::SUBXri, -off) };
            self.inst(o, &[A::R(d), A::R(b), A::I(k)]);
            return self.write(r, d);
        }
        // the index first: the result's register may be the one it is in
        if index == DYNAMIC {
            let iv = self.operand(op, 1)?;
            self.read_into(iv, i)?;
            self.sext(i, self.int_bits(iv)?);
        }
        self.read_into(self.operand(op, 0)?, d)?;
        if index == DYNAMIC {
            if size.count_ones() == 1 {
                // `add x, x, i, lsl #k`
                self.inst(Opcode::ADDXrs, &[A::R(d), A::R(d), A::R(i), A::I(i64::from(size.trailing_zeros()))]);
            } else {
                self.materialize(s, size.cast_unsigned());
                self.inst(Opcode::MADDXrrr, &[A::R(d), A::R(i), A::R(s), A::R(d)]);
            }
        } else if index != 0 {
            let off = index * size;
            if (1..IMM12).contains(&off) {
                self.inst(Opcode::ADDXri, &[A::R(d), A::R(d), A::I(off)]);
            } else if (1..IMM12).contains(&-off) {
                self.inst(Opcode::SUBXri, &[A::R(d), A::R(d), A::I(-off)]);
            } else {
                self.materialize(s, off.cast_unsigned());
                self.inst(Opcode::ADDXrs, &[A::R(d), A::R(d), A::R(s), A::I(0)]);
            }
        }
        self.write(r, d)
    }

    /// The C convention: arguments in `x0`.. / `d0`.., the callee's address from a literal.
    fn call(&mut self, op: OpId) -> Result<(), Error> {
        let Some(callee) = Template::callee(self.body, op).map(String::from) else { return self.call_args(op, None) };
        if self.stencil.is_some() {
            match Callee::from(callee.as_str()) {
                Callee::Slot(_) => return Ok(()),
                Callee::Jump(_) => {
                    let at = self.inst(Opcode::B, &[A::Rel]).at;
                    self.hole(at, HoleKind::Branch26, callee);
                    return Ok(());
                }
                Callee::Hole(_) => {
                    let r = self.result(op)?;
                    let at = self.literal64(Pool::TEMPS[0]);
                    self.hole(at, HoleKind::Abs64, callee);
                    return self.write_bits(r, Pool::TEMPS[0]);
                }
                Callee::Runtime(_) => {}
            }
        }
        self.call_args(op, Some(callee))
    }

    fn pass(&mut self, values: &[ValueId], to: BlockId) -> Result<(), Error> {
        let args: Vec<ValueId> = self.body[to].args.iter().copied().collect();
        if self.stencil.is_some() && !values.is_empty() {
            return Err(Error("a stencil passes no block arguments".into()));
        }
        if args.len() != values.len() {
            return Err(Error("a jump with the wrong number of block arguments".into()));
        }
        // A parallel copy: each move once nothing still reads its destination; a cycle is
        // broken through `x16`.
        // (a 128-bit vector's through `d30`)
        let mut moves: Vec<(Loc, Loc, Mvt)> = Vec::new();
        for (&v, &a) in values.iter().zip(&args) {
            let (src, dst) = (self.slot(v)?, self.slot(a)?);
            if src != dst {
                moves.push((dst, src, self.mvt(a)?));
            }
        }
        while !moves.is_empty() {
            match moves.iter().position(|&(d, ..)| !moves.iter().any(|&(_, s, _)| s == d)) {
                Some(i) => {
                    let (d, s, t) = moves.remove(i);
                    self.move_loc(d, s, t);
                }
                None => {
                    let (_, s, t) = moves[0];
                    let temp = if t.bits() == 128 { Loc::Fpr(Pool::FTEMPS[0]) } else { Loc::Gpr(Pool::TEMPS[0]) };
                    self.move_loc(temp, s, t);
                    moves[0].1 = temp;
                }
            }
        }
        Ok(())
    }

    /// The 64 bits at `src` to `dst` (`x16` between two slots).
    /// Whether passing `values` to `to`'s arguments moves nothing (each is where its argument is).
    fn edge_free(&self, values: &[ValueId], to: BlockId) -> bool {
        // an argument nothing reads, or a constant made where it is read, takes no copy
        values.iter().zip(self.body[to].args.iter()).all(|(v, a)| match self.slots.get(a) {
            None | Some(Loc::Remat(_)) => true,
            l => self.slots.get(v) == l,
        })
    }

    fn move_loc(&mut self, dst: Loc, src: Loc, ty: Mvt) {
        let t = Pool::TEMPS[0];
        // a float register's as a `d` register's, a 128-bit vector's whole
        let fpr = if ty.bits() == 128 { ty } else { Mvt::F64 };
        match (dst, src) {
            (Loc::Slot(d), Loc::Slot(s)) if ty.bits() == 128 => {
                self.load_slot(Pool::FTEMPS[0], ty, s);
                self.store_slot(Pool::FTEMPS[0], ty, d);
            }
            (Loc::Slot(d), Loc::Slot(s)) => {
                self.load_slot(t, Mvt::I64, s);
                self.store_slot(t, Mvt::I64, d);
            }
            (Loc::Slot(d), Loc::Gpr(r) | Loc::Fpr(r)) => self.store_slot(r, if r.is_fpr() { fpr } else { Mvt::I64 }, d),
            (Loc::Gpr(r) | Loc::Fpr(r), Loc::Slot(s)) => self.load_slot(r, if r.is_fpr() { fpr } else { Mvt::I64 }, s),
            (Loc::Gpr(d) | Loc::Fpr(d), Loc::Gpr(s) | Loc::Fpr(s)) => self.copy(d, s),
            (Loc::Gpr(d) | Loc::Fpr(d), Loc::Remat(bits)) => self.remat(d, bits, d.is_fpr()),
            (Loc::Slot(d), Loc::Remat(bits)) => {
                self.materialize(t, bits);
                self.store_slot(t, Mvt::I64, d);
            }
            (Loc::Remat(_), _) => {}
        }
    }

    fn jump_to(&mut self, to: BlockId) {
        let p = self.inst(Opcode::B, &[A::Rel]);
        self.fixups.push((p, to));
    }

    /// A conditional branch to `t` just emitted, taken to `f` instead on the opposite condition
    /// when `t` is the block emitted next (`b.cc`, `cbz` / `cbnz`, `tbz` / `tbnz`): whether it was.
    fn invert_last(&mut self, t: BlockId, f: BlockId) -> bool {
        if self.stencil.is_some() || self.next != Some(t) {
            return false;
        }
        self.flip_last(t, f)
    }

    /// The conditional branch to `t` just emitted, on the opposite condition to `f`: whether it
    /// was one.
    fn flip_last(&mut self, t: BlockId, f: BlockId) -> bool {
        let Some(&(p, to)) = self.fixups.last() else { return false };
        if to != t || p.at + 4 != self.asm.here() {
            return false;
        }
        let at = p.at;
        let w = u32::from_le_bytes([self.asm.bytes[at], self.asm.bytes[at + 1], self.asm.bytes[at + 2], self.asm.bytes[at + 3]]);
        let flipped = if w & 0xff00_0010 == 0x5400_0000 && (w & 0xe) != 0xe {
            // b.cc: the condition's low bit (not `al` / `nv`)
            w ^ 1
        } else if w & 0x7e00_0000 == 0x3400_0000 || w & 0x7e00_0000 == 0x3600_0000 {
            // cbz / cbnz, tbz / tbnz: bit 24
            w ^ (1 << 24)
        } else {
            return false;
        };
        self.asm.bytes[at..at + 4].copy_from_slice(&flipped.to_le_bytes());
        if let Some(last) = self.fixups.last_mut() {
            last.1 = f;
        }
        true
    }

    /// The jump that ends a block: none to the block emitted next (not in a stencil, whose
    /// blocks' order is its own).
    fn jump_last(&mut self, to: BlockId) {
        if self.stencil.is_none() && self.next == Some(to) {
            return;
        }
        self.jump_to(to);
    }

    fn branch(&mut self, op: OpId) -> Result<(), Error> {
        let to = *self.body[op].successors().first().ok_or_else(|| Error("llvm.br without a successor".into()))?;
        let values: Vec<ValueId> = self.body[op].operands().iter().copied().collect();
        self.pass(&values, to)?;
        self.jump_last(to);
        Ok(())
    }

    /// The branches with a pad ([`pads`](Self::pads)): a block's `llvm.cond_br` back to a header
    /// above it (or itself) with copies on that edge, one for a header.
    fn pads(&self, blocks: &[BlockId]) -> BTreeMap<BlockId, OpId> {
        let at: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(k, &b)| (b, k)).collect();
        let mut out = BTreeMap::new();
        let mut taken = alloc::collections::BTreeSet::new();
        for (j, &b) in blocks.iter().enumerate() {
            let Some(br) = self.body.block_ops(b).last().copied().filter(|&o| self.body[o].is::<mlirformat::llvm::CondBrOp>()) else { continue };
            let edges = self.edges(br);
            let back = |k: usize| at.get(&edges[k].0).is_some_and(|&x| x <= j && x > 0) && !self.edge_free(&edges[k].1, edges[k].0);
            // one edge back with copies (the true one first)
            let Some(k) = (0..2).find(|&k| back(k)).filter(|_| edges[0].0 != edges[1].0) else { continue };
            let to = edges[k].0;
            if taken.insert(to) {
                out.insert(to, br);
            } else {
                out.remove(&to);
            }
        }
        out
    }

    /// The successors of `br` (true, false) with the values each takes.
    fn edges(&self, br: OpId) -> [(BlockId, Vec<ValueId>); 2] {
        let succ: Vec<BlockId> = self.body[br].successors().iter().copied().collect();
        let sizes: Vec<usize> = crate::targets::operand_segments(self.body, br).unwrap_or_else(|| alloc::vec![1, 0, 0]);
        let ops: Vec<ValueId> = self.body[br].operands().iter().copied().collect();
        let (nt, nf) = (sizes.get(1).copied().unwrap_or(0), sizes.get(2).copied().unwrap_or(0));
        [(succ[0], ops[1..=nt].to_vec()), (succ[1], ops[1 + nt..1 + nt + nf].to_vec())]
    }

    /// The padded edge of `br` ([`pads`](Self::pads)): its successor and values, and the other's.
    fn pad_edge(&self, br: OpId) -> Result<((BlockId, Vec<ValueId>), (BlockId, Vec<ValueId>)), Error> {
        let [t, f] = self.edges(br);
        if self.pads.get(&t.0) == Some(&br) {
            Ok((t, f))
        } else if self.pads.get(&f.0) == Some(&br) {
            Ok((f, t))
        } else {
            Err(Error("llvm.cond_br: no pad".into()))
        }
    }

    fn cond_branch(&mut self, op: OpId) -> Result<(), Error> {
        let succ: Vec<BlockId> = self.body[op].successors().iter().copied().collect();
        let [t, f] = succ[..] else { return Err(Error("llvm.cond_br needs two successors".into())) };
        let sizes: Vec<usize> = crate::targets::operand_segments(self.body, op).unwrap_or_else(|| alloc::vec![1, 0, 0]);
        let ops: Vec<ValueId> = self.body[op].operands().iter().copied().collect();
        let (nt, nf) = (sizes.get(1).copied().unwrap_or(0), sizes.get(2).copied().unwrap_or(0));
        let c = self.read(ops[0], Pool::TEMPS[2], Class::GPR32)?;
        // the copies of a back edge before its header: the branch to them
        if let Some(&pad) = self.pad_at.get(&op) {
            let ((to, _), (other, values)) = self.pad_edge(op)?;
            let p = self.inst(if to == t { Opcode::CBNZW } else { Opcode::CBZW }, &[A::R(c), A::Rel]);
            self.asm.patch(p, pad);
            self.pass(&values, other)?;
            self.jump_last(other);
            return Ok(());
        }
        // no copies on either edge: one branch, the other falling through where it can
        if self.edge_free(&ops[1..=nt], t) && self.edge_free(&ops[1 + nt..1 + nt + nf], f) {
            if self.stencil.is_none() && self.next == Some(t) {
                let p = self.inst(Opcode::CBZW, &[A::R(c), A::Rel]);
                self.fixups.push((p, f));
                return Ok(());
            }
            let p = self.inst(Opcode::CBNZW, &[A::R(c), A::Rel]);
            self.fixups.push((p, t));
            self.jump_last(f);
            return Ok(());
        }
        // copies on one edge only: the branch straight to the other
        if self.edge_free(&ops[1 + nt..1 + nt + nf], f) {
            let p = self.inst(Opcode::CBZW, &[A::R(c), A::Rel]);
            self.fixups.push((p, f));
            self.pass(&ops[1..=nt], t)?;
            self.jump_last(t);
            return Ok(());
        }
        if self.edge_free(&ops[1..=nt], t) {
            let p = self.inst(Opcode::CBNZW, &[A::R(c), A::Rel]);
            self.fixups.push((p, t));
            self.pass(&ops[1 + nt..1 + nt + nf], f)?;
            self.jump_last(f);
            return Ok(());
        }
        let to_false = self.inst(Opcode::CBZW, &[A::R(c), A::Rel]);
        self.pass(&ops[1..=nt], t)?;
        self.jump_to(t);
        let here = self.asm.here();
        self.asm.patch(to_false, here);
        self.pass(&ops[1 + nt..1 + nt + nf], f)?;
        self.jump_last(f);
        Ok(())
    }

    fn ret(&mut self, op: OpId) -> Result<(), Error> {
        if self.tail_ret == Some(op) {
            return Ok(());
        }
        if self.stencil.is_some() {
            if !self.body[op].operands().is_empty() {
                return Err(Error("a stencil returns nothing".into()));
            }
            let p = self.inst(Opcode::B, &[A::Rel]);
            self.stencil.as_mut().expect("a stencil").ends.push(p);
            return Ok(());
        }
        let (mut ints, mut floats) = (0usize, 0usize);
        for v in self.body[op].operands().iter().copied().collect::<Vec<_>>() {
            let t = self.mvt(v)?;
            let (n, list) = if t.is_float() { (&mut floats, Reg::rets(Mvt::F64)) } else { (&mut ints, Reg::rets(Mvt::I64)) };
            let ret = *list.get(*n).ok_or_else(|| Error("too many values returned".into()))?;
            *n += 1;
            self.read_into(v, ret)?;
        }
        self.epilogue();
        Ok(())
    }

    /// Where each of `args` goes: the first `fixed` in `x0`..`x7` / `d0`..`d7` by class, the rest
    /// of a class in 8-byte stack slots; past `fixed` (variadic ones) on the stack on Apple's
    /// arm64. And the stack bytes they take.
    /// Where AAPCS64 (Apple's variant when `apple`) puts each argument, by the groups the
    /// legalizer made (`ArgAbi`; a libcall's arguments are each their own):
    /// - the `sret` pointer in `x8`;
    /// - a homogeneous float aggregate in as many `v` registers, or all of it on the stack (and
    ///   no `v` register after it);
    /// - any other group of several scalars (a composite, an `i128`) in consecutive `x`
    ///   registers, an even one first when 16-aligned, or all of it on the stack;
    /// - a scalar in the next register of its class, or on the stack: in an eight-byte slot, at
    ///   its own size and alignment on Apple; Apple's variadic arguments all in eight-byte slots.
    fn places(&self, args: &[ValueId], fixed: usize, abi: &[ArgAbi]) -> Result<(Vec<Place>, i32), Error> {
        let (iregs, fregs) = (Reg::args(Mvt::I64), Reg::args(Mvt::F64));
        let (mut ngrn, mut nsrn, mut stack) = (0usize, 0usize, 0i32);
        let mut out = Vec::with_capacity(args.len());
        let mut i = 0;
        while i < args.len() {
            let a = abi.get(i).copied();
            let n = match a {
                Some(a) => 1 + (i + 1..args.len()).take_while(|&k| abi.get(k).is_some_and(|b| b.group == a.group)).count(),
                None => 1,
            };
            let ts: Vec<Mvt> = args[i..i + n].iter().map(|&v| self.mvt(v)).collect::<Result<_, _>>()?;
            let bytes = |t: Mvt| -> i32 { (t.bits().max(8) / 8) as i32 };
            let align = |at: i32, to: i32| (at + to - 1) / to * to;
            let has = |f: u8| a.is_some_and(|a| a.has(f));
            let group_align = a.map_or(8, |a| a.align as i32);
            if has(ArgAbi::SRET) {
                out.push(Place::Reg(Reg::X8));
            } else if self.apple && i >= fixed {
                for _ in 0..n {
                    out.push(Place::Stack(stack, 8));
                    stack += 8;
                }
            } else if has(ArgAbi::HFA) || (n == 1 && ts[0].is_float()) {
                if nsrn + n <= fregs.len() {
                    for _ in 0..n {
                        out.push(Place::Reg(fregs[nsrn]));
                        nsrn += 1;
                    }
                } else {
                    nsrn = fregs.len();
                    stack = align(stack, if self.apple { bytes(ts[0]) } else { 8.max(group_align) });
                    let start = stack;
                    for &t in &ts {
                        out.push(Place::Stack(stack, bytes(t) as u8));
                        stack += bytes(t);
                    }
                    if !self.apple {
                        stack = start + align(stack - start, 8);
                    }
                }
            } else if n > 1 {
                if group_align >= 16 && ngrn % 2 == 1 {
                    ngrn += 1;
                }
                if ngrn + n <= iregs.len() {
                    for _ in 0..n {
                        out.push(Place::Reg(iregs[ngrn]));
                        ngrn += 1;
                    }
                } else {
                    ngrn = iregs.len();
                    stack = align(stack, 8.max(group_align.min(16)));
                    for _ in 0..n {
                        out.push(Place::Stack(stack, 8));
                        stack += 8;
                    }
                }
            } else if ngrn < iregs.len() {
                out.push(Place::Reg(iregs[ngrn]));
                ngrn += 1;
            } else if self.apple {
                let b = bytes(ts[0]);
                stack = align(stack, b);
                out.push(Place::Stack(stack, b as u8));
                stack += b;
            } else {
                out.push(Place::Stack(stack, 8));
                stack += 8;
            }
            i += n;
        }
        Ok((out, align8(stack)))
    }

    /// A call: arguments placed (`places`), the callee `bl` (or through its address in `x16`
    /// when indirect, the first operand), the results from `x0`.. / `d0`.. by class.
    fn call_args(&mut self, op: OpId, callee: Option<String>) -> Result<(), Error> {
        let ops: Vec<ValueId> = self.body[op].operands().iter().copied().collect();
        let (target, args) = match &callee {
            Some(_) => (None, &ops[..]),
            None => (Some(ops[0]), &ops[1..]),
        };
        let fixed = match self.body[op].get("legal.fixed") {
            Some(a) => usize::try_from(crate::Attrs::as_int(&a)?).unwrap_or(0) - usize::from(target.is_some()),
            None => args.len(),
        };
        let abi = ArgAbi::of(self.body, op, "legal.args").unwrap_or_default();
        let (places, stack) = self.places(args, fixed, &abi)?;
        let area = (stack + 15) & !15;
        if area > 0 {
            self.inst(Opcode::SUBXri, &[A::R(Reg::SP), A::R(Reg::SP), A::I(area.into())]);
        }
        for (&v, &p) in args.iter().zip(&places) {
            if let Place::Stack(off, n) = p {
                let t = self.mvt(v)?;
                if t.is_float() {
                    let (class, op) = if n == 4 { (Class::FPR32, Opcode::STRSui) } else { (Class::FPR64, Opcode::STRDui) };
                    let x = self.read(v, Pool::FTEMPS[0], class)?;
                    self.inst(op, &[A::R(class.of(x)), A::R(Reg::SP), A::I((off / i32::from(n)).into())]);
                } else {
                    let x = self.read(v, Pool::TEMPS[0], Class::GPR64)?;
                    let (x, op) = match n {
                        1 => (Class::GPR32.of(x), Opcode::STRBBui),
                        2 => (Class::GPR32.of(x), Opcode::STRHHui),
                        4 => (Class::GPR32.of(x), Opcode::STRWui),
                        _ => (x, Opcode::STRXui),
                    };
                    self.inst(op, &[A::R(x), A::R(Reg::SP), A::I((off / i32::from(n)).into())]);
                }
            }
        }
        // `x8` last: a far frame slot's address is made in it
        let mut regs: Vec<(usize, Reg)> = places.iter().enumerate().filter_map(|(k, p)| if let Place::Reg(r) = p { Some((k, *r)) } else { None }).collect();
        regs.sort_by_key(|&(_, r)| r == Reg::X8);
        for (k, r) in regs {
            let v = args[k];
            self.read_into(v, r)?;
            // Apple's callee takes an `i8` / `i16` extended to 32 bits
            if let Some(a) = abi.get(k)
                && self.apple
                && !r.is_fpr()
                && (a.has(ArgAbi::SEXT) || a.has(ArgAbi::ZEXT))
                && let bits @ (1 | 8 | 16) = self.mvt(v)?.bits()
            {
                let w = Class::GPR32.of(r);
                let op = if a.has(ArgAbi::SEXT) { Opcode::SBFMWri } else { Opcode::UBFMWri };
                self.inst(op, &[A::R(w), A::R(w), A::I(0), A::I(i64::from(bits) - 1)]);
            }
        }
        // a sibling call: the frame left, a jump to the callee, which returns to our caller
        if let Some(ret) = self.sibcall(op, callee.as_deref(), stack, &abi)
            && let Some(callee) = callee.clone()
        {
            self.leave();
            let at = self.inst(Opcode::B, &[A::Rel]).at;
            self.relocs.push(MachineReloc { offset: at, symbol: callee, kind: RelocKind::Branch26 });
            self.tail_ret = Some(ret);
            return Ok(());
        }
        match (callee, target) {
            (Some(callee), _) if self.stencil.is_none() && self.model == CodeModel::Small => {
                let at = self.inst(Opcode::BL, &[A::Rel]).at;
                self.relocs.push(MachineReloc { offset: at, symbol: callee, kind: RelocKind::Branch26 });
            }
            (Some(callee), _) => {
                let at = self.literal64(Pool::TEMPS[0]);
                if self.stencil.is_some() {
                    self.hole(at, HoleKind::Abs64, callee);
                } else {
                    self.relocs.push(MachineReloc { offset: at, symbol: callee, kind: RelocKind::Abs64 });
                }
                self.inst(Opcode::BLR, &[A::R(Pool::TEMPS[0])]);
            }
            (None, Some(t)) => {
                self.read_into(t, Pool::TEMPS[0])?;
                self.inst(Opcode::BLR, &[A::R(Pool::TEMPS[0])]);
            }
            (None, None) => return Err(Error("a call without a callee".into())),
        }
        if area > 0 {
            self.inst(Opcode::ADDXri, &[A::R(Reg::SP), A::R(Reg::SP), A::I(area.into())]);
        }
        let (mut ints, mut floats) = (0usize, 0usize);
        for r in self.body[op].results.iter().copied().collect::<Vec<_>>() {
            let t = self.mvt(r)?;
            let (n, list) = if t.is_float() { (&mut floats, Reg::rets(Mvt::F64)) } else { (&mut ints, Reg::rets(Mvt::I64)) };
            let ret = *list.get(*n).ok_or_else(|| Error("too many results".into()))?;
            *n += 1;
            self.write(r, ret)?;
        }
        Ok(())
    }

    /// A symbol's address: `adrp` / `ldr` through the GOT in an object file (the linker or the
    /// object writer makes it direct where it can), a literal in a JIT's code.
    fn addressof(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.result(op)?;
        // a thread-local global's address is only `llvm.intr.threadlocal.address`'s, which makes it itself
        let uses = &self.body[r].uses;
        if !uses.is_empty() && uses.iter().all(|u| self.body[u.op].name() == "llvm.intr.threadlocal.address") {
            return Ok(());
        }
        let sym = match self.body[op].get("global_name") {
            Some(a) => crate::Attrs::as_symbol(&a)?.to_string(),
            None => return Err(Error("llvm.mlir.addressof without a symbol".into())),
        };
        let d = Pool::TEMPS[0];
        if self.stencil.is_none() && self.model == CodeModel::Small {
            let at = self.asm.here();
            self.asm.word(0x9000_0000 | d.code());
            self.asm.word(0xf940_0000 | d.code() << 5 | d.code());
            self.relocs.push(MachineReloc { offset: at, symbol: sym, kind: RelocKind::AdrpLdr });
        } else {
            let at = self.literal64(d);
            if self.stencil.is_some() {
                self.hole(at, HoleKind::Abs64, sym);
            } else {
                self.relocs.push(MachineReloc { offset: at, symbol: sym, kind: RelocKind::Abs64 });
            }
        }
        self.write_bits(r, d)
    }

    /// `alloca` of a count that varies: the stack lowered by the bytes rounded up to 16 (and to
    /// the alignment), its new top the address.
    fn dynamic_alloca(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.result(op)?;
        let n = self.operand(op, 0)?;
        let align = self.body[op].get("alignment").as_ref().and_then(|a| crate::Attrs::as_int(a).ok()).unwrap_or(16).max(16);
        let (x, y) = (Pool::TEMPS[1], Pool::TEMPS[2]);
        self.read_into(n, x)?;
        self.inst(Opcode::ADDXri, &[A::R(x), A::R(x), A::I(15)]);
        self.copy(y, Reg::SP);
        self.inst(Opcode::SUBXrs, &[A::R(y), A::R(y), A::R(x), A::I(0)]);
        self.materialize(x, (-align).cast_unsigned());
        self.inst(Opcode::ANDXrs, &[A::R(y), A::R(y), A::R(x), A::I(0)]);
        self.copy(Reg::SP, y);
        self.write_bits(r, y)
    }

    /// `va_start`: Apple's `va_list` points past the fixed stack arguments; AAPCS64's is
    /// `{ __stack, __gr_top, __vr_top, __gr_offs, __vr_offs }` over the register save area.
    fn va_start(&mut self, op: OpId) -> Result<(), Error> {
        if !self.variadic {
            return Err(Error("va_start in a function that is not variadic".into()));
        }
        let ap = self.operand(op, 0)?;
        let (v, p) = (Pool::TEMPS[0], Pool::TEMPS[1]);
        let stack = RECORD + self.stack_in;
        let addr = |l: &mut Self, dst: Reg, off: i32| {
            l.materialize(dst, i64::from(off).cast_unsigned());
            l.inst(Opcode::ADDXrs, &[A::R(dst), A::R(Pool::FRAME), A::R(dst), A::I(0)]);
        };
        addr(self, v, stack);
        let q = self.read(ap, p, Class::GPR64)?;
        if q != p {
            self.copy(p, q);
        }
        self.inst(Opcode::STRXui, &[A::R(v), A::R(p), A::I(0)]);
        if self.apple {
            return Ok(());
        }
        let args: Vec<ValueId> = self.body[self.body[self.body[op].parent.expect("in a block")].parent.map(|r| self.body[r].blocks[0]).expect("in a region")].args.iter().copied().collect();
        let (mut ints, mut floats) = (0i64, 0i64);
        for a in args {
            if self.mvt(a)?.is_float() { floats += 1 } else { ints += 1 }
        }
        let (ints, floats) = (ints.min(8), floats.min(8));
        addr(self, v, self.save_area + 64);
        self.inst(Opcode::STRXui, &[A::R(v), A::R(p), A::I(1)]);
        addr(self, v, self.save_area + SAVE_AREA);
        self.inst(Opcode::STRXui, &[A::R(v), A::R(p), A::I(2)]);
        self.materialize(v, (-(8 - ints) * 8).cast_unsigned());
        self.inst(Opcode::STRWui, &[A::R(Class::GPR32.of(v)), A::R(p), A::I(6)]);
        self.materialize(v, (-(8 - floats) * 16).cast_unsigned());
        self.inst(Opcode::STRWui, &[A::R(Class::GPR32.of(v)), A::R(p), A::I(7)]);
        Ok(())
    }

    /// A `thread_local`'s address: on Apple's arm64 its TLV descriptor's getter called
    /// (`adrp` / `ldr` of the descriptor, `ldr` / `blr` of its first word; `x0` the address, only
    /// `x16` / `x17` and the link register changed besides); on ELF the thread pointer plus the
    /// offset an executable gives it (local-exec).
    fn tls_address(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.result(op)?;
        // `llvm.intr.threadlocal.address(llvm.mlir.addressof @sym)`
        let global = self.operand(op, 0)?;
        let sym = match self.body.def_op(global).and_then(|g| self.body[g].get("global_name")) {
            Some(a) => crate::Attrs::as_symbol(&a)?.to_string(),
            None => return Err(Error("a thread-local address without a symbol".into())),
        };
        let x0 = Reg::X0;
        let t = Pool::TEMPS[0];
        if self.apple {
            let at = self.asm.here();
            self.asm.word(0x9000_0000 | x0.code());
            self.asm.word(0xf940_0000 | x0.code() << 5 | x0.code());
            self.asm.word(0xf940_0000 | x0.code() << 5 | t.code());
            self.inst(Opcode::BLR, &[A::R(t)]);
            self.relocs.push(MachineReloc { offset: at, symbol: sym, kind: RelocKind::Tls });
            return self.write_bits(r, x0);
        }
        self.asm.word(0xd53b_d040 | t.code()); // mrs x16, tpidr_el0
        let at = self.asm.here();
        self.asm.word(0x9140_0000 | t.code() << 5 | t.code());
        self.asm.word(0x9100_0000 | t.code() << 5 | t.code());
        self.relocs.push(MachineReloc { offset: at, symbol: sym, kind: RelocKind::Tls });
        self.write_bits(r, t)
    }

    /// `asm` with register operands (`=r` / `r`): each operand in `x0`.. in turn (no argument is
    /// live between calls), `$N` / `${N:w}` named by its register, the text assembled as the
    /// three-register forms (`add`, `sub`, `and`, `orr`, `eor`, `mul`, `lsl`, `lsr`, `asr`,
    /// `sdiv`, `udiv`) and `mov` (the rest of an assembler is M6's).
    fn inline_asm(&mut self, op: OpId) -> Result<(), Error> {
        let text = self.body[op].get_str("asm_string").unwrap_or_default();
        let constraints = self.body[op].get_str("constraints").unwrap_or_default();
        let ins: Vec<ValueId> = self.body[op].operands().iter().copied().collect();
        let outs: Vec<ValueId> = self.body[op].results.iter().copied().collect();
        let mut regs: Vec<Reg> = Vec::new();
        let (mut nout, mut nin) = (0usize, 0usize);
        for c in constraints.split(',') {
            let c = c.trim();
            if c.starts_with('~') {
                continue;
            }
            let r = *Reg::args(Mvt::I64).get(regs.len()).ok_or_else(|| Error("an asm with more than eight operands".into()))?;
            if !matches!(c.trim_start_matches(['=', '&', '+']), "r") {
                return Err(Error(format!("the asm constraint {c:?} is not supported")));
            }
            if c.starts_with('=') {
                nout += 1;
            } else {
                nin += 1;
            }
            regs.push(r);
        }
        if nout != outs.len() || nin != ins.len() {
            return Err(Error("an asm whose constraints do not match its operands".into()));
        }
        for (i, &v) in ins.iter().enumerate() {
            self.read_into(v, regs[nout + i])?;
        }
        let mut text = text.replace("\\0A", "\n").replace("\\09", " ");
        for (i, r) in regs.iter().enumerate().rev() {
            let n = r.code();
            text = text.replace(&format!("${{{i}:w}}"), &format!("w{n}")).replace(&format!("${{{i}:x}}"), &format!("x{n}")).replace(&format!("${{{i}}}"), &format!("x{n}")).replace(&format!("${i}"), &format!("x{n}"));
        }
        for line in text.split(['\n', ';']) {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let (mnemonic, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            let operands: Vec<&str> = rest.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
            let reg = |s: &str| -> Result<(Reg, bool), Error> {
                let (wide, n) = match s.as_bytes().first() {
                    Some(b'x') => (true, &s[1..]),
                    Some(b'w') => (false, &s[1..]),
                    _ => return Err(Error(format!("the asm operand {s:?} is not a register"))),
                };
                let n: usize = n.parse().map_err(|_| Error(format!("the asm operand {s:?} is not a register")))?;
                let x = *Class::GPR64.members().iter().find(|r| r.code() as usize == n).ok_or_else(|| Error(format!("no register {s}")))?;
                Ok((if wide { x } else { Class::GPR32.of(x) }, wide))
            };
            match (mnemonic, operands.as_slice()) {
                ("mov", [d, n]) => {
                    let ((d, _), (n, _)) = (reg(d)?, reg(n)?);
                    self.copy(d, n);
                }
                (m, [d, n, mm]) => {
                    let ((d, wide), (n, _), (mm, _)) = (reg(d)?, reg(n)?, reg(mm)?);
                    let pick = |w: Opcode, x: Opcode| if wide { x } else { w };
                    let zr = if wide { Reg::XZR } else { Reg::WZR };
                    let (o, extra) = match m {
                        "add" => (pick(Opcode::ADDWrs, Opcode::ADDXrs), Some(A::I(0))),
                        "sub" => (pick(Opcode::SUBWrs, Opcode::SUBXrs), Some(A::I(0))),
                        "and" => (pick(Opcode::ANDWrs, Opcode::ANDXrs), Some(A::I(0))),
                        "orr" => (pick(Opcode::ORRWrs, Opcode::ORRXrs), Some(A::I(0))),
                        "eor" => (pick(Opcode::EORWrs, Opcode::EORXrs), Some(A::I(0))),
                        "mul" => (pick(Opcode::MADDWrrr, Opcode::MADDXrrr), Some(A::R(zr))),
                        "lsl" => (pick(Opcode::LSLVWr, Opcode::LSLVXr), None),
                        "lsr" => (pick(Opcode::LSRVWr, Opcode::LSRVXr), None),
                        "asr" => (pick(Opcode::ASRVWr, Opcode::ASRVXr), None),
                        "sdiv" => (pick(Opcode::SDIVWr, Opcode::SDIVXr), None),
                        "udiv" => (pick(Opcode::UDIVWr, Opcode::UDIVXr), None),
                        _ => return Err(Error(format!("the asm instruction {line:?} is not supported"))),
                    };
                    let mut a = alloc::vec![A::R(d), A::R(n), A::R(mm)];
                    a.extend(extra);
                    self.inst(o, &a);
                }
                _ => return Err(Error(format!("the asm instruction {line:?} is not supported"))),
            }
        }
        for (i, &r) in outs.iter().enumerate() {
            self.write(r, regs[i])?;
        }
        Ok(())
    }
}
