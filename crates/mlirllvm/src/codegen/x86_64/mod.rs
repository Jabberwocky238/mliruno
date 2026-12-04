//! x86-64 machine code from legalized functions ([`lir`](crate::codegen::lir)), selected as LLVM's fast instruction selector does:
//! the patterns of one node and their instructions are `isel.gen.rs` (`scripts/isel.py`, from
//! LLVM's `X86` TableGen); what `X86FastISel.cpp` writes by hand (memory, compares, branches,
//! calls, divisions, shifts by a register) is here, and the encoding is `encode.rs`.
//!
//! Every value lives in a 64-bit register or frame slot, an integer narrower than 64 bits
//! zero-extended; `stencil` functions are a JIT's stencils (`StencilEmit`).

mod dag;
mod encode;
#[path = "isel.gen.rs"]
#[allow(clippy::upper_case_acronyms, clippy::enum_variant_names, reason = "the names are LLVM's (opcodes, registers, classes), as its TableGen spells them")]
mod isel;

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::lir::{BlockId, Callee as Target, Function, InstId, Op, Val};
use super::machine::{Allocas, Callee, Constant, Fast, FastEmit, Func, Interval, Isd, Kinds, Ops, Template};
use super::{CodeModel, Emit, Hole, HoleKind, MachineCode, MachineReloc, Mvt, OptLevel, RelocKind, Stencil, StencilEmit};
use crate::ir::{BinOp, CastOp, Error, FPred, IPred, Type};
use encode::{Asm, Cc, Mem, X};
use isel::{Class, FAST, ImmPred, Opcode, Reg};

/// x86-64 code at an optimization level: `O0` is LLVM's fast selector, `O1` and up its
/// SelectionDAG patterns (the IR passes of a level are `OptLevel::pipeline`'s, run before).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct X86_64Emit {
    pub level: OptLevel,
    /// How far a callee may be: `Large` for a JIT, `Small` for an object file.
    pub code_model: CodeModel,
    /// Mach-O: a `thread_local`'s address through its TLV descriptor.
    pub darwin: bool,
}

impl Emit for X86_64Emit {

    fn emit<X: moremath::Executor + Sync>(&self, fs: &[Function], x: &X) -> Result<Vec<MachineCode>, Error> {
        Ops::codes(fs, x, &|f| code(f, self))
    }
}

impl X86_64Emit {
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

impl ImmPred {
    fn holds(self, v: i64) -> bool {
        match self {
            ImmPred::I64immSExt32 => i32::try_from(v).is_ok(),
        }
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

    fn int(t: Mvt) -> Class {
        match t {
            Mvt::I1 | Mvt::I8 => Class::GR8,
            Mvt::I16 => Class::GR16,
            Mvt::I32 => Class::GR32,
            _ => Class::GR64,
        }
    }
}

impl Opcode {
    /// Sample operands: registers of each class (a tied pair the same, high ones for REX),
    /// immediates as wide as the encoding takes, `[r13 + 0x40]`.
    fn sample(self) -> Vec<X> {
        let desc = self.desc();
        let mut out: Vec<X> = Vec::new();
        for (i, o) in desc.operands.iter().enumerate() {
            let tied = desc.tied.iter().find(|&&(a, _)| usize::from(a) == i).map(|&(_, b)| usize::from(b));
            out.push(match (tied, o.kind, o.class) {
                (Some(t), _, _) => out[t],
                (_, super::machine::OperandKind::Reg, Some(c)) => X::R(c.members()[(i + SAMPLE_REG) % c.members().len()]),
                (_, super::machine::OperandKind::Mem, _) => X::M(Mem::at(Reg::R13, SAMPLE_DISP)),
                (_, super::machine::OperandKind::PcRel, _) => X::Rel,
                (_, super::machine::OperandKind::Cond, _) => X::C(Cc::Ne),
                _ => X::I(match desc.encoding.map(|e| e.imm) {
                    Some(isel::ImmT::Imm8 | isel::ImmT::Imm8PCRel) => SAMPLE_IMMS[0],
                    Some(isel::ImmT::Imm16) => SAMPLE_IMMS[1],
                    Some(isel::ImmT::Imm64) => SAMPLE_IMMS[3],
                    _ => SAMPLE_IMMS[2],
                }),
            });
        }
        out
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Loc {
    Slot(i32),
    Gpr(Reg),
    Xmm(Reg),
}

struct Pool;

impl Pool {
    /// Values not live across a call.
    const SCRATCH: [Reg; 2] = [Reg::R10, Reg::R11];
    /// Callee-saved, for values live across calls (`CSR_64` without `rbp`, the frame).
    const SAVED: [Reg; 5] = [Reg::RBX, Reg::R12, Reg::R13, Reg::R14, Reg::R15];
    const XMM: [Reg; 8] = [Reg::XMM8, Reg::XMM9, Reg::XMM10, Reg::XMM11, Reg::XMM12, Reg::XMM13, Reg::XMM14, Reg::XMM15];
    /// What one op computes in (never allocated): the result and two more operands.
    const TEMPS: [Reg; 3] = [Reg::RAX, Reg::RCX, Reg::RDX];
    const FTEMPS: [Reg; 3] = [Reg::XMM0, Reg::XMM1, Reg::XMM2];
    /// Every register an op may compute in: the temporaries, the argument registers.
    const SCRATCHES: [Reg; 7] = [Reg::RAX, Reg::RCX, Reg::RDX, Reg::RSI, Reg::RDI, Reg::R8, Reg::R9];
    /// A stencil's context and frame registers.
    const CTX: Reg = Reg::R15;
    const FRAME: Reg = Reg::RBP;
}

/// Sample operands: the class member index past the first eight, a displacement, immediates of
/// one, two, four and eight bytes.
const SAMPLE_REG: usize = 9;
const SAMPLE_DISP: i32 = 0x40;
const SAMPLE_IMMS: [i64; 4] = [0x12, 0x1234, 0x1234_5678, 0x1234_5678_9abc_def0];

/// The page a frame larger than one is probed by.
const PAGE: i64 = 4096;
const SIGN64: u64 = 1 << 63;
const SIGN32: i64 = 1 << 31;

struct Lower<'b, 'a> {
    f: &'b Func<'a>,
    asm: Asm,
    slots: BTreeMap<Val, Loc>,
    saved: Vec<(Reg, i32)>,
    frame: i32,
    blocks: BTreeMap<BlockId, usize>,
    fixups: Vec<(usize, BlockId)>,
    relocs: Vec<MachineReloc>,
    /// How calls reach their callee.
    model: CodeModel,
    stencil: Option<Stenciled>,
    /// Each `alloca`'s frame offset.
    allocas: BTreeMap<Val, i32>,
    /// The SelectionDAG selection (`O1` and up).
    selected: Option<super::machine::Selected<Reg>>,
    /// Whether the function is variadic, and the bytes of the stack its fixed arguments take.
    variadic: bool,
    stack_in: i32,
    /// The register save area of a variadic function: `rdi`..`r9`, then `xmm0`..`xmm7`.
    save_area: i32,
    /// What the legalizer says of the parameters.
    params: Vec<super::lir::ArgAbi>,
    darwin: bool,
}

/// Where an argument goes: a register, or the stack (bytes past the outgoing area's start).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Reg(Reg),
    Stack(i32),
}

/// The pushed frame pointer and the return address: the caller's stack arguments start past them.
const RECORD: i32 = 16;
/// SysV's register save area: six integer registers, eight vector registers.
const SAVE_AREA: i32 = 6 * 8 + 8 * 16;

struct Stenciled {
    holes: Vec<Hole>,
    slots: BTreeMap<Val, String>,
    ends: Vec<usize>,
}

impl Stenciled {
    fn of(f: &Func<'_>) -> Option<Self> {
        Template::slots(f).map(|slots| Stenciled { holes: Vec::new(), slots, ends: Vec::new() })
    }
}

/// One function's code.
fn code(f: &Function, emit: &X86_64Emit) -> Result<MachineCode, Error> {
    let f = Func::new(f);
    let name = f.name.clone();
    let mut lower = Lower::new(&f, emit).map_err(|e| Error(format!("x86-64: @{name}: {}", e.0)))?;
    lower.function().map_err(|e| Error(format!("x86-64: @{name}: {}", e.0)))?;
    Ok(MachineCode { name, bytes: lower.asm.bytes, relocs: lower.relocs })
}

impl StencilEmit for X86_64Emit {
    fn stencils(&self, fs: &[Function]) -> Result<Vec<Stencil>, Error> {
        let mut out = Vec::new();
        for f in fs.iter().filter(|f| f.stencil) {
            let f = Func::new(f);
            let name = f.name.clone();
            let mut lower = Lower::new(&f, self).map_err(|e| Error(format!("x86-64: stencil @{name}: {}", e.0)))?;
            lower.function().map_err(|e| Error(format!("x86-64: stencil @{name}: {}", e.0)))?;
            let holes = lower.stencil.map(|st| st.holes).unwrap_or_default();
            out.push(Stencil { name, code: lower.asm.bytes, holes });
        }
        Ok(out)
    }
}

/// The condition codes of `X86::getX86SSEConditionCode`: whether the operands swap, the
/// condition, and a second one it is and-ed (`oeq`) or or-ed (`une`) with.
enum Both {
    One,
    And(Cc),
    Or(Cc),
}

impl<'b, 'a> Lower<'b, 'a> {
    fn new(f: &'b Func<'a>, emit: &X86_64Emit) -> Result<Self, Error> {
        let stencil = Stenciled::of(f);
        let selected = (emit.level != OptLevel::O0).then(|| super::machine::Selector::<dag::X86>::select(f, stencil.as_ref().map(|s| &s.slots)));
        let none = BTreeMap::new();
        let mut intervals = Interval::of(f, selected.as_ref().map_or(&none, |s| &s.folded))?;
        let mut fixed = BTreeMap::new();
        if let Some(st) = &stencil {
            let args = &f.blk(f.entry()).params;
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
        for (v, size, align) in Allocas::of(f) {
            if stencil.is_some() {
                return Err(Error("a stencil allocates no stack".into()));
            }
            let size = i32::try_from(size).map_err(|_| Error("an alloca larger than a frame".into()))?;
            let align = i32::try_from(align).unwrap_or(1);
            next = (next - size) & !(align - 1);
            allocas.insert(v, next);
        }
        let variadic = f.variadic;
        let mut save_area = 0;
        if variadic {
            next = (next - SAVE_AREA) & !15;
            save_area = next;
        }
        let frame = (-next + 15) & !15;
        Ok(Lower { f, asm: Asm::default(), slots, saved, frame, blocks: BTreeMap::new(), fixups: Vec::new(), relocs: Vec::new(), model: emit.code_model, stencil, allocas, selected, variadic, stack_in: 0, save_area, params: f.params.clone(), darwin: emit.darwin })
    }

    fn allocate(intervals: &[Interval], stencil: bool) -> (BTreeMap<Val, Loc>, Vec<Reg>) {
        let mut locs = BTreeMap::new();
        let mut active: Vec<(u32, Loc)> = Vec::new();
        let mut used: Vec<Reg> = Vec::new();
        for iv in intervals {
            active.retain(|&(hi, _)| hi >= iv.lo);
            let busy = |l: Loc| active.iter().any(|&(_, a)| a == l);
            let pick = if iv.float {
                if iv.across_call { None } else { Pool::XMM.iter().map(|&x| Loc::Xmm(x)).find(|&l| !busy(l)) }
            } else {
                let scratch = (!iv.across_call).then_some(Pool::SCRATCH.iter()).into_iter().flatten();
                scratch.chain(Pool::SAVED.iter()).filter(|&&r| !stencil || r != Pool::CTX).map(|&r| Loc::Gpr(r)).find(|&l| !busy(l))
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

    fn inst(&mut self, op: Opcode, ops: &[X]) -> encode::Placed {
        self.asm.inst(op, ops)
    }

    fn slot(&self, v: Val) -> Result<Loc, Error> {
        self.slots.get(&v).copied().ok_or_else(|| Error("a value defined outside the function".into()))
    }

    fn mvt(&self, v: Val) -> Result<Mvt, Error> {
        Mvt::try_from(self.f.ty(v))
    }

    fn mem(&self, d: i32) -> X {
        X::M(Mem::at(Pool::FRAME, d))
    }

    /// `v` in the register of `class` part of `temp`, or of the register it lives in.
    fn read(&mut self, v: Val, temp: Reg, class: Class) -> Result<Reg, Error> {
        let float = class.is_float();
        Ok(match self.slot(v)? {
            Loc::Gpr(u) if !float => class.of(u),
            Loc::Xmm(x) if float => x,
            Loc::Gpr(u) => {
                self.inst(Opcode::MOV64toSDrr, &[X::R(temp), X::R(u)]);
                temp
            }
            Loc::Xmm(x) => {
                self.inst(Opcode::MOVSDto64rr, &[X::R(temp), X::R(x)]);
                class.of(temp)
            }
            Loc::Slot(d) => {
                match (float, self.mvt(v)?) {
                    (true, Mvt::F32) => self.inst(Opcode::MOVSSrm, &[X::R(temp), self.mem(d)]),
                    (true, _) => self.inst(Opcode::MOVSDrm, &[X::R(temp), self.mem(d)]),
                    (false, _) => self.inst(Opcode::MOV64rm, &[X::R(temp.unit()), self.mem(d)]),
                };
                if float { temp } else { class.of(temp) }
            }
        })
    }

    /// `v` into exactly `unit` (a copy to a physical register before an instruction).
    fn read_into(&mut self, v: Val, unit: Reg) -> Result<(), Error> {
        let float = self.mvt(v)?.is_float();
        let class = if float { Class::FR64 } else { Class::GR64 };
        let temp = match (float, unit.is_xmm()) {
            (a, b) if a == b => unit,
            (true, _) => Pool::FTEMPS[1],
            (false, _) => Reg::RDX,
        };
        let r = self.read(v, temp, class)?;
        self.copy(unit, r);
        Ok(())
    }

    fn copy(&mut self, dst: Reg, src: Reg) {
        if dst.unit() == src.unit() {
            return;
        }
        match (dst.is_xmm(), src.is_xmm()) {
            (true, true) => self.inst(Opcode::MOVAPSrr, &[X::R(dst), X::R(src)]),
            (true, false) => self.inst(Opcode::MOV64toSDrr, &[X::R(dst), X::R(src.unit())]),
            (false, true) => self.inst(Opcode::MOVSDto64rr, &[X::R(dst.unit()), X::R(src)]),
            (false, false) => self.inst(Opcode::MOV64rr, &[X::R(dst.unit()), X::R(src.unit())]),
        };
    }

    /// The result `v` from `src` (an integer zero-extended past its width first).
    fn write(&mut self, v: Val, src: Reg) -> Result<(), Error> {
        let t = self.mvt(v)?;
        if !t.is_float() {
            // Cleared past the width where the value goes, never in a register another value has.
            let bits = self.int_bits(v)?;
            let at = match self.slot(v)? {
                Loc::Gpr(u) => u,
                _ if Pool::SCRATCHES.contains(&src.unit()) => src.unit(),
                _ => Reg::RAX,
            };
            self.copy(at, src);
            let r = self.zext(at, bits);
            return self.write_bits(v, r);
        }
        match self.slot(v)? {
            Loc::Slot(d) => {
                match t {
                    Mvt::F32 => self.inst(Opcode::MOVSSmr, &[self.mem(d), X::R(src)]),
                    Mvt::F64 => self.inst(Opcode::MOVSDmr, &[self.mem(d), X::R(src)]),
                    _ => self.inst(Opcode::MOV64mr, &[self.mem(d), X::R(src.unit())]),
                };
            }
            Loc::Gpr(u) => self.copy(u, src),
            Loc::Xmm(x) => self.copy(x, src),
        }
        Ok(())
    }

    /// `r`'s bits past `bits` cleared, in `r`'s 64-bit register.
    fn zext(&mut self, r: Reg, bits: u32) -> Reg {
        let u = r.unit();
        match bits {
            64 => {}
            32 => {
                let e = Class::GR32.of(u);
                self.inst(Opcode::MOV32rr, &[X::R(e), X::R(e)]);
            }
            16 => {
                self.inst(Opcode::MOVZX32rr16, &[X::R(Class::GR32.of(u)), X::R(Class::GR16.of(u))]);
            }
            8 => {
                self.inst(Opcode::MOVZX32rr8, &[X::R(Class::GR32.of(u)), X::R(Class::GR8.of(u))]);
            }
            n if n < 32 => {
                let e = Class::GR32.of(u);
                self.inst(Opcode::AND32ri, &[X::R(e), X::R(e), X::I((1i64 << n) - 1)]);
            }
            n => {
                self.inst(Opcode::SHL64ri, &[X::R(u), X::R(u), X::I(i64::from(64 - n))]);
                self.inst(Opcode::SHR64ri, &[X::R(u), X::R(u), X::I(i64::from(64 - n))]);
            }
        }
        u
    }

    /// The constant `v` is, if a constant defines it.
    fn constant_of(&self, v: Val) -> Option<i64> {
        let def = self.f.def_of(v)?;
        Constant::bits(self.f, def, Mvt::I64).map(|b| b.cast_signed())
    }

    fn epilogue(&mut self) {
        for &(r, at) in &self.saved.clone() {
            self.inst(Opcode::MOV64rm, &[X::R(r), self.mem(at)]);
        }
        self.inst(Opcode::MOV64rr, &[X::R(Reg::RSP), X::R(Pool::FRAME)]);
        self.inst(Opcode::POP64r, &[X::R(Pool::FRAME)]);
        self.inst(Opcode::RET64, &[X::I(0)]);
    }

    /// Touches the stack a page at a time down to the frame's end (`r11` walks, `rax` counts).
    fn probe_stack(&mut self) {
        let (r11, rax) = (X::R(Reg::R11), X::R(Reg::RAX));
        self.inst(Opcode::MOV64rr, &[r11, X::R(Reg::RSP)]);
        self.inst(Opcode::MOV32ri, &[X::R(Reg::EAX), X::I(self.frame.into())]);
        let again = self.asm.here();
        self.inst(Opcode::SUB64ri32, &[r11, r11, X::I(PAGE)]);
        self.inst(Opcode::MOV64mr, &[X::M(Mem::at(Reg::R11, 0)), rax]);
        self.inst(Opcode::SUB64ri32, &[rax, rax, X::I(PAGE)]);
        self.inst(Opcode::CMP64ri32, &[rax, X::I(PAGE)]);
        let back = self.inst(Opcode::JCC_1, &[X::Rel, X::C(Cc::Ae)]).imm.expect("a jump");
        self.asm.patch(back, 1, again);
        self.inst(Opcode::TEST64rr, &[rax, rax]);
        let done = self.inst(Opcode::JCC_1, &[X::Rel, X::C(Cc::E)]).imm.expect("a jump");
        self.inst(Opcode::SUB64rr, &[r11, r11, rax]);
        self.inst(Opcode::MOV64mr, &[X::M(Mem::at(Reg::R11, 0)), rax]);
        let here = self.asm.here();
        self.asm.patch(done, 1, here);
    }

    fn function(&mut self) -> Result<(), Error> {
        let f = self.f;
        let blocks: Vec<BlockId> = f.layout.clone();
        if self.stencil.is_some() {
            return self.stencil_body(&blocks);
        }
        self.inst(Opcode::PUSH64r, &[X::R(Pool::FRAME)]);
        self.inst(Opcode::MOV64rr, &[X::R(Pool::FRAME), X::R(Reg::RSP)]);
        if i64::from(self.frame) >= PAGE {
            self.probe_stack();
        }
        if self.frame > 0 {
            self.inst(Opcode::SUB64ri32, &[X::R(Reg::RSP), X::R(Reg::RSP), X::I(self.frame.into())]);
        }
        for &(r, at) in &self.saved.clone() {
            self.inst(Opcode::MOV64mr, &[self.mem(at), X::R(r)]);
        }
        if self.variadic {
            for (i, &r) in Reg::args(Mvt::I64).iter().enumerate() {
                self.inst(Opcode::MOV64mr, &[self.mem(self.save_area + 8 * i as i32), X::R(r)]);
            }
            for (i, &r) in Reg::args(Mvt::F64).iter().enumerate() {
                self.inst(Opcode::MOVSDmr, &[self.mem(self.save_area + 48 + 16 * i as i32), X::R(r)]);
            }
        }
        let args: Vec<Val> = f.blk(blocks[0]).params.clone();
        let params = self.params.clone();
        let (places, stack) = self.places(&args, &params)?;
        self.stack_in = stack;
        for (&arg, place) in args.iter().zip(places) {
            match place {
                Place::Reg(r) => self.write(arg, r)?,
                Place::Stack(off) => {
                    let float = self.mvt(arg)?.is_float();
                    let temp = if float { Pool::FTEMPS[0] } else { Reg::RAX };
                    self.inst(if float { Opcode::MOVSDrm } else { Opcode::MOV64rm }, &[X::R(temp), X::M(Mem::at(Pool::FRAME, RECORD + off))]);
                    self.write(arg, temp)?;
                }
            }
        }
        for &block in &blocks {
            self.blocks.insert(block, self.asm.here());
            for &op in f.insts_of(block) {
                self.op(op)?;
            }
        }
        for (at, block) in core::mem::take(&mut self.fixups) {
            let target = self.blocks[&block];
            self.asm.patch(at, 4, target);
        }
        Ok(())
    }

    fn stencil_body(&mut self, blocks: &[BlockId]) -> Result<(), Error> {
        let f = self.f;
        for &block in blocks {
            self.blocks.insert(block, self.asm.here());
            for &op in f.insts_of(block) {
                self.op(op)?;
            }
        }
        for (at, block) in core::mem::take(&mut self.fixups) {
            let target = self.blocks[&block];
            self.asm.patch(at, 4, target);
        }
        let mut ends = core::mem::take(&mut self.stencil.as_mut().expect("a stencil").ends);
        if let Some(last) = ends.iter().position(|&at| at + 4 == self.asm.here()) {
            let at = ends.swap_remove(last);
            self.asm.bytes.truncate(at - 1);
        }
        let end = self.asm.here();
        for at in ends {
            self.asm.patch(at, 4, end);
        }
        Ok(())
    }

    fn frame_slot(&self, v: Val) -> Option<String> {
        self.stencil.as_ref().and_then(|st| st.slots.get(&v).cloned())
    }

    fn hole(&mut self, at: usize, kind: HoleKind, name: String) {
        if let Some(st) = self.stencil.as_mut() {
            st.holes.push(Hole { at, kind, name });
        }
    }

    fn operand(&self, op: InstId, i: usize) -> Result<Val, Error> {
        Ops::operand(self.f, op, i)
    }

    fn result(&self, op: InstId) -> Result<Val, Error> {
        Ops::result(self.f, op)
    }

    fn op(&mut self, op: InstId) -> Result<(), Error> {
        let f = self.f;
        if let Some(r) = f.result(op)
            && self.frame_slot(r).is_some()
        {
            return Ok(());
        }
        if self.selected.as_ref().is_some_and(|s| s.folded.contains_key(&op)) {
            return Ok(());
        }
        if let Some(m) = self.selected.as_mut().and_then(|s| s.roots.remove(&op)) {
            return self.emit_match(op, &m);
        }
        if let Some(node) = Isd::of(f.op(op))
            && self.fast(op, node)?
        {
            return Ok(());
        }
        match f.op(op) {
            Op::Int(_) | Op::Float(_) => self.constant(op),
            Op::Zero | Op::Undef => {
                let r = self.result(op)?;
                self.inst(Opcode::XOR32rr, &[X::R(Reg::EAX), X::R(Reg::EAX), X::R(Reg::EAX)]);
                self.write_bits(r, Reg::RAX)
            }
            &Op::Bin(b @ (BinOp::Shl | BinOp::LShr | BinOp::AShr), _) => self.shift(op, b),
            &Op::Bin(b @ (BinOp::SDiv | BinOp::UDiv | BinOp::SRem | BinOp::URem), _) => self.divide(op, b),
            Op::ICmp(_) => self.icmp(op),
            Op::FCmp(_) => self.fcmp(op),
            Op::FNeg => self.fneg(op),
            Op::Select => self.select(op),
            &Op::Cast(c @ (CastOp::ZExt | CastOp::SExt | CastOp::Trunc | CastOp::PtrToInt | CastOp::IntToPtr | CastOp::BitCast | CastOp::AddrSpaceCast)) => self.int_cast(op, c == CastOp::SExt),
            &Op::Cast(c @ (CastOp::SIToFP | CastOp::UIToFP)) => self.int_to_float(op, c == CastOp::SIToFP),
            &Op::Cast(c @ (CastOp::FPToSI | CastOp::FPToUI)) => self.float_to_int(op, c == CastOp::FPToUI),
            Op::Load { .. } => self.load(op),
            Op::Store { .. } => self.store(op),
            Op::Gep(_) => self.gep(op),
            Op::Alloca { .. } => self.alloca(op),
            Op::Call { .. } => self.call(op),
            Op::Addr(sym) => self.addressof(op, sym.clone()),
            Op::TlsAddr(sym) => self.tls_address(op, sym.clone()),
            Op::StackRestore => {
                self.read_into(self.operand(op, 0)?, Reg::RAX)?;
                self.inst(Opcode::MOV64rr, &[X::R(Reg::RSP), X::R(Reg::RAX)]);
                Ok(())
            }
            Op::Fence(_) => {
                self.asm.bytes.extend_from_slice(&[0x0f, 0xae, 0xf0]); // mfence
                Ok(())
            }
            Op::VaStart => self.va_start(op),
            Op::InlineAsm(a) => self.inline_asm(op, a),
            &Op::Cast(c @ (CastOp::FPExt | CastOp::FPTrunc)) => {
                let r = self.result(op)?;
                let ext = c == CastOp::FPExt;
                let x = self.read(self.operand(op, 0)?, Pool::FTEMPS[1], if ext { Class::FR32 } else { Class::FR64 })?;
                self.inst(if ext { Opcode::CVTSS2SDrr } else { Opcode::CVTSD2SSrr }, &[X::R(Pool::FTEMPS[0]), X::R(x)]);
                self.write(r, Pool::FTEMPS[0])
            }
            Op::StackSave => {
                let r = self.result(op)?;
                self.write(r, Reg::RSP)
            }
            Op::Br(_) => self.branch(op),
            Op::CondBr { .. } => self.cond_branch(op),
            Op::Ret => self.ret(op),
            Op::Unreachable => {
                if self.stencil.is_none() {
                    self.inst(Opcode::TRAP, &[]);
                }
                Ok(())
            }
            other => Err(Error(format!("{other:?} is not supported"))),
        }
    }

    /// A node a pattern of the fast selector takes: `false` if none does.
    fn fast(&mut self, op: InstId, node: Isd) -> Result<bool, Error> {
        let args: Vec<Val> = self.f.args(op).to_vec();
        let Some(&first) = args.first() else { return Ok(false) };
        let r = self.result(op)?;
        let (vt, ret) = (self.mvt(first)?.legal(), self.mvt(r)?.legal());
        if Self::signed(node) && (!self.exact(first)? || !self.exact(r)?) {
            return Ok(false);
        }
        let imm = if args.len() == 2 { self.constant_of(args[1]) } else { None };
        let kinds = match args.len() {
            1 => Kinds::R,
            2 => Kinds::Rr,
            _ => Kinds::Rrr,
        };
        let pick = imm.and_then(|i| Fast::find(FAST, node, vt, ret, Kinds::Ri, Some(i), ImmPred::holds).map(|f| (f, Some(i))));
        let Some((f, imm)) = pick.or_else(|| Fast::find(FAST, node, vt, ret, kinds, None, ImmPred::holds).map(|f| (f, None))) else {
            return Ok(false);
        };
        let mut taken: Vec<Reg> = Vec::new();
        for &(k, phys) in f.copies {
            self.read_into(args[usize::from(k)], phys.unit())?;
            taken.push(phys.unit());
        }
        let (opcode, class) = match f.emit {
            FastEmit::Inst(o, c) => (o, c),
            FastEmit::Extract(_) => {
                self.read_into(first, Reg::RAX)?;
                self.write(r, Reg::RAX)?;
                return Ok(true);
            }
        };
        let desc = opcode.desc();
        let dst_unit = if class.is_float() { Pool::FTEMPS[0] } else { Pool::TEMPS[0] };
        let tied = desc.tied.contains(&(1, 0));
        let mut temps = Pool::TEMPS.iter().chain(&Pool::FTEMPS).copied().filter(|t| !taken.contains(t) && *t != dst_unit).collect::<Vec<_>>();
        let mut ops: Vec<X> = Vec::new();
        let outs = usize::from(desc.outs);
        if outs == 1 {
            ops.push(X::R(class.of(dst_unit)));
        }
        for (n, &a) in f.args.iter().enumerate() {
            let at = outs + n;
            let o = desc.operands[at];
            if o.kind != super::machine::OperandKind::Reg {
                ops.push(X::I(imm.unwrap_or(0)));
                continue;
            }
            let c = o.class.unwrap_or(class);
            let v = args[usize::from(a)];
            if tied && at == 1 {
                self.read_into(v, dst_unit)?;
                ops.push(X::R(c.of(dst_unit)));
                continue;
            }
            let kind_float = c.is_float();
            let pos = temps.iter().position(|t| t.is_xmm() == kind_float).ok_or_else(|| Error("out of temporaries".into()))?;
            let t = temps.remove(pos);
            let reg = self.read(v, t, c)?;
            ops.push(X::R(reg));
        }
        self.inst(opcode, &ops);
        let out = if outs == 1 { class.of(dst_unit) } else { *desc.defs.first().ok_or_else(|| Error(format!("{} has no result", opcode.name())))? };
        self.write(r, out)?;
        Ok(true)
    }

    /// Nodes that read the sign bit: an `i1` or `i7` is not the `i8` it is selected as.
    fn signed(node: Isd) -> bool {
        matches!(node, Isd::SignExtend | Isd::Sra | Isd::Sdiv | Isd::SintToFp)
    }

    fn exact(&self, v: Val) -> Result<bool, Error> {
        let t = self.mvt(v)?;
        Ok(t.is_float() || self.int_bits(v)? == t.bits())
    }

    fn constant(&mut self, op: InstId) -> Result<(), Error> {
        let r = self.result(op)?;
        let t = self.mvt(r)?;
        let bits = Constant::bits(self.f, op, t).ok_or_else(|| Error("not a constant".into()))?;
        self.materialize(bits);
        if t.is_float() {
            let x = Pool::FTEMPS[0];
            self.copy(x, Reg::RAX);
            self.write(r, x)
        } else {
            self.write_bits(r, Reg::RAX)
        }
    }

    /// `rax = bits`, as short as `X86FastISel::fastMaterializeConstant` writes it.
    fn materialize(&mut self, bits: u64) {
        if bits == 0 {
            self.inst(Opcode::XOR32rr, &[X::R(Reg::EAX), X::R(Reg::EAX), X::R(Reg::EAX)]);
        } else if let Ok(v) = u32::try_from(bits) {
            self.inst(Opcode::MOV32ri, &[X::R(Reg::EAX), X::I(v.into())]);
        } else {
            self.inst(Opcode::MOV64ri, &[X::R(Reg::RAX), X::I(bits.cast_signed())]);
        }
    }

    /// An integer result already zero-extended in `src`'s 64-bit register.
    fn write_bits(&mut self, v: Val, src: Reg) -> Result<(), Error> {
        match self.slot(v)? {
            Loc::Slot(d) => {
                self.inst(Opcode::MOV64mr, &[self.mem(d), X::R(src.unit())]);
            }
            Loc::Gpr(u) | Loc::Xmm(u) => self.copy(u, src),
        }
        Ok(())
    }

    /// `X86FastISel::X86SelectShift`: the amount in `cl`.
    fn shift(&mut self, op: InstId, name: BinOp) -> Result<(), Error> {
        let r = self.result(op)?;
        let t = self.mvt(r)?.legal();
        let opcode = match (name, t) {
            (BinOp::Shl, Mvt::I8) => Opcode::SHL8rCL,
            (BinOp::Shl, Mvt::I16) => Opcode::SHL16rCL,
            (BinOp::Shl, Mvt::I32) => Opcode::SHL32rCL,
            (BinOp::Shl, _) => Opcode::SHL64rCL,
            (BinOp::LShr, Mvt::I8) => Opcode::SHR8rCL,
            (BinOp::LShr, Mvt::I16) => Opcode::SHR16rCL,
            (BinOp::LShr, Mvt::I32) => Opcode::SHR32rCL,
            (BinOp::LShr, _) => Opcode::SHR64rCL,
            (_, Mvt::I8) => Opcode::SAR8rCL,
            (_, Mvt::I16) => Opcode::SAR16rCL,
            (_, Mvt::I32) => Opcode::SAR32rCL,
            _ => Opcode::SAR64rCL,
        };
        let class = Class::int(t);
        self.read_into(self.operand(op, 1)?, Reg::RCX)?;
        self.read_into(self.operand(op, 0)?, Reg::RAX)?;
        let a = class.of(Reg::RAX);
        self.inst(opcode, &[X::R(a), X::R(a)]);
        self.write(r, a)
    }

    /// `X86FastISel::X86SelectDivRem`: `cdq` / `cqo` + `idiv`, or zeroed `edx` + `div`, on
    /// operands widened to 32 bits below that.
    fn divide(&mut self, op: InstId, name: BinOp) -> Result<(), Error> {
        let r = self.result(op)?;
        let t = self.mvt(r)?.legal();
        let signed = matches!(name, BinOp::SDiv | BinOp::SRem);
        let wide = t == Mvt::I64;
        let (a, b) = (self.operand(op, 0)?, self.operand(op, 1)?);
        self.read_into(b, Reg::RCX)?;
        self.read_into(a, Reg::RAX)?;
        if !wide && signed && t != Mvt::I32 {
            for u in [Reg::RAX, Reg::RCX] {
                let (e, n) = (Class::GR32.of(u), Class::int(t).of(u));
                let ext = if t == Mvt::I16 { Opcode::MOVSX32rr16 } else { Opcode::MOVSX32rr8 };
                self.inst(ext, &[X::R(e), X::R(n)]);
            }
        }
        let (src, div) = match (wide, signed) {
            (true, true) => (Reg::RCX, Opcode::IDIV64r),
            (true, false) => (Reg::RCX, Opcode::DIV64r),
            (false, true) => (Reg::ECX, Opcode::IDIV32r),
            (false, false) => (Reg::ECX, Opcode::DIV32r),
        };
        match (wide, signed) {
            (true, true) => self.inst(Opcode::CQO, &[]),
            (false, true) => self.inst(Opcode::CDQ, &[]),
            _ => self.inst(Opcode::XOR32rr, &[X::R(Reg::EDX), X::R(Reg::EDX), X::R(Reg::EDX)]),
        };
        self.inst(div, &[X::R(src)]);
        let out = if matches!(name, BinOp::SRem | BinOp::URem) { Reg::RDX } else { Reg::RAX };
        self.write(r, out)
    }

    fn icmp_cc(p: IPred) -> Cc {
        match p {
            IPred::Eq => Cc::E,
            IPred::Ne => Cc::Ne,
            IPred::Slt => Cc::L,
            IPred::Sle => Cc::Le,
            IPred::Sgt => Cc::G,
            IPred::Sge => Cc::Ge,
            IPred::Ult => Cc::B,
            IPred::Ule => Cc::Be,
            IPred::Ugt => Cc::A,
            IPred::Uge => Cc::Ae,
        }
    }

    /// `X86FastISel::X86SelectCmp`: `cmp` and `setcc` into `al`, zero-extended.
    fn icmp(&mut self, op: InstId) -> Result<(), Error> {
        let r = self.result(op)?;
        let Op::ICmp(p) = *self.f.op(op) else { return Err(Error("not an icmp".into())) };
        let cc = Self::icmp_cc(p);
        let (a, b) = (self.operand(op, 0)?, self.operand(op, 1)?);
        let t = self.mvt(a)?.legal();
        let class = Class::int(t);
        let cmp = match t {
            Mvt::I8 => Opcode::CMP8rr,
            Mvt::I16 => Opcode::CMP16rr,
            Mvt::I32 => Opcode::CMP32rr,
            _ => Opcode::CMP64rr,
        };
        let x = self.read(a, Reg::RCX, class)?;
        let y = self.read(b, Reg::RDX, class)?;
        self.inst(cmp, &[X::R(x), X::R(y)]);
        self.inst(Opcode::SETCCr, &[X::R(Reg::AL), X::C(cc)]);
        self.write(r, Reg::AL)
    }

    fn fcmp(&mut self, op: InstId) -> Result<(), Error> {
        let r = self.result(op)?;
        let Op::FCmp(pred) = *self.f.op(op) else { return Err(Error("not an fcmp".into())) };
        let (a, b) = (self.operand(op, 0)?, self.operand(op, 1)?);
        let (swap, cc, both) = match pred {
            FPred::False | FPred::True => {
                self.materialize(u64::from(pred == FPred::True));
                return self.write_bits(r, Reg::RAX);
            }
            FPred::Oeq => (false, Cc::E, Both::And(Cc::Np)),
            FPred::Une => (false, Cc::Ne, Both::Or(Cc::P)),
            FPred::Ogt => (false, Cc::A, Both::One),
            FPred::Oge => (false, Cc::Ae, Both::One),
            FPred::Olt => (true, Cc::A, Both::One),
            FPred::Ole => (true, Cc::Ae, Both::One),
            FPred::Ugt => (true, Cc::B, Both::One),
            FPred::Uge => (true, Cc::Be, Both::One),
            FPred::Ult => (false, Cc::B, Both::One),
            FPred::Ule => (false, Cc::Be, Both::One),
            FPred::One => (false, Cc::Ne, Both::One),
            FPred::Ueq => (false, Cc::E, Both::One),
            FPred::Ord => (false, Cc::Np, Both::One),
            FPred::Uno => (false, Cc::P, Both::One),
        };
        let (x, y) = if swap { (b, a) } else { (a, b) };
        let t = self.mvt(x)?;
        let class = if t == Mvt::F32 { Class::FR32 } else { Class::FR64 };
        let xr = self.read(x, Pool::FTEMPS[0], class)?;
        let yr = self.read(y, Pool::FTEMPS[1], class)?;
        self.inst(if t == Mvt::F32 { Opcode::UCOMISSrr } else { Opcode::UCOMISDrr }, &[X::R(xr), X::R(yr)]);
        self.inst(Opcode::SETCCr, &[X::R(Reg::AL), X::C(cc)]);
        match both {
            Both::One => {}
            Both::And(c2) | Both::Or(c2) => {
                self.inst(Opcode::SETCCr, &[X::R(Reg::CL), X::C(c2)]);
                let combine = if matches!(both, Both::And(_)) { Opcode::AND8rr } else { Opcode::OR8rr };
                self.inst(combine, &[X::R(Reg::AL), X::R(Reg::AL), X::R(Reg::CL)]);
            }
        }
        self.write(r, Reg::AL)
    }

    fn fneg(&mut self, op: InstId) -> Result<(), Error> {
        let r = self.result(op)?;
        let a = self.operand(op, 0)?;
        let t = self.mvt(a)?;
        if t == Mvt::F32 {
            let x = self.read(a, Pool::FTEMPS[0], Class::FR32)?;
            self.inst(Opcode::MOVSS2DIrr, &[X::R(Reg::EAX), X::R(x)]);
            self.inst(Opcode::XOR32ri, &[X::R(Reg::EAX), X::R(Reg::EAX), X::I(SIGN32)]);
            self.inst(Opcode::MOVDI2SSrr, &[X::R(Pool::FTEMPS[0]), X::R(Reg::EAX)]);
        } else {
            self.read_into(a, Reg::RAX)?;
            self.inst(Opcode::MOV64ri, &[X::R(Reg::RCX), X::I(SIGN64.cast_signed())]);
            self.inst(Opcode::XOR64rr, &[X::R(Reg::RAX), X::R(Reg::RAX), X::R(Reg::RCX)]);
            self.copy(Pool::FTEMPS[0], Reg::RAX);
        }
        self.write(r, Pool::FTEMPS[0])
    }

    /// `X86FastISel::X86FastEmitCMoveSelect`: `test` the condition, `cmovne` the true value over
    /// the false one (a float through its bits).
    fn select(&mut self, op: InstId) -> Result<(), Error> {
        let r = self.result(op)?;
        let (c, t, f) = (self.operand(op, 0)?, self.operand(op, 1)?, self.operand(op, 2)?);
        let ty = self.mvt(r)?;
        let wide = ty.bits() > 32;
        let class = if wide { Class::GR64 } else { Class::GR32 };
        let cond = self.read(c, Reg::RDX, Class::GR8)?;
        self.inst(Opcode::TEST8rr, &[X::R(cond), X::R(cond)]);
        self.read_into(f, Reg::RAX)?;
        self.read_into(t, Reg::RCX)?;
        let (a, b) = (class.of(Reg::RAX), class.of(Reg::RCX));
        self.inst(if wide { Opcode::CMOV64rr } else { Opcode::CMOV32rr }, &[X::R(a), X::R(a), X::R(b), X::C(Cc::Ne)]);
        if ty.is_float() {
            self.copy(Pool::FTEMPS[0], Reg::RAX);
            return self.write(r, Pool::FTEMPS[0]);
        }
        self.write(r, a)
    }

    /// Integer casts the patterns leave: extensions by shifts, copies of the 64-bit register.
    fn int_cast(&mut self, op: InstId, signed: bool) -> Result<(), Error> {
        let r = self.result(op)?;
        let a = self.operand(op, 0)?;
        let (from, to) = (self.mvt(a)?, self.mvt(r)?);
        if from.is_float() != to.is_float() {
            return Err(Error(format!("{:?} from {from:?} to {to:?} is not supported", self.f.op(op))));
        }
        let unit = if from.is_float() { Pool::FTEMPS[0] } else { Reg::RAX };
        self.read_into(a, unit)?;
        if signed {
            let n = i64::from(64 - self.int_bits(a)?);
            self.inst(Opcode::SHL64ri, &[X::R(Reg::RAX), X::R(Reg::RAX), X::I(n)]);
            self.inst(Opcode::SAR64ri, &[X::R(Reg::RAX), X::R(Reg::RAX), X::I(n)]);
        }
        self.write(r, unit)
    }

    fn int_bits(&self, v: Val) -> Result<u32, Error> {
        match self.f.ty(v) {
            Type::Int(width) => Ok(*width),
            _ => Ok(64),
        }
    }

    /// From the integers the patterns do not take: narrower ones widened to 32 bits, unsigned
    /// 32-bit ones as the 64-bit integer they are.
    fn int_to_float(&mut self, op: InstId, signed: bool) -> Result<(), Error> {
        let r = self.result(op)?;
        let a = self.operand(op, 0)?;
        let to = self.mvt(r)?;
        let bits = self.int_bits(a)?;
        self.read_into(a, Reg::RAX)?;
        if !signed && bits == 64 {
            // the top bit set: half of it (the low bit kept, for the rounding), doubled
            let x = Pool::FTEMPS[0];
            let (cvt, add, class) = if to == Mvt::F32 { (Opcode::CVTSI642SSrr, Opcode::ADDSSrr, Class::FR32) } else { (Opcode::CVTSI642SDrr, Opcode::ADDSDrr, Class::FR64) };
            let x = class.of(x);
            self.inst(Opcode::TEST64rr, &[X::R(Reg::RAX), X::R(Reg::RAX)]);
            let neg = self.inst(Opcode::JCC_1, &[X::Rel, X::C(Cc::S)]).imm.expect("a jump");
            self.inst(cvt, &[X::R(x), X::R(Reg::RAX)]);
            let done = self.inst(Opcode::JMP_1, &[X::Rel]).imm.expect("a jump");
            let here = self.asm.here();
            self.asm.patch(neg, 1, here);
            self.inst(Opcode::MOV64rr, &[X::R(Reg::RCX), X::R(Reg::RAX)]);
            self.inst(Opcode::SHR64ri, &[X::R(Reg::RCX), X::R(Reg::RCX), X::I(1)]);
            self.inst(Opcode::AND32ri, &[X::R(Reg::EAX), X::R(Reg::EAX), X::I(1)]);
            self.inst(Opcode::OR64rr, &[X::R(Reg::RCX), X::R(Reg::RCX), X::R(Reg::RAX)]);
            self.inst(cvt, &[X::R(x), X::R(Reg::RCX)]);
            self.inst(add, &[X::R(x), X::R(x), X::R(x)]);
            let here = self.asm.here();
            self.asm.patch(done, 1, here);
            return self.write(r, x);
        }
        if signed && bits < 64 {
            let n = i64::from(64 - bits);
            self.inst(Opcode::SHL64ri, &[X::R(Reg::RAX), X::R(Reg::RAX), X::I(n)]);
            self.inst(Opcode::SAR64ri, &[X::R(Reg::RAX), X::R(Reg::RAX), X::I(n)]);
        }
        let x = Pool::FTEMPS[0];
        let opcode = if to == Mvt::F32 { Opcode::CVTSI642SSrr } else { Opcode::CVTSI642SDrr };
        let class = if to == Mvt::F32 { Class::FR32 } else { Class::FR64 };
        self.inst(opcode, &[X::R(class.of(x)), X::R(Reg::RAX)]);
        self.write(r, x)
    }

    /// To the integers the patterns do not give: through the 64-bit conversion.
    fn float_to_int(&mut self, op: InstId, unsigned: bool) -> Result<(), Error> {
        let r = self.result(op)?;
        let a = self.operand(op, 0)?;
        let from = self.mvt(a)?;
        let class = if from == Mvt::F32 { Class::FR32 } else { Class::FR64 };
        if self.int_bits(r)? == 64 && unsigned {
            // 2^63 and up: converted less 2^63, the top bit set again
            let f32 = from == Mvt::F32;
            let (x, c) = (class.of(Pool::FTEMPS[0]), class.of(Pool::FTEMPS[1]));
            self.read_into(a, Pool::FTEMPS[0])?;
            if f32 {
                self.inst(Opcode::MOV32ri, &[X::R(Reg::ECX), X::I(0x5f00_0000)]);
                self.inst(Opcode::MOVDI2SSrr, &[X::R(c), X::R(Reg::ECX)]);
            } else {
                self.inst(Opcode::MOV64ri, &[X::R(Reg::RCX), X::I(0x43e0_0000_0000_0000)]);
                self.copy(Pool::FTEMPS[1], Reg::RCX);
            }
            let (ucom, sub, cvt) = if f32 { (Opcode::UCOMISSrr, Opcode::SUBSSrr, Opcode::CVTTSS2SI64rr) } else { (Opcode::UCOMISDrr, Opcode::SUBSDrr, Opcode::CVTTSD2SI64rr) };
            self.inst(ucom, &[X::R(x), X::R(c)]);
            let big = self.inst(Opcode::JCC_1, &[X::Rel, X::C(Cc::Ae)]).imm.expect("a jump");
            self.inst(cvt, &[X::R(Reg::RAX), X::R(x)]);
            let done = self.inst(Opcode::JMP_1, &[X::Rel]).imm.expect("a jump");
            let here = self.asm.here();
            self.asm.patch(big, 1, here);
            self.inst(sub, &[X::R(x), X::R(x), X::R(c)]);
            self.inst(cvt, &[X::R(Reg::RAX), X::R(x)]);
            self.inst(Opcode::MOV64ri, &[X::R(Reg::RCX), X::I(SIGN64.cast_signed())]);
            self.inst(Opcode::XOR64rr, &[X::R(Reg::RAX), X::R(Reg::RAX), X::R(Reg::RCX)]);
            let here = self.asm.here();
            self.asm.patch(done, 1, here);
            return self.write(r, Reg::RAX);
        }
        let x = self.read(a, Pool::FTEMPS[0], class)?;
        let opcode = if from == Mvt::F32 { Opcode::CVTTSS2SI64rr } else { Opcode::CVTTSD2SI64rr };
        self.inst(opcode, &[X::R(Reg::RAX), X::R(x)]);
        self.write(r, Reg::RAX)
    }

    fn address(&mut self, addr: Val) -> Result<(Mem, Option<String>), Error> {
        Ok(match self.frame_slot(addr) {
            Some(name) => (Mem::wide(Pool::FRAME, 0), Some(name)),
            None => {
                let p = self.read(addr, Reg::RCX, Class::GR64)?;
                (Mem::at(p, 0), None)
            }
        })
    }

    /// `X86FastISel::X86FastEmitLoad`: an integer zero-extended to 32 bits or more.
    fn load(&mut self, op: InstId) -> Result<(), Error> {
        let r = self.result(op)?;
        let (m, hole) = self.address(self.operand(op, 0)?)?;
        let t = self.mvt(r)?;
        let (opcode, dst) = match t {
            Mvt::I1 | Mvt::I8 => (Opcode::MOVZX32rm8, Reg::EAX),
            Mvt::I16 => (Opcode::MOVZX32rm16, Reg::EAX),
            Mvt::I32 => (Opcode::MOV32rm, Reg::EAX),
            Mvt::I64 => (Opcode::MOV64rm, Reg::RAX),
            Mvt::F32 => (Opcode::MOVSSrm, Pool::FTEMPS[0]),
            Mvt::F64 => (Opcode::MOVSDrm, Pool::FTEMPS[0]),
            t => return Err(Error(alloc::format!("{t:?} values are not supported"))),
        };
        let placed = self.inst(opcode, &[X::R(dst), X::M(m)]);
        if let (Some(name), Some(at)) = (hole, placed.disp) {
            self.hole(at, HoleKind::Disp32, name);
        }
        self.write(r, dst)
    }

    /// `X86FastISel::X86FastEmitStore`.
    fn store(&mut self, op: InstId) -> Result<(), Error> {
        let (v, p) = (self.operand(op, 0)?, self.operand(op, 1)?);
        let t = self.mvt(v)?;
        let src = match t {
            Mvt::F32 => self.read(v, Pool::FTEMPS[0], Class::FR32)?,
            Mvt::F64 => self.read(v, Pool::FTEMPS[0], Class::FR64)?,
            t => self.read(v, Reg::RAX, Class::int(t))?,
        };
        let (m, hole) = self.address(p)?;
        let opcode = match t {
            Mvt::I1 | Mvt::I8 => Opcode::MOV8mr,
            Mvt::I16 => Opcode::MOV16mr,
            Mvt::I32 => Opcode::MOV32mr,
            Mvt::I64 => Opcode::MOV64mr,
            Mvt::F32 => Opcode::MOVSSmr,
            Mvt::F64 => Opcode::MOVSDmr,
            t => return Err(Error(alloc::format!("{t:?} values are not supported"))),
        };
        let placed = self.inst(opcode, &[X::M(m), X::R(src)]);
        if let (Some(name), Some(at)) = (hole, placed.disp) {
            self.hole(at, HoleKind::Disp32, name);
        }
        Ok(())
    }

    /// The address of the frame area the alloca has.
    fn alloca(&mut self, op: InstId) -> Result<(), Error> {
        let r = self.result(op)?;
        let Some(&at) = self.allocas.get(&r) else { return self.dynamic_alloca(op) };
        self.inst(Opcode::LEA64r, &[X::R(Reg::RAX), self.mem(at)]);
        self.write(r, Reg::RAX)
    }

    /// A pointer plus constant bytes, or plus a byte offset.
    fn gep(&mut self, op: InstId) -> Result<(), Error> {
        let r = self.result(op)?;
        let Op::Gep(off) = *self.f.op(op) else { return Err(Error("not a getelementptr".into())) };
        self.read_into(self.operand(op, 0)?, Reg::RAX)?;
        match off {
            None => {
                self.read_into(self.operand(op, 1)?, Reg::RCX)?;
                self.inst(Opcode::ADD64rr, &[X::R(Reg::RAX), X::R(Reg::RAX), X::R(Reg::RCX)]);
            }
            Some(0) => {}
            Some(off) => match i32::try_from(off) {
                Ok(off) => {
                    self.inst(Opcode::ADD64ri32, &[X::R(Reg::RAX), X::R(Reg::RAX), X::I(off.into())]);
                }
                Err(_) => {
                    self.inst(Opcode::MOV64ri, &[X::R(Reg::RCX), X::I(off)]);
                    self.inst(Opcode::ADD64rr, &[X::R(Reg::RAX), X::R(Reg::RAX), X::R(Reg::RCX)]);
                }
            },
        }
        self.write(r, Reg::RAX)
    }

    /// `X86FastISel::fastLowerCall` for the C convention, through `rax`.
    fn call(&mut self, op: InstId) -> Result<(), Error> {
        let Some(callee) = Template::callee(self.f, op).map(String::from) else { return self.call_args(op, None) };
        if self.stencil.is_some() {
            match Callee::from(callee.as_str()) {
                Callee::Slot(_) => return Ok(()),
                Callee::Jump(_) => {
                    let at = self.inst(Opcode::JMP_4, &[X::Rel]).imm.expect("a jump");
                    self.hole(at, HoleKind::Rel32, callee);
                    return Ok(());
                }
                Callee::Hole(_) => {
                    let r = self.result(op)?;
                    let at = self.inst(Opcode::MOV64ri, &[X::R(Reg::RAX), X::I(0)]).imm.expect("an immediate");
                    self.hole(at, HoleKind::Abs64, callee);
                    return self.write_bits(r, Reg::RAX);
                }
                Callee::Runtime(_) => {}
            }
        }
        self.call_args(op, Some(callee))
    }

    fn pass(&mut self, values: &[Val], to: BlockId) -> Result<(), Error> {
        let args: Vec<Val> = self.f.blk(to).params.clone();
        if self.stencil.is_some() && !values.is_empty() {
            return Err(Error("a stencil passes no block arguments".into()));
        }
        if args.len() != values.len() {
            return Err(Error("a jump with the wrong number of block arguments".into()));
        }
        // A parallel copy: each move once nothing still reads its destination; a cycle is
        // broken through `rax`.
        let mut moves: Vec<(Loc, Loc)> = Vec::new();
        for (&v, &a) in values.iter().zip(&args) {
            let (src, dst) = (self.slot(v)?, self.slot(a)?);
            if src != dst {
                moves.push((dst, src));
            }
        }
        while !moves.is_empty() {
            match moves.iter().position(|&(d, _)| !moves.iter().any(|&(_, s)| s == d)) {
                Some(i) => {
                    let (d, s) = moves.remove(i);
                    self.move_loc(d, s);
                }
                None => {
                    let (_, s) = moves[0];
                    self.move_loc(Loc::Gpr(Reg::RAX), s);
                    moves[0].1 = Loc::Gpr(Reg::RAX);
                }
            }
        }
        Ok(())
    }

    /// The 64 bits at `src` to `dst` (`rax` between two slots).
    fn move_loc(&mut self, dst: Loc, src: Loc) {
        match (dst, src) {
            (Loc::Slot(d), Loc::Slot(s)) => {
                self.inst(Opcode::MOV64rm, &[X::R(Reg::RAX), self.mem(s)]);
                self.inst(Opcode::MOV64mr, &[self.mem(d), X::R(Reg::RAX)]);
            }
            (Loc::Slot(d), Loc::Gpr(r)) => {
                self.inst(Opcode::MOV64mr, &[self.mem(d), X::R(r)]);
            }
            (Loc::Slot(d), Loc::Xmm(x)) => {
                self.inst(Opcode::MOVSDmr, &[self.mem(d), X::R(x)]);
            }
            (Loc::Gpr(r), Loc::Slot(s)) => {
                self.inst(Opcode::MOV64rm, &[X::R(r), self.mem(s)]);
            }
            (Loc::Xmm(x), Loc::Slot(s)) => {
                self.inst(Opcode::MOVSDrm, &[X::R(x), self.mem(s)]);
            }
            (Loc::Gpr(d) | Loc::Xmm(d), Loc::Gpr(s) | Loc::Xmm(s)) => self.copy(d, s),
        }
    }

    fn jump_to(&mut self, to: BlockId) {
        let at = self.inst(Opcode::JMP_4, &[X::Rel]).imm.expect("a jump");
        self.fixups.push((at, to));
    }

    fn branch(&mut self, op: InstId) -> Result<(), Error> {
        let Op::Br(to) = *self.f.op(op) else { return Err(Error("not a branch".into())) };
        let values: Vec<Val> = self.f.args(op).to_vec();
        self.pass(&values, to)?;
        self.jump_to(to);
        Ok(())
    }

    fn cond_branch(&mut self, op: InstId) -> Result<(), Error> {
        let (c, [(t, ta), (f, fa)]) = Ops::cond_br(self.f, op)?;
        let c = self.read(c, Reg::RAX, Class::GR8)?;
        self.inst(Opcode::TEST8rr, &[X::R(c), X::R(c)]);
        let to_false = self.inst(Opcode::JCC_4, &[X::Rel, X::C(Cc::E)]).imm.expect("a jump");
        self.pass(&ta, t)?;
        self.jump_to(t);
        let here = self.asm.here();
        self.asm.patch(to_false, 4, here);
        self.pass(&fa, f)?;
        self.jump_to(f);
        Ok(())
    }

    fn ret(&mut self, op: InstId) -> Result<(), Error> {
        if self.stencil.is_some() {
            if !self.f.args(op).is_empty() {
                return Err(Error("a stencil returns nothing".into()));
            }
            let at = self.inst(Opcode::JMP_4, &[X::Rel]).imm.expect("a jump");
            self.stencil.as_mut().expect("a stencil").ends.push(at);
            return Ok(());
        }
        let (mut ints, mut floats) = (0usize, 0usize);
        for v in self.f.args(op).to_vec() {
            let t = self.mvt(v)?;
            let (n, list) = if t.is_float() { (&mut floats, Reg::rets(Mvt::F64)) } else { (&mut ints, Reg::rets(Mvt::I64)) };
            let ret = *list.get(*n).ok_or_else(|| Error("too many values returned".into()))?;
            *n += 1;
            self.read_into(v, ret)?;
        }
        self.epilogue();
        Ok(())
    }
}

impl Lower<'_, '_> {
    /// SysV's places: integers in `rdi`..`r9`, floats in `xmm0`..`xmm7`, the rest in 8-byte stack
    /// slots (a variadic argument the same); and the stack bytes they take.
    /// Where SysV puts each argument: the next register of its class, or the next eight bytes of
    /// the stack; the words of a `byval` copy (`ArgAbi::MEMORY`) always on the stack.
    fn places(&self, args: &[Val], abi: &[super::lir::ArgAbi]) -> Result<(Vec<Place>, i32), Error> {
        let (mut ints, mut floats, mut stack) = (0usize, 0usize, 0i32);
        let mut out = Vec::new();
        for (i, &v) in args.iter().enumerate() {
            let t = self.mvt(v)?;
            let (n, list) = if t.is_float() { (&mut floats, Reg::args(Mvt::F64)) } else { (&mut ints, Reg::args(Mvt::I64)) };
            let memory = abi.get(i).is_some_and(|a| a.has(super::lir::ArgAbi::MEMORY));
            if !memory && *n < list.len() {
                out.push(Place::Reg(list[*n]));
                *n += 1;
            } else {
                out.push(Place::Stack(stack));
                stack += 8;
            }
        }
        Ok((out, stack))
    }

    /// A call: arguments placed, `al` the vector registers used (what a variadic callee saves),
    /// the callee called (through `r11` when far or indirect), the results from `rax`, `rdx` /
    /// `xmm0`, `xmm1`.
    fn call_args(&mut self, op: InstId, callee: Option<String>) -> Result<(), Error> {
        let ops: Vec<Val> = self.f.args(op).to_vec();
        let Op::Call { callee: target_kind, abi, fixed } = self.f.op(op) else { return Err(Error("not a call".into())) };
        let (target, args) = match target_kind {
            Target::Direct(_) => (None, &ops[..]),
            Target::Indirect => (Some(ops[0]), &ops[1..]),
        };
        let (places, stack) = self.places(args, abi)?;
        let area = (stack + 15) & !15;
        if area > 0 {
            self.inst(Opcode::SUB64ri32, &[X::R(Reg::RSP), X::R(Reg::RSP), X::I(area.into())]);
        }
        for (&v, &p) in args.iter().zip(&places) {
            if let Place::Stack(off) = p {
                if self.mvt(v)?.is_float() {
                    let x = self.read(v, Pool::FTEMPS[0], Class::FR64)?;
                    self.inst(Opcode::MOVSDmr, &[X::M(Mem::at(Reg::RSP, off)), X::R(x)]);
                } else {
                    let x = self.read(v, Reg::RAX, Class::GR64)?;
                    self.inst(Opcode::MOV64mr, &[X::M(Mem::at(Reg::RSP, off)), X::R(x.unit())]);
                }
            }
        }
        let mut vectors = 0;
        for (&v, &p) in args.iter().zip(&places) {
            if let Place::Reg(r) = p {
                vectors += i64::from(r.is_xmm());
                self.read_into(v, r)?;
            }
        }
        if let Some(t) = target {
            self.read_into(t, Reg::R11)?;
        }
        if fixed.is_some() || target.is_some() {
            self.inst(Opcode::MOV32ri, &[X::R(Reg::EAX), X::I(vectors)]);
        }
        match callee {
            Some(callee) if self.stencil.is_none() && self.model == CodeModel::Small => {
                let at = self.inst(Opcode::CALL64pcrel32, &[X::Rel]).imm.expect("a displacement");
                self.relocs.push(MachineReloc { offset: at, symbol: callee, kind: RelocKind::Rel32 });
            }
            Some(callee) => {
                let at = self.inst(Opcode::MOV64ri, &[X::R(Reg::R11), X::I(0)]).imm.expect("an immediate");
                if self.stencil.is_some() {
                    self.hole(at, HoleKind::Abs64, callee);
                } else {
                    self.relocs.push(MachineReloc { offset: at, symbol: callee, kind: RelocKind::Abs64 });
                }
                self.inst(Opcode::CALL64r, &[X::R(Reg::R11)]);
            }
            None => {
                self.inst(Opcode::CALL64r, &[X::R(Reg::R11)]);
            }
        }
        if area > 0 {
            self.inst(Opcode::ADD64ri32, &[X::R(Reg::RSP), X::R(Reg::RSP), X::I(area.into())]);
        }
        let (mut ints, mut floats) = (0usize, 0usize);
        for r in self.f.inst(op).results.clone() {
            let t = self.mvt(r)?;
            let (n, list) = if t.is_float() { (&mut floats, Reg::rets(Mvt::F64)) } else { (&mut ints, Reg::rets(Mvt::I64)) };
            let ret = *list.get(*n).ok_or_else(|| Error("too many results".into()))?;
            *n += 1;
            self.write(r, ret)?;
        }
        Ok(())
    }

    /// A symbol's address: `mov rax, [rip + sym@GOTPCREL]` in an object file (the writer makes it
    /// a `lea` of a symbol it defines), a literal in a JIT's code.
    fn addressof(&mut self, op: InstId, sym: String) -> Result<(), Error> {
        let r = self.result(op)?;
        if self.stencil.is_none() && self.model == CodeModel::Small {
            self.asm.bytes.extend_from_slice(&[0x48, 0x8b, 0x05]);
            let at = self.asm.here();
            self.asm.bytes.extend_from_slice(&[0; 4]);
            self.relocs.push(MachineReloc { offset: at, symbol: sym, kind: RelocKind::GotPcRel });
        } else {
            let at = self.inst(Opcode::MOV64ri, &[X::R(Reg::RAX), X::I(0)]).imm.expect("an immediate");
            if self.stencil.is_some() {
                self.hole(at, HoleKind::Abs64, sym);
            } else {
                self.relocs.push(MachineReloc { offset: at, symbol: sym, kind: RelocKind::Abs64 });
            }
        }
        self.write_bits(r, Reg::RAX)
    }

    /// `alloca` of a count that varies: `rsp` lowered by the bytes rounded up to 16 (and to the
    /// alignment), its new value the address.
    fn dynamic_alloca(&mut self, op: InstId) -> Result<(), Error> {
        let r = self.result(op)?;
        let Op::Alloca { align } = *self.f.op(op) else { return Err(Error("not an alloca".into())) };
        let align = i64::try_from(align).unwrap_or(16).max(16);
        self.read_into(self.operand(op, 0)?, Reg::RAX)?;
        self.inst(Opcode::ADD64ri32, &[X::R(Reg::RAX), X::R(Reg::RAX), X::I(15)]);
        self.inst(Opcode::MOV64rr, &[X::R(Reg::RCX), X::R(Reg::RSP)]);
        self.inst(Opcode::SUB64rr, &[X::R(Reg::RCX), X::R(Reg::RCX), X::R(Reg::RAX)]);
        self.inst(Opcode::AND64ri32, &[X::R(Reg::RCX), X::R(Reg::RCX), X::I(-align)]);
        self.inst(Opcode::MOV64rr, &[X::R(Reg::RSP), X::R(Reg::RCX)]);
        self.write_bits(r, Reg::RCX)
    }

    /// `va_start`: SysV's `{ gp_offset, fp_offset, overflow_arg_area, reg_save_area }`.
    fn va_start(&mut self, op: InstId) -> Result<(), Error> {
        if !self.variadic {
            return Err(Error("va_start in a function that is not variadic".into()));
        }
        let ap = self.operand(op, 0)?;
        let args: Vec<Val> = self.f.blk(self.f.entry()).params.clone();
        let (mut ints, mut floats) = (0i64, 0i64);
        for a in args {
            if self.mvt(a)?.is_float() { floats += 1 } else { ints += 1 }
        }
        self.read_into(ap, Reg::RCX)?;
        let at = |d: i32| X::M(Mem::at(Reg::RCX, d));
        self.inst(Opcode::MOV32mi, &[at(0), X::I(8 * ints.min(6))]);
        self.inst(Opcode::MOV32mi, &[at(4), X::I(48 + 16 * floats.min(8))]);
        self.inst(Opcode::LEA64r, &[X::R(Reg::RAX), X::M(Mem::at(Pool::FRAME, RECORD + self.stack_in))]);
        self.inst(Opcode::MOV64mr, &[at(8), X::R(Reg::RAX)]);
        self.inst(Opcode::LEA64r, &[X::R(Reg::RAX), self.mem(self.save_area)]);
        self.inst(Opcode::MOV64mr, &[at(16), X::R(Reg::RAX)]);
        Ok(())
    }

    /// A `thread_local`'s address: on Mach-O its TLV descriptor's getter called (`rax` the
    /// address, every other register kept); on ELF `fs:0` plus its offset (local-exec).
    fn tls_address(&mut self, op: InstId, sym: String) -> Result<(), Error> {
        let r = self.result(op)?;
        if self.darwin {
            self.asm.bytes.extend_from_slice(&[0x48, 0x8b, 0x3d]); // mov rdi, [rip + sym@TLVP]
            let at = self.asm.here();
            self.asm.bytes.extend_from_slice(&[0; 4]);
            self.asm.bytes.extend_from_slice(&[0xff, 0x17]); // call [rdi]
            self.relocs.push(MachineReloc { offset: at, symbol: sym, kind: RelocKind::Tls });
        } else {
            self.asm.bytes.extend_from_slice(&[0x64, 0x48, 0x8b, 0x04, 0x25, 0, 0, 0, 0]); // mov rax, fs:0
            self.asm.bytes.extend_from_slice(&[0x48, 0x8d, 0x80]); // lea rax, [rax + sym@TPOFF]
            let at = self.asm.here();
            self.asm.bytes.extend_from_slice(&[0; 4]);
            self.relocs.push(MachineReloc { offset: at, symbol: sym, kind: RelocKind::Tls });
        }
        self.write_bits(r, Reg::RAX)
    }

    /// `asm` with register operands (`=r` / `r`): each in `rdi`, `rsi`, ... in turn, `$N` named by
    /// it, the AT&T text assembled as `lea (b,i), d`, `mov` and the two-operand `add`, `sub`,
    /// `and`, `or`, `xor`, `imul` (the rest of an assembler is M6's).
    fn inline_asm(&mut self, op: InstId, a: &crate::ir::InlineAsm) -> Result<(), Error> {
        let text = String::from_utf8_lossy(&a.asm).into_owned();
        let constraints = String::from_utf8_lossy(&a.constraints).into_owned();
        let ins: Vec<Val> = self.f.args(op).to_vec();
        let outs: Vec<Val> = self.f.inst(op).results.clone();
        const NAMES: [&str; 6] = ["rdi", "rsi", "rdx", "rcx", "r8", "r9"];
        let mut n = 0usize;
        let mut nout = 0usize;
        for c in constraints.split(',').map(str::trim) {
            if c.starts_with('~') {
                continue;
            }
            if c.trim_start_matches(['=', '&', '+']) != "r" {
                return Err(Error(format!("the asm constraint {c:?} is not supported")));
            }
            nout += usize::from(c.starts_with('='));
            n += 1;
        }
        if n > NAMES.len() || nout != outs.len() || n - nout != ins.len() {
            return Err(Error("an asm whose constraints do not match its operands".into()));
        }
        let regs = Reg::args(Mvt::I64);
        for (i, &v) in ins.iter().enumerate() {
            self.read_into(v, regs[nout + i])?;
        }
        let mut text = text.replace("\\0A", "\n").replace("\\09", " ");
        for i in (0..n).rev() {
            text = text.replace(&format!("${{{i}}}"), &format!("%{}", NAMES[i])).replace(&format!("${i}"), &format!("%{}", NAMES[i]));
        }
        let reg = |s: &str| -> Result<Reg, Error> {
            let name = s.trim().strip_prefix('%').ok_or_else(|| Error(format!("the asm operand {s:?} is not a register")))?;
            NAMES.iter().position(|&x| x == name).map(|i| regs[i]).ok_or_else(|| Error(format!("the asm register {s} is not supported")))
        };
        for line in text.split(['\n', ';']).map(str::trim).filter(|l| !l.is_empty()) {
            let (mnemonic, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            let mnemonic = mnemonic.trim_end_matches('q');
            let rest = rest.trim();
            if mnemonic == "lea" {
                let (mem, d) = rest.rsplit_once(',').ok_or_else(|| Error(format!("the asm {line:?}")))?;
                let inner = mem.trim().strip_prefix('(').and_then(|m| m.strip_suffix(')')).ok_or_else(|| Error(format!("the asm {line:?}")))?;
                let parts: Vec<&str> = inner.split(',').collect();
                let base = reg(parts[0])?;
                let index = match parts.get(1) {
                    Some(i) => Some((reg(i)?, parts.get(2).and_then(|s| s.trim().parse().ok()).unwrap_or(1u8))),
                    None => None,
                };
                self.inst(Opcode::LEA64r, &[X::R(reg(d)?), X::M(Mem { base, index, disp: 0, wide: false })]);
                continue;
            }
            let [s, d] = rest.split(',').collect::<Vec<_>>()[..] else { return Err(Error(format!("the asm instruction {line:?} is not supported"))) };
            let (s, d) = (reg(s)?, reg(d)?);
            let o = match mnemonic {
                "mov" => {
                    self.inst(Opcode::MOV64rr, &[X::R(d), X::R(s)]);
                    continue;
                }
                "add" => Opcode::ADD64rr,
                "sub" => Opcode::SUB64rr,
                "and" => Opcode::AND64rr,
                "or" => Opcode::OR64rr,
                "xor" => Opcode::XOR64rr,
                "imul" => Opcode::IMUL64rr,
                _ => return Err(Error(format!("the asm instruction {line:?} is not supported"))),
            };
            self.inst(o, &[X::R(d), X::R(d), X::R(s)]);
        }
        for (i, &r) in outs.iter().enumerate() {
            self.write(r, regs[i])?;
        }
        Ok(())
    }
}

impl Reg {
    fn is_xmm(self) -> bool {
        Class::FR64.members().contains(&self.unit())
    }

    fn args<'t>(t: Mvt) -> &'t [Reg] {
        Reg::ARGS.iter().find(|(m, _)| *m == t).map_or(&[], |(_, r)| r)
    }

    fn rets<'t>(t: Mvt) -> &'t [Reg] {
        Reg::RETS.iter().find(|(m, _)| *m == t).map_or(&[], |(_, r)| r)
    }
}
