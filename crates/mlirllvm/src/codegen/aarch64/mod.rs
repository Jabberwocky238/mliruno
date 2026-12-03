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

    fn float(t: Mvt) -> Class {
        if t == Mvt::F32 { Class::FPR32 } else { Class::FPR64 }
    }
}

impl Reg {
    fn is_fpr(self) -> bool {
        Class::FPR64.members().contains(&self.unit())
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
}

struct Pool;

impl Pool {
    /// Values not live across a call.
    const SCRATCH: [Reg; 6] = [Reg::X9, Reg::X10, Reg::X11, Reg::X12, Reg::X13, Reg::X14];
    /// Callee-saved, for values live across calls (a stencil's caller saved them).
    const SAVED: [Reg; 4] = [Reg::X19, Reg::X20, Reg::X21, Reg::X22];
    const FLOATS: [Reg; 8] = [Reg::D16, Reg::D17, Reg::D18, Reg::D19, Reg::D20, Reg::D21, Reg::D22, Reg::D23];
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
}

struct Stenciled {
    holes: Vec<Hole>,
    slots: BTreeMap<ValueId, String>,
    ends: Vec<Placed>,
}

impl<'b, 'a> Lower<'b, 'a> {
    fn new(body: &'b Body<'a>, f: OpId, level: OptLevel) -> Result<Self, Error> {
        let stencil = Template::slots(body, f).map(|slots| Stenciled { holes: Vec::new(), slots, ends: Vec::new() });
        let region = body[f].regions[0];
        let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
        for &block in &blocks {
            for op in body.block_ops(block) {
                if !body[op].regions.is_empty() {
                    return Err(Error(format!("{} has regions", body[op].name)));
                }
            }
        }
        let selected = (level != OptLevel::O0).then(|| super::machine::Selector::<dag::AArch64>::select(body, &blocks, stencil.as_ref().map(|s| &s.slots)));
        let none = BTreeMap::new();
        let mut intervals = Interval::of(body, &blocks, selected.as_ref().map_or(&none, |s| &s.folded))?;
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
        let (mut slots, used) = Self::allocate(&intervals, stencil.is_some());
        slots.extend(fixed);
        let mut next = if stencil.is_some() { Template::SPILL_TOP } else { 0 };
        let mut saved = Vec::new();
        for r in used {
            next -= 8;
            saved.push((r, next));
        }
        for iv in &intervals {
            if let alloc::collections::btree_map::Entry::Vacant(e) = slots.entry(iv.value) {
                next -= 8;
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
        let variadic = matches!(body[f].get("function_type"), Some(mlirformat::Attribute::Type(t)) if matches!(mlirformat::llvm_types::LlvmType::try_from(t), Ok(mlirformat::llvm_types::LlvmType::Func { vararg: true, .. })));
        let mut save_area = 0;
        if variadic && !apple {
            next = (next - SAVE_AREA) & !15;
            save_area = next;
        }
        let frame = (-next + 15) & !15;
        Ok(Lower { body, asm: Asm::default(), slots, saved, frame, blocks: BTreeMap::new(), fixups: Vec::new(), relocs: Vec::new(), model: CodeModel::Large, stencil, allocas, selected, apple, variadic, stack_in: 0, save_area, params: ArgAbi::of(body, f, "legal.params").unwrap_or_default() })
    }

    fn allocate(intervals: &[Interval], stencil: bool) -> (BTreeMap<ValueId, Loc>, Vec<Reg>) {
        let mut locs = BTreeMap::new();
        let mut active: Vec<(u32, Loc)> = Vec::new();
        let mut used: Vec<Reg> = Vec::new();
        for iv in intervals {
            active.retain(|&(hi, _)| hi >= iv.lo);
            let busy = |l: Loc| active.iter().any(|&(_, a)| a == l);
            let pick = if iv.float {
                if iv.across_call { None } else { Pool::FLOATS.iter().map(|&x| Loc::Fpr(x)).find(|&l| !busy(l)) }
            } else {
                let scratch = (!iv.across_call).then_some(Pool::SCRATCH.iter()).into_iter().flatten();
                scratch.chain(Pool::SAVED.iter()).map(|&r| Loc::Gpr(r)).find(|&l| !busy(l))
            };
            if let Some(l) = pick {
                if let Loc::Gpr(r) = l
                    && !stencil
                    && Pool::SAVED.contains(&r)
                    && !used.contains(&r)
                {
                    used.push(r);
                }
                locs.insert(iv.value, l);
                active.push((iv.hi, l));
            }
        }
        (locs, used)
    }

    fn inst(&mut self, op: Opcode, ops: &[A]) -> Placed {
        self.asm.inst(op, ops)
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
        self.materialize(Pool::INDEX, i64::from(d).cast_unsigned());
        self.inst(Opcode::ADDXrs, &[A::R(Pool::INDEX), A::R(Pool::FRAME), A::R(Pool::INDEX), A::I(0)]);
        (Pool::INDEX, 0)
    }

    fn load_slot(&mut self, dst: Reg, t: Mvt, d: i32) {
        let (base, off) = self.frame_at(d);
        let op = match (dst.is_fpr(), t) {
            (true, Mvt::F32) => Opcode::LDURSi,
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
        })
    }

    /// `v` into exactly `unit`.
    fn read_into(&mut self, v: ValueId, unit: Reg) -> Result<(), Error> {
        let t = self.mvt(v)?;
        let float = t.is_float();
        let class = if float { Class::FPR64 } else { Class::GPR64 };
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
            (true, true) => self.inst(Opcode::FMOVDr, &[A::R(d), A::R(s)]),
            (true, false) => self.inst(Opcode::FMOVXDr, &[A::R(d), A::R(s)]),
            (false, true) => self.inst(Opcode::FMOVDXr, &[A::R(d), A::R(s)]),
            (false, false) if d == Reg::SP || s == Reg::SP => self.inst(Opcode::ADDXri, &[A::R(d), A::R(s), A::I(0)]),
            (false, false) => self.inst(Opcode::ORRXrs, &[A::R(d), A::R(Reg::XZR), A::R(s), A::I(0)]),
        };
    }

    /// The result `v` from `src` (an integer zero-extended past its width first).
    fn write(&mut self, v: ValueId, src: Reg) -> Result<(), Error> {
        let t = self.mvt(v)?;
        let src = if t.is_float() { src } else { self.zext(src, self.int_bits(v)?) };
        match self.slot(v)? {
            Loc::Slot(d) => self.store_slot(src, t, d),
            Loc::Gpr(u) | Loc::Fpr(u) => self.copy(u, src),
        }
        Ok(())
    }

    /// `r`'s bits past `bits` cleared, in `r`'s 64-bit register (`ubfm`, `mov w`).
    fn zext(&mut self, r: Reg, bits: u32) -> Reg {
        let u = r.unit();
        match bits {
            64.. => {}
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
    fn materialize(&mut self, dst: Reg, bits: u64) {
        let d = dst.unit();
        let chunks: Vec<(i64, i64)> = (0..4).map(|i| (((bits >> (16 * i)) & 0xffff) as i64, 16 * i)).filter(|&(c, _)| c != 0).collect();
        if chunks.is_empty() {
            self.inst(Opcode::MOVZXi, &[A::R(d), A::I(0), A::I(0)]);
            return;
        }
        for (n, &(c, shift)) in chunks.iter().enumerate() {
            if n == 0 {
                self.inst(Opcode::MOVZXi, &[A::R(d), A::I(c), A::I(shift)]);
            } else {
                self.inst(Opcode::MOVKXi, &[A::R(d), A::R(d), A::I(c), A::I(shift)]);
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
        self.body[op].operands.get(i).copied().ok_or_else(|| Error(format!("{} needs operand {i}", self.body[op].name)))
    }

    fn result(&self, op: OpId) -> Result<ValueId, Error> {
        self.body[op].results.first().copied().ok_or_else(|| Error(format!("{} has no result", self.body[op].name)))
    }

    fn function(&mut self, f: OpId) -> Result<(), Error> {
        let body = self.body;
        let region = body[f].regions[0];
        let blocks: Vec<BlockId> = body[region].blocks.iter().copied().collect();
        if self.stencil.is_none() {
            self.prologue(&blocks)?;
        }
        for &block in &blocks {
            self.blocks.insert(block, self.asm.here());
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
        self.inst(Opcode::STPXpre, &[A::R(Reg::SP), A::R(Pool::FRAME), A::R(Reg::LR), A::R(Reg::SP), A::I(-RECORD_WORDS)]);
        self.copy(Pool::FRAME, Reg::SP);
        let mut left = self.frame;
        while left > 0 {
            let step = left.min(FRAME_STEP);
            self.inst(Opcode::SUBXri, &[A::R(Reg::SP), A::R(Reg::SP), A::I(step.into())]);
            left -= step;
        }
        for (r, at) in self.saved.clone() {
            self.store_slot(r, Mvt::I64, at);
        }
        if self.save_area != 0 {
            for (i, &r) in Reg::args(Mvt::I64).iter().enumerate() {
                self.store_slot(r, Mvt::I64, self.save_area + 8 * i as i32);
            }
            for (i, &r) in Reg::args(Mvt::F64).iter().enumerate() {
                self.store_slot(r, Mvt::F64, self.save_area + 64 + 16 * i as i32);
            }
        }
        let args: Vec<ValueId> = self.body[blocks[0]].args.iter().copied().collect();
        let abi = self.params.clone().unwrap_or_default();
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

    fn epilogue(&mut self) {
        for (r, at) in self.saved.clone() {
            self.load_slot(r, Mvt::I64, at);
        }
        self.copy(Reg::SP, Pool::FRAME);
        self.inst(Opcode::LDPXpost, &[A::R(Reg::SP), A::R(Pool::FRAME), A::R(Reg::LR), A::R(Reg::SP), A::I(RECORD_WORDS)]);
        self.inst(Opcode::RET, &[A::R(Reg::LR)]);
    }

    fn op(&mut self, op: OpId) -> Result<(), Error> {
        let body = self.body;
        if let Some(&r) = body[op].results.first()
            && self.frame_slot(r).is_some()
        {
            return Ok(());
        }
        let name: &str = &body[op].name;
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
            "llvm.mlir.zero" | "llvm.mlir.undef" | "llvm.mlir.poison" => {
                let r = self.result(op)?;
                self.materialize(Pool::TEMPS[0], 0);
                self.write_bits(r, Pool::TEMPS[0])
            }
            "llvm.add" | "llvm.sub" | "llvm.and" | "llvm.or" | "llvm.xor" | "llvm.mul" | "llvm.shl" | "llvm.lshr" | "llvm.ashr" | "llvm.sdiv" | "llvm.udiv" | "llvm.srem" | "llvm.urem" => self.int(op, name),
            "llvm.icmp" => self.icmp(op),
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
        let args: Vec<ValueId> = self.body[op].operands.iter().copied().collect();
        let Some(&first) = args.first() else { return Ok(false) };
        let r = self.result(op)?;
        let (vt, ret) = (self.mvt(first)?.legal(), self.mvt(r)?.legal());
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

    /// An integer result already zero-extended in `src`'s 64-bit register.
    fn write_bits(&mut self, v: ValueId, src: Reg) -> Result<(), Error> {
        match self.slot(v)? {
            Loc::Slot(d) => self.store_slot(src, Mvt::I64, d),
            Loc::Gpr(u) | Loc::Fpr(u) => self.copy(u, src),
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
        if from.is_float() != to.is_float() {
            return Err(Error(format!("{} from {from:?} to {to:?} is not supported", self.body[op].name)));
        }
        let unit = if from.is_float() { Pool::FTEMPS[0] } else { Pool::TEMPS[0] };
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
        }
    }

    fn load(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.result(op)?;
        let addr = self.operand(op, 0)?;
        let t = self.mvt(r)?;
        let (ui, ro, class) = Self::access(t, true);
        let class = class.unwrap_or(Class::GPR64);
        let dst = class.of(if t.is_float() { Pool::FTEMPS[0] } else { Pool::TEMPS[0] });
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
        let (d, i, s) = (Pool::TEMPS[0], Pool::TEMPS[1], Pool::TEMPS[2]);
        self.read_into(self.operand(op, 0)?, d)?;
        const DYNAMIC: i64 = i32::MIN as i64;
        if index == DYNAMIC {
            let iv = self.operand(op, 1)?;
            self.read_into(iv, i)?;
            self.sext(i, self.int_bits(iv)?);
            self.materialize(s, size.cast_unsigned());
            self.inst(Opcode::MADDXrrr, &[A::R(d), A::R(i), A::R(s), A::R(d)]);
        } else if index != 0 {
            self.materialize(s, (index * size).cast_unsigned());
            self.inst(Opcode::ADDXrs, &[A::R(d), A::R(d), A::R(s), A::I(0)]);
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
        let mut moves: Vec<(Loc, Loc)> = Vec::new();
        for (&v, &a) in values.iter().zip(&args) {
            let (src, dst) = (self.slot(v)?, self.slot(a)?);
            if src != dst {
                moves.push((dst, src));
            }
        }
        let t = Pool::TEMPS[0];
        while !moves.is_empty() {
            match moves.iter().position(|&(d, _)| !moves.iter().any(|&(_, s)| s == d)) {
                Some(i) => {
                    let (d, s) = moves.remove(i);
                    self.move_loc(d, s);
                }
                None => {
                    let (_, s) = moves[0];
                    self.move_loc(Loc::Gpr(t), s);
                    moves[0].1 = Loc::Gpr(t);
                }
            }
        }
        Ok(())
    }

    /// The 64 bits at `src` to `dst` (`x16` between two slots).
    fn move_loc(&mut self, dst: Loc, src: Loc) {
        let t = Pool::TEMPS[0];
        match (dst, src) {
            (Loc::Slot(d), Loc::Slot(s)) => {
                self.load_slot(t, Mvt::I64, s);
                self.store_slot(t, Mvt::I64, d);
            }
            (Loc::Slot(d), Loc::Gpr(r) | Loc::Fpr(r)) => self.store_slot(r, if r.is_fpr() { Mvt::F64 } else { Mvt::I64 }, d),
            (Loc::Gpr(r) | Loc::Fpr(r), Loc::Slot(s)) => self.load_slot(r, if r.is_fpr() { Mvt::F64 } else { Mvt::I64 }, s),
            (Loc::Gpr(d) | Loc::Fpr(d), Loc::Gpr(s) | Loc::Fpr(s)) => self.copy(d, s),
        }
    }

    fn jump_to(&mut self, to: BlockId) {
        let p = self.inst(Opcode::B, &[A::Rel]);
        self.fixups.push((p, to));
    }

    fn branch(&mut self, op: OpId) -> Result<(), Error> {
        let to = *self.body[op].successors.first().ok_or_else(|| Error("llvm.br without a successor".into()))?;
        let values: Vec<ValueId> = self.body[op].operands.iter().copied().collect();
        self.pass(&values, to)?;
        self.jump_to(to);
        Ok(())
    }

    fn cond_branch(&mut self, op: OpId) -> Result<(), Error> {
        let succ: Vec<BlockId> = self.body[op].successors.iter().copied().collect();
        let [t, f] = succ[..] else { return Err(Error("llvm.cond_br needs two successors".into())) };
        let sizes: Vec<usize> = match self.body[op].get("operandSegmentSizes") {
            Some(mlirformat::Attribute::DenseArray { values, .. }) => values.iter().map(|v| v.parse::<usize>().unwrap_or(0)).collect(),
            _ => alloc::vec![1, 0, 0],
        };
        let ops: Vec<ValueId> = self.body[op].operands.iter().copied().collect();
        let (nt, nf) = (sizes.get(1).copied().unwrap_or(0), sizes.get(2).copied().unwrap_or(0));
        let c = self.read(ops[0], Pool::TEMPS[2], Class::GPR32)?;
        if nt == 0 && nf == 0 {
            let p = self.inst(Opcode::CBNZW, &[A::R(c), A::Rel]);
            self.fixups.push((p, t));
            self.jump_to(f);
            return Ok(());
        }
        let to_false = self.inst(Opcode::CBZW, &[A::R(c), A::Rel]);
        self.pass(&ops[1..=nt], t)?;
        self.jump_to(t);
        let here = self.asm.here();
        self.asm.patch(to_false, here);
        self.pass(&ops[1 + nt..1 + nt + nf], f)?;
        self.jump_to(f);
        Ok(())
    }

    fn ret(&mut self, op: OpId) -> Result<(), Error> {
        if self.stencil.is_some() {
            if !self.body[op].operands.is_empty() {
                return Err(Error("a stencil returns nothing".into()));
            }
            let p = self.inst(Opcode::B, &[A::Rel]);
            self.stencil.as_mut().expect("a stencil").ends.push(p);
            return Ok(());
        }
        let (mut ints, mut floats) = (0usize, 0usize);
        for v in self.body[op].operands.iter().copied().collect::<Vec<_>>() {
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
        let ops: Vec<ValueId> = self.body[op].operands.iter().copied().collect();
        let (target, args) = match &callee {
            Some(_) => (None, &ops[..]),
            None => (Some(ops[0]), &ops[1..]),
        };
        let fixed = match self.body[op].get("legal.fixed") {
            Some(a) => usize::try_from(crate::Attrs::as_int(a)?).unwrap_or(0) - usize::from(target.is_some()),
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
        let sym = match self.body[op].get("global_name") {
            Some(a) => crate::Attrs::as_symbol(a)?.to_string(),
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
        let align = self.body[op].get("alignment").and_then(|a| crate::Attrs::as_int(a).ok()).unwrap_or(16).max(16);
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
        let sym = match self.body[op].get("global_name") {
            Some(a) => crate::Attrs::as_symbol(a)?.to_string(),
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
        let text = self.body[op].get_str("asm_string").unwrap_or("").to_string();
        let constraints = self.body[op].get_str("constraints").unwrap_or("").to_string();
        let ins: Vec<ValueId> = self.body[op].operands.iter().copied().collect();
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
