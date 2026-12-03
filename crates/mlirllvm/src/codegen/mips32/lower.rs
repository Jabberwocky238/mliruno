//! MIPS machine code from the llvm dialect, MIPS32 (o32) and MIPS64 (n64) alike: this file is
//! each backend's module (`super::isa` names its instructions and its convention), selected as
//! LLVM's fast instruction selector does at `-O0`. The patterns of one node are `isel.gen.rs`'s;
//! memory, compares, conversions, branches (each with its delay slot filled by a `nop`) and calls
//! are here, as `MipsFastISel.cpp` writes them.
//!
//! At `Optimism::O0` every value lives in a frame slot (`machine::Frame`); from `O1` an integer
//! lives in one of `$s0`..`$s7` where the allocation (`machine::Homes`) gives it one, held as
//! `read` would give it unsigned: zero-extended from its width, an `i32` of MIPS64 sign-extended
//! (as n64 and the 32-bit instructions keep it). From `O2` a value no call crosses may also live
//! in `$v1`, `$t4`..`$t7` or `$t8`, a constant is put where it is read, and an `icmp` only its
//! branch reads is that branch (`beq`, or `slt` and `bne`). From `O3` a float lives in an FPU
//! register too (`isa::FKEPT`, saved, or where no call crosses it `isa::FCLOBBERED`), synced
//! with its slot around an op that reads or writes the slot's bytes. An instruction names registers by the
//! class it takes (`$8` is `T0` or `T0_64`); `inst` puts each register in its operand's class.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlirformat::Error;
use mlirformat::llvm::{FCmpPredicate, ICmpPredicate};

use super::encode::{A, Asm};
use super::isa;
use super::isel::{Class, FAST, ImmPred, Opcode, Reg};
use crate::codegen::machine::{Constant, Frame, Homes, Index, MachineCode, MachineReloc, Ops, Optimism, Pools, Pred, RelocKind, SLOT, Step, Template, fused_compares, is_call};
use crate::codegen::{Fast, FastEmit, Isd, Kinds, Mvt, OperandKind};
use crate::{BlockId, Body, OpId, ValueId};

const ZERO: u32 = 0;
const AT: u32 = 1;
const V0: u32 = 2;
/// What one op computes in: the result and two operands (`$t0`..`$t2` of o32).
const T: [u32; 3] = [8, 9, 10];
/// Floats: the result and two operands (`$f0`, `$f2`, `$f4`: a double's even register).
const FT: [u32; 3] = [0, 2, 4];
const T9: u32 = 25;
const SP: u32 = 29;
const FP: u32 = 30;
const RA: u32 = 31;
/// The return address and frame pointer, saved at the frame's top.
const SAVED: i32 = 16;
/// The registers values live in from `O1`: `$s0`..`$s7`, which a call keeps.
const POOL: [u32; 8] = [16, 17, 18, 19, 20, 21, 22, 23];
/// And from `O2`, for a value no call crosses: `$v1`, `$t4`..`$t7`, `$t8` (none of them a
/// temporary of the lowering or an argument register of o32 or n64).
const CLOBBERED: [u32; 6] = [3, 12, 13, 14, 15, 24];

fn g(code: u32) -> Reg {
    Reg::of(isa::GPR, code)
}

fn freg(t: Mvt, code: u32) -> Reg {
    Reg::of(if t == Mvt::F64 { isa::F64 } else { isa::F32 }, code)
}

/// A 16-bit signed immediate (`addiu`, a load's offset).
fn simm(v: i64) -> bool {
    (-32768..32768).contains(&v)
}

impl ImmPred {
    fn holds(self, v: i64) -> bool {
        match self {
            ImmPred::ImmZExt5 => (0..32).contains(&v),
            #[allow(unreachable_patterns)]
            _ => (0..64).contains(&v),
        }
    }
}

/// Every instruction the selector emits, each encoded once with sample operands.
pub fn encodings() -> Vec<(String, Vec<u8>)> {
    Opcode::ALL
        .iter()
        .filter(|op| op.desc().encoding.is_some())
        .map(|&op| {
            let desc = op.desc();
            let ops: Vec<A> = desc
                .operands
                .iter()
                .enumerate()
                .map(|(i, o)| match (o.kind, o.class) {
                    (OperandKind::Reg, Some(c)) => {
                        let m = Class::MEMBERS[c as usize];
                        // An even register past the first eight (a double of FR=0 is a pair).
                        A::R(m[(2 * i + 10) % m.len()])
                    }
                    (OperandKind::Mem, _) => A::M(g(T[1]), 0x40),
                    (OperandKind::PcRel, _) => A::I(0x40),
                    _ => A::I(0x12),
                })
                .collect();
            let mut asm = Asm::default();
            asm.inst(op, &ops);
            (op.name().to_string(), asm.bytes)
        })
        .collect()
}

/// Where the convention puts an argument: a register, a pair of them (a double, low word first),
/// a float register, or the stack (bytes past the stack pointer at the call).
#[derive(Clone, Copy, Debug)]
enum Loc {
    Gpr(u32),
    Pair(u32),
    Fpr(u32),
    Stack(i32),
}

/// `CC_MipsO32` / `CC_MipsN` for plain arguments of these types.
///
/// A variadic argument (past the first `fixed`) of n64 is in an integer register even if a float.
fn assign(types: &[Mvt], fixed: usize) -> Vec<Loc> {
    if isa::N64 {
        return types
            .iter()
            .enumerate()
            .map(|(i, t)| match (i, t.is_float()) {
                (0..8, true) if i < fixed => Loc::Fpr(12 + i as u32),
                (0..8, _) => Loc::Gpr(4 + i as u32),
                _ => Loc::Stack(8 * (i as i32 - 8)),
            })
            .collect();
    }
    // o32: words from the first argument's; the first two floats in `$f12` / `$f14` while
    // nothing but floats came before; a double on an even word.
    let mut word = 0u32;
    let mut floats = true;
    types
        .iter()
        .enumerate()
        .map(|(i, &t)| {
            if t == Mvt::F64 {
                word = (word + 1) & !1;
            }
            let at = word;
            word += if t == Mvt::F64 { 2 } else { 1 };
            if t.is_float() && floats && i < 2 {
                return Loc::Fpr(12 + 2 * i as u32);
            }
            floats = false;
            match (t, at) {
                (Mvt::F64, 0..4) => Loc::Pair(4 + at),
                (_, 0..4) => Loc::Gpr(4 + at),
                _ => Loc::Stack(4 * at as i32),
            }
        })
        .collect()
}

/// The bytes the arguments of `types` take from the first one's (registers' homes counted): where
/// a variadic function's other arguments start.
fn named_bytes(types: &[Mvt]) -> i32 {
    if isa::N64 {
        return 8 * types.len() as i32;
    }
    let mut word = 0;
    for &t in types {
        if t == Mvt::F64 {
            word = (word + 1) & !1;
        }
        word += if t == Mvt::F64 { 2 } else { 1 };
    }
    4 * word
}

/// n64's register save area of a variadic function, which no caller reserves: `$a0`..`$a7`
/// below the caller's arguments on the stack.
const VA_PAD: i32 = 64;

/// The bytes the convention reserves at the stack pointer for a call's arguments.
fn outgoing(types: &[Mvt]) -> i32 {
    if isa::N64 {
        return 8 * (types.len() as i32 - 8).max(0);
    }
    let locs = assign(types, types.len());
    let words = locs.iter().zip(types).map(|(l, t)| match l {
        Loc::Stack(o) => o / 4 + if *t == Mvt::F64 { 2 } else { 1 },
        _ => 0,
    });
    (4 * words.max().unwrap_or(0)).max(16)
}

struct Lower<'b, 'a> {
    body: &'b Body<'a>,
    asm: Asm,
    frame: Frame,
    homes: Homes<u32>,
    /// The FPU registers floats live in (`O3`), apart from `homes`: a code is the FPU's.
    fhomes: Homes<u32>,
    /// The saved registers and their offsets from the frame pointer.
    saved: Vec<(u32, i32)>,
    /// The saved FPU registers (64 bits each) and their offsets.
    fsaved: Vec<(u32, i32)>,
    optimism: Optimism,
    /// The `icmp`s each lowered as part of the branch after it (`O2`).
    fused: BTreeSet<OpId>,
    blocks: BTreeMap<BlockId, usize>,
    /// The block after the one being lowered, which its last jump falls through to.
    next: Option<BlockId>,
    /// A branch, its operands, the one that is the distance, and its target.
    fixups: Vec<(usize, Opcode, Vec<A>, usize, BlockId)>,
    relocs: Vec<MachineReloc>,
    variadic: bool,
    /// What a variadic n64 function's prologue lowers the stack by first (`VA_PAD`), or 0.
    pad: i32,
    /// The outgoing argument area at the stack pointer, rounded up to 16: a dynamic `alloca` is past it.
    bottom: i32,
}

pub fn code(body: &Body<'_>, func: OpId, optimism: Optimism) -> Result<MachineCode, Error> {
    let name = Ops::name(body, func).map_err(|e| Error(format!("{}: {}", isa::NAME, e.0)))?;
    let at = |e: Error| Error(format!("{}: @{name}: {}", isa::NAME, e.0));
    let region = body[func].regions()[0];
    let mut bottom = 0;
    for &block in body[region].blocks.iter() {
        for op in body.block_ops(block) {
            if body[op].name() == "llvm.call" {
                let types = body[op].operands().iter().map(|&v| Ops::mvt(body, v, isa::PTR)).collect::<Result<Vec<_>, _>>().map_err(at)?;
                bottom = bottom.max(outgoing(&types));
            }
        }
    }
    let fits = |v| Ops::mvt(body, v, isa::PTR).is_ok_and(|t| !t.is_float()) && remat_of(body, optimism, v).is_none();
    let calls_at = |op| is_call(body, op);
    let homes = Homes::of(body, func, optimism, Pools { kept: &POOL, clobbered: &CLOBBERED, calls_at: &calls_at }, fits).map_err(at)?;
    let fused = if optimism.o2() { fused_compares(body, func) } else { BTreeSet::new() };
    let floats = |v| optimism.o3() && Ops::mvt(body, v, isa::PTR).is_ok_and(|t| t.is_float());
    let fhomes = if optimism.o3() {
        Homes::of(body, func, optimism, Pools { kept: isa::FKEPT, clobbered: isa::FCLOBBERED, calls_at: &calls_at }, floats).map_err(at)?
    } else {
        Homes::none()
    };
    let saved: Vec<(u32, i32)> = homes.saved.iter().enumerate().map(|(k, &r)| (r, -SAVED - isa::WORD * (k as i32 + 1))).collect();
    let words = (isa::WORD * saved.len() as i32 + 7) / 8 * 8;
    let fsaved: Vec<(u32, i32)> = fhomes.saved.iter().enumerate().map(|(k, &r)| (r, -SAVED - words - 8 * (k as i32 + 1))).collect();
    let top = SAVED + words + 8 * fsaved.len() as i32;
    let frame = Frame::of(body, func, top, bottom, 0).map_err(at)?;
    let variadic = matches!(body[func].get("function_type"), Some(mlirformat::Attribute::Type(t)) if matches!(mlirformat::llvm_types::LlvmType::try_from(&t), Ok(mlirformat::llvm_types::LlvmType::Func { vararg: true, .. })));
    let pad = if variadic && isa::N64 { VA_PAD } else { 0 };
    let mut lower = Lower { body, asm: Asm::default(), frame, homes, fhomes, saved, fsaved, optimism, fused, blocks: BTreeMap::new(), next: None, fixups: Vec::new(), relocs: Vec::new(), variadic, pad, bottom: (bottom + 15) & !15 };
    lower.function().map_err(at)?;
    Ok(MachineCode { name, bytes: lower.asm.bytes, relocs: lower.relocs })
}

/// The integer constant `v` is, if `O2` puts it where it is read instead of anywhere.
fn remat_of(body: &Body<'_>, optimism: Optimism, v: ValueId) -> Option<i64> {
    let def = body.def_op(v)?;
    (optimism.o2() && body[def].name() == "llvm.mlir.constant").then(|| Ops::constant(body, v)).flatten()
}

impl<'b, 'a> Lower<'b, 'a> {
    fn remat(&self, v: ValueId) -> Option<i64> {
        remat_of(self.body, self.optimism, v)
    }

    /// Encodes `op`, each register in the class its operand takes.
    fn inst(&mut self, op: Opcode, ops: &[A]) -> usize {
        let desc = op.desc();
        let ops: Vec<A> = ops
            .iter()
            .zip(desc.operands)
            .map(|(&a, o)| match (a, o.class) {
                (A::R(r), Some(c)) => A::R(Reg::of(c, r.code())),
                (a, _) => a,
            })
            .collect();
        self.asm.inst(op, &ops)
    }

    fn mvt(&self, v: ValueId) -> Result<Mvt, Error> {
        Ops::mvt(self.body, v, isa::PTR)
    }

    fn bits(&self, v: ValueId) -> Result<u32, Error> {
        Ops::bits(self.body, v, isa::PTR)
    }

    /// `rd = v`: `addiu`, `ori`, `lui` and `ori`, or (a 64-bit value) `lui`, `ori`, `dsll` twice.
    fn li(&mut self, rd: u32, v: i64) {
        let v = if isa::WORD == 4 { i64::from(v as i32) } else { v };
        let r = A::R(g(rd));
        if simm(v) {
            self.inst(isa::ADDIU, &[r, A::R(g(ZERO)), A::I(v)]);
        } else if (0..0x10000).contains(&v) {
            self.inst(isa::ORI, &[r, A::R(g(ZERO)), A::I(v)]);
        } else if i32::try_from(v).is_ok() {
            self.inst(isa::LUI, &[r, A::I((v >> 16) & 0xffff)]);
            if v & 0xffff != 0 {
                self.inst(isa::ORI, &[r, r, A::I(v & 0xffff)]);
            }
        } else {
            self.inst(isa::LUI, &[r, A::I((v >> 48) & 0xffff)]);
            self.inst(isa::ORI, &[r, r, A::I((v >> 32) & 0xffff)]);
            self.inst(isa::SHIFTS[0].0, &[r, r, A::I(16)]);
            self.inst(isa::ORI, &[r, r, A::I((v >> 16) & 0xffff)]);
            self.inst(isa::SHIFTS[0].0, &[r, r, A::I(16)]);
            self.inst(isa::ORI, &[r, r, A::I(v & 0xffff)]);
        }
    }

    /// `base + off` as a memory operand (`$at` holds an address an offset cannot reach).
    fn near(&mut self, base: u32, off: i32) -> A {
        if simm(off.into()) {
            return A::M(g(base), off.into());
        }
        self.li(AT, off.into());
        self.inst(isa::ADDU, &[A::R(g(AT)), A::R(g(AT)), A::R(g(base))]);
        A::M(g(AT), 0)
    }

    fn slot(&mut self, v: ValueId, past: i32) -> Result<A, Error> {
        let at = self.frame.slot(v)? + past;
        Ok(self.near(FP, at))
    }

    /// A shift of `r` by `n` (one of `SHIFTS`: left, logical right, arithmetic right).
    fn shift(&mut self, which: usize, r: u32, n: u32) {
        let (op, op32) = isa::SHIFTS[which];
        let (op, n) = if n >= 32 { (op32, n - 32) } else { (op, n) };
        self.inst(op, &[A::R(g(r)), A::R(g(r)), A::I(n.into())]);
    }

    /// The load of `bytes` bytes, zero-extended (or sign-extended, `signed`).
    fn load_op(bytes: u32, signed: bool) -> Opcode {
        match (bytes, signed) {
            (1, true) => isa::LB,
            (1, false) => isa::LBU,
            (2, true) => isa::LH,
            (2, false) => isa::LHU,
            (4, true) => isa::LW,
            (4, false) => isa::LWU,
            _ => isa::LD,
        }
    }

    fn store_op(bytes: u32) -> Opcode {
        match bytes {
            1 => isa::SB,
            2 => isa::SH,
            4 => isa::SW,
            _ => isa::SD,
        }
    }

    /// An integer's (or a float's bits') bytes in memory.
    fn bytes(&self, v: ValueId) -> Result<u32, Error> {
        Ok(match self.bits(v)? {
            ..=8 => 1,
            ..=16 => 2,
            ..=32 => 4,
            _ => 8,
        })
    }

    /// `v` into `$r`, zero-extended (or sign-extended, `signed`) from its width.
    fn read(&mut self, v: ValueId, r: u32, signed: bool) -> Result<(), Error> {
        let (bits, bytes) = (self.bits(v)?, self.bytes(v)?);
        if bytes > isa::WORD as u32 {
            return Err(Error(format!("{} in one register", self.body[v].ty)));
        }
        if let Some(c) = self.remat(v) {
            // Sign-extended from its width already.
            self.li(r, if signed || bits >= 8 * isa::WORD as u32 { c } else { c & ((1 << bits) - 1) });
            return Ok(());
        }
        if let Some(h) = self.homes.reg(v) {
            if h != r {
                self.inst(isa::ADDU, &[A::R(g(r)), A::R(g(h)), A::R(g(ZERO))]);
            }
            if !self.held(v, signed)? {
                // The other extension of what the register holds.
                let n = 8 * isa::WORD as u32 - bits;
                self.shift(0, r, n);
                self.shift(if signed { 2 } else { 1 }, r, n);
            }
            return Ok(());
        }
        let m = self.slot(v, 0)?;
        self.inst(Self::load_op(bytes, signed), &[A::R(g(r)), m]);
        if signed && !matches!(bits, 8 | 16 | 32 | 64) {
            let n = 8 * isa::WORD as u32 - bits;
            self.shift(0, r, n);
            self.shift(2, r, n);
        }
        Ok(())
    }

    /// Whether the register `v` lives in holds it as `read` gives it, `signed` or not.
    fn held(&self, v: ValueId, signed: bool) -> Result<bool, Error> {
        let bits = self.bits(v)?;
        Ok(bits >= 8 * isa::WORD as u32 || if self.canonical(v)? { signed } else { !signed })
    }

    /// The register `v` is read from as `read` gives it: its own, or `temp` it is read into.
    fn src(&mut self, v: ValueId, temp: u32, signed: bool) -> Result<u32, Error> {
        if self.remat(v) == Some(0) {
            return Ok(ZERO);
        }
        match self.homes.reg(v) {
            Some(h) if self.held(v, signed)? => Ok(h),
            _ => self.read(v, temp, signed).map(|()| temp),
        }
    }

    /// The register a result is computed in: its own, or `$t0`.
    fn dst(&self, v: ValueId) -> u32 {
        self.homes.reg(v).unwrap_or(T[0])
    }

    /// The result `v` from `$r`: its bits past the width cleared, stored at the width (or held in
    /// its register).
    fn write(&mut self, v: ValueId, r: u32) -> Result<(), Error> {
        let (bits, bytes) = (self.bits(v)?, self.bytes(v)?);
        if let Some(h) = self.homes.reg(v) {
            let (rr, hh) = (A::R(g(r)), A::R(g(h)));
            if r == ZERO || bits >= 8 * isa::WORD as u32 {
                if h != r {
                    self.inst(isa::ADDU, &[hh, rr, A::R(g(ZERO))]);
                }
            } else if self.canonical(v)? {
                self.inst(Opcode::ADDiu, &[hh, rr, A::I(0)]);
            } else if bits <= 16 {
                self.inst(isa::ANDI, &[hh, rr, A::I((1 << bits) - 1)]);
            } else {
                if h != r {
                    self.inst(isa::ADDU, &[hh, rr, A::R(g(ZERO))]);
                }
                let n = 8 * isa::WORD as u32 - bits;
                self.shift(0, h, n);
                self.shift(1, h, n);
            }
            return Ok(());
        }
        if !matches!(bits, 8 | 16 | 32 | 64) && r != ZERO {
            if bits <= 16 {
                self.inst(isa::ANDI, &[A::R(g(r)), A::R(g(r)), A::I((1 << bits) - 1)]);
            } else {
                let n = 8 * isa::WORD as u32 - bits;
                self.shift(0, r, n);
                self.shift(1, r, n);
            }
        }
        let m = self.slot(v, 0)?;
        self.inst(Self::store_op(bytes), &[A::R(g(r)), m]);
        Ok(())
    }

    /// An `i32` in a 64-bit register: sign-extended, as the 32-bit instructions and n64 take it.
    fn canonical(&self, v: ValueId) -> Result<bool, Error> {
        Ok(isa::WORD == 8 && self.bits(v)? == 32 && !self.mvt(v)?.is_float())
    }

    /// The result `v` from `$r`, which holds it as its register would (an `i32` of MIPS64
    /// sign-extended, a narrower integer zero-extended).
    fn put(&mut self, v: ValueId, r: u32) -> Result<(), Error> {
        match self.homes.reg(v) {
            Some(h) if h != r => {
                self.inst(isa::ADDU, &[A::R(g(h)), A::R(g(r)), A::R(g(ZERO))]);
                Ok(())
            }
            Some(_) => Ok(()),
            None => self.write(v, r),
        }
    }

    /// A value in a register into its slot, for an op that reads the slot's bytes.
    fn flush(&mut self, v: ValueId) -> Result<(), Error> {
        if let Some(h) = self.fhomes.reg(v) {
            let t = self.mvt(v)?;
            let m = self.slot(v, 0)?;
            self.inst(if t == Mvt::F64 { isa::SDC1 } else { Opcode::SWC1 }, &[A::R(freg(t, h)), m]);
            return Ok(());
        }
        if self.remat(v).is_some() {
            self.read(v, T[0], false)?;
            let m = self.slot(v, 0)?;
            self.inst(Self::store_op(self.bytes(v)?), &[A::R(g(T[0])), m]);
        }
        if let Some(h) = self.homes.reg(v) {
            let m = self.slot(v, 0)?;
            self.inst(Self::store_op(self.bytes(v)?), &[A::R(g(h)), m]);
        }
        Ok(())
    }

    /// A value in a register from its slot, after an op that wrote the slot's bytes.
    fn reload(&mut self, v: ValueId) -> Result<(), Error> {
        if let Some(h) = self.fhomes.reg(v) {
            let t = self.mvt(v)?;
            let m = self.slot(v, 0)?;
            self.inst(if t == Mvt::F64 { isa::LDC1 } else { Opcode::LWC1 }, &[A::R(freg(t, h)), m]);
            return Ok(());
        }
        if let Some(h) = self.homes.reg(v) {
            let m = self.slot(v, 0)?;
            self.inst(Self::load_op(self.bytes(v)?, self.canonical(v)?), &[A::R(g(h)), m]);
        }
        Ok(())
    }

    /// A float `v` into the FPU register `code`.
    fn fread(&mut self, v: ValueId, code: u32) -> Result<(), Error> {
        let t = self.mvt(v)?;
        if let Some(h) = self.fhomes.reg(v) {
            self.fmov(t, code, h);
            return Ok(());
        }
        let m = self.slot(v, 0)?;
        self.inst(if t == Mvt::F64 { isa::LDC1 } else { Opcode::LWC1 }, &[A::R(freg(t, code)), m]);
        Ok(())
    }

    /// The FPU register a float `v` is read from: its own, or `code` it is read into.
    fn fsrc(&mut self, v: ValueId, code: u32) -> Result<u32, Error> {
        match self.fhomes.reg(v) {
            Some(h) => Ok(h),
            None => self.fread(v, code).map(|()| code),
        }
    }

    /// `mov.fmt` unless `dst` is `src`.
    fn fmov(&mut self, t: Mvt, dst: u32, src: u32) {
        if dst != src {
            self.inst(if t == Mvt::F64 { isa::FMOV_D } else { Opcode::FMOV_S }, &[A::R(freg(t, dst)), A::R(freg(t, src))]);
        }
    }

    /// The float result `v` from the FPU register `code`.
    fn fwrite(&mut self, v: ValueId, code: u32) -> Result<(), Error> {
        let t = self.mvt(v)?;
        if let Some(h) = self.fhomes.reg(v) {
            self.fmov(t, h, code);
            return Ok(());
        }
        let m = self.slot(v, 0)?;
        self.inst(if t == Mvt::F64 { isa::SDC1 } else { Opcode::SWC1 }, &[A::R(freg(t, code)), m]);
        Ok(())
    }

    /// `bytes` bytes from `src` to `dst` (memory operands), through `$t0`.
    fn copy(&mut self, dst: impl Fn(&mut Self, i32) -> A, src: impl Fn(&mut Self, i32) -> A, bytes: u32) {
        let step = bytes.min(isa::WORD as u32);
        for k in 0..bytes / step {
            let at = (k * step) as i32;
            let s = src(self, at);
            self.inst(Self::load_op(step, false), &[A::R(g(T[0])), s]);
            let d = dst(self, at);
            self.inst(Self::store_op(step), &[A::R(g(T[0])), d]);
        }
    }

    fn move_slot(&mut self, dst: i32, src: i32) {
        self.copy(|s, k| s.near(FP, dst + k), |s, k| s.near(FP, src + k), SLOT as u32);
    }

    /// `sp += by`.
    fn bump(&mut self, by: i64) {
        if by == 0 {
            return;
        }
        if simm(by) {
            self.inst(isa::ADDIU, &[A::R(g(SP)), A::R(g(SP)), A::I(by)]);
        } else {
            self.li(T[0], by);
            self.inst(isa::ADDU, &[A::R(g(SP)), A::R(g(SP)), A::R(g(T[0]))]);
        }
    }

    /// A branch or jump and its delay slot.
    fn branch(&mut self, op: Opcode, ops: &[A]) -> usize {
        let at = self.inst(op, ops);
        self.asm.nop();
        at
    }

    fn function(&mut self) -> Result<(), Error> {
        let body = self.body;
        let w = isa::WORD;
        if self.pad != 0 {
            self.inst(isa::ADDIU, &[A::R(g(SP)), A::R(g(SP)), A::I(-i64::from(self.pad))]);
            for k in 0..8u32 {
                self.inst(isa::SD, &[A::R(g(4 + k)), A::M(g(SP), i64::from(8 * k))]);
            }
        } else if self.variadic {
            // o32: the caller reserved the homes of `$a0`..`$a3` at its stack pointer
            for k in 0..4u32 {
                self.inst(isa::SW, &[A::R(g(4 + k)), A::M(g(SP), i64::from(4 * k))]);
            }
        }
        self.inst(isa::ADDIU, &[A::R(g(SP)), A::R(g(SP)), A::I(-i64::from(SAVED))]);
        self.inst(isa::SD, &[A::R(g(RA)), A::M(g(SP), i64::from(SAVED - w))]);
        self.inst(isa::SD, &[A::R(g(FP)), A::M(g(SP), i64::from(SAVED - 2 * w))]);
        self.inst(isa::ADDIU, &[A::R(g(FP)), A::R(g(SP)), A::I(SAVED.into())]);
        self.bump(-i64::from(self.frame.size - SAVED));
        for (r, at) in self.saved.clone() {
            self.inst(isa::SD, &[A::R(g(r)), A::M(g(FP), at.into())]);
        }
        for (r, at) in self.fsaved.clone() {
            self.inst(isa::SDC1, &[A::R(freg(Mvt::F64, r)), A::M(g(FP), at.into())]);
        }
        let blocks = self.frame.blocks.clone();
        let params: Vec<ValueId> = body[blocks[0]].args.iter().copied().collect();
        let types = params.iter().map(|&v| self.mvt(v)).collect::<Result<Vec<_>, _>>()?;
        let pad = self.pad;
        for ((&p, &t), loc) in params.iter().zip(&types).zip(assign(&types, types.len())) {
            match loc {
                Loc::Gpr(r) => {
                    self.write(p, r)?;
                    if t.is_float() {
                        self.reload(p)?;
                    }
                }
                Loc::Pair(r) => {
                    for k in 0..2 {
                        let m = self.slot(p, 4 * k)?;
                        self.inst(isa::SW, &[A::R(g(r + k as u32)), m]);
                    }
                    self.reload(p)?;
                }
                Loc::Fpr(r) => self.fwrite(p, r)?,
                Loc::Stack(o) => {
                    let slot = self.frame.slot(p)?;
                    let bytes = if t == Mvt::F64 { 8 } else { isa::WORD as u32 };
                    // Below the caller's frame pointer: an `i32` in the low word of its n64 slot.
                    self.copy(|s, k| s.near(FP, slot + k), |s, k| s.near(FP, pad + o + k), bytes.min(SLOT as u32));
                    self.reload(p)?;
                }
            }
        }
        for (i, &block) in blocks.iter().enumerate() {
            self.next = blocks.get(i + 1).copied();
            self.blocks.insert(block, self.asm.here());
            for op in body.block_ops(block) {
                self.op(op)?;
            }
        }
        for (at, op, mut ops, i, block) in core::mem::take(&mut self.fixups) {
            let rel = self.blocks[&block] as i64 - at as i64;
            if !(-(1 << 17)..1 << 17).contains(&rel) {
                return Err(Error("a branch past 128 kilobytes".into()));
            }
            ops[i] = A::I(rel);
            let desc = op.desc();
            let ops: Vec<A> = ops
                .iter()
                .zip(desc.operands)
                .map(|(&a, o)| match (a, o.class) {
                    (A::R(r), Some(c)) => A::R(Reg::of(c, r.code())),
                    (a, _) => a,
                })
                .collect();
            self.asm.put(at, op, &ops);
        }
        Ok(())
    }

    fn op(&mut self, op: OpId) -> Result<(), Error> {
        let body = self.body;
        let name: &str = &body[op].name();
        // A constant put where it is read, a compare lowered with its branch.
        if self.fused.contains(&op) || name == "llvm.mlir.constant" && body[op].results.first().is_some_and(|&r| self.remat(r).is_some()) {
            return Ok(());
        }
        if let Some(node) = Isd::of(body, op)
            && self.fast(op, node)?
        {
            return Ok(());
        }
        match name {
            "llvm.mlir.constant" => {
                let r = Ops::result(body, op)?;
                let t = self.mvt(r)?;
                let bits = Constant::bits(body, op, t)?;
                if t == Mvt::F64 && isa::WORD == 4 {
                    for k in 0..2 {
                        self.li(T[0], i64::from((bits >> (32 * k)) as u32 as i32));
                        let m = self.slot(r, 4 * k)?;
                        self.inst(isa::SW, &[A::R(g(T[0])), m]);
                    }
                    return self.reload(r);
                }
                let v = match t {
                    Mvt::F32 | Mvt::F64 => bits.cast_signed(),
                    _ => Ops::constant(body, r).unwrap_or(bits.cast_signed()),
                };
                let d = self.dst(r);
                self.li(d, v);
                // `li` gives the constant sign-extended: an `i32` as MIPS64 holds it.
                if t.is_float() {
                    self.write(r, d)?;
                    return self.reload(r);
                }
                if self.bits(r)? >= 32 { self.put(r, d) } else { self.write(r, d) }
            }
            "llvm.mlir.zero" | "llvm.mlir.undef" | "llvm.mlir.poison" => {
                let r = Ops::result(body, op)?;
                if self.homes.reg(r).is_some() {
                    return self.write(r, ZERO);
                }
                for k in 0..SLOT / isa::WORD {
                    let m = self.slot(r, isa::WORD * k)?;
                    self.inst(isa::SD, &[A::R(g(ZERO)), m]);
                }
                self.reload(r)
            }
            "llvm.mul" => {
                let r = Ops::result(body, op)?;
                let (a, b) = (Ops::operand(body, op, 0)?, Ops::operand(body, op, 1)?);
                let (x, y) = (self.src(a, T[1], self.canonical(a)?)?, self.src(b, T[2], self.canonical(b)?)?);
                self.inst(isa::MULT, &[A::R(g(x)), A::R(g(y))]);
                let d = self.dst(r);
                self.inst(isa::MFLO, &[A::R(g(d))]);
                self.write(r, d)
            }
            "llvm.sdiv" | "llvm.udiv" | "llvm.srem" | "llvm.urem" => {
                let r = Ops::result(body, op)?;
                let signed = matches!(name, "llvm.sdiv" | "llvm.srem");
                let x = self.src(Ops::operand(body, op, 0)?, T[1], signed)?;
                let y = self.src(Ops::operand(body, op, 1)?, T[2], signed)?;
                self.inst(if signed { isa::SDIV } else { isa::UDIV }, &[A::R(g(x)), A::R(g(y))]);
                let d = self.dst(r);
                self.inst(if matches!(name, "llvm.sdiv" | "llvm.udiv") { isa::MFLO } else { isa::MFHI }, &[A::R(g(d))]);
                self.write(r, d)
            }
            "llvm.shl" | "llvm.lshr" | "llvm.ashr" => {
                let r = Ops::result(body, op)?;
                let a = Ops::operand(body, op, 0)?;
                let signed = name == "llvm.ashr" || self.canonical(a)?;
                let x = self.src(a, T[1], signed)?;
                let y = self.src(Ops::operand(body, op, 1)?, T[2], false)?;
                let i = match name {
                    "llvm.shl" => 0,
                    "llvm.lshr" => 1,
                    _ => 2,
                };
                let opcode = if self.bits(r)? > 32 { isa::SHIFTV[i] } else { isa::SHIFTV32[i] };
                let d = self.dst(r);
                self.inst(opcode, &[A::R(g(d)), A::R(g(x)), A::R(g(y))]);
                self.write(r, d)
            }
            "llvm.icmp" => self.icmp(op),
            "llvm.fcmp" => self.fcmp(op),
            "llvm.select" => {
                let r = Ops::result(body, op)?;
                let (c, t, e) = (Ops::operand(body, op, 0)?, Ops::operand(body, op, 1)?, Ops::operand(body, op, 2)?);
                if !self.mvt(r)?.is_float() {
                    let c = self.src(c, T[0], false)?;
                    self.read(e, T[1], self.canonical(e)?)?;
                    let t = self.src(t, T[2], self.canonical(t)?)?;
                    self.inst(isa::MOVN, &[A::R(g(T[1])), A::R(g(t)), A::R(g(c)), A::R(g(T[1]))]);
                    return self.write(r, T[1]);
                }
                self.read(c, T[0], false)?;
                self.flush(t)?;
                self.flush(e)?;
                let (rs, ts, es) = (self.frame.slot(r)?, self.frame.slot(t)?, self.frame.slot(e)?);
                for k in 0..SLOT / isa::WORD {
                    let at = isa::WORD * k;
                    let m = self.near(FP, es + at);
                    self.inst(isa::LD, &[A::R(g(T[1])), m]);
                    let m = self.near(FP, ts + at);
                    self.inst(isa::LD, &[A::R(g(T[2])), m]);
                    self.inst(isa::MOVN, &[A::R(g(T[1])), A::R(g(T[2])), A::R(g(T[0])), A::R(g(T[1]))]);
                    let m = self.near(FP, rs + at);
                    self.inst(isa::SD, &[A::R(g(T[1])), m]);
                }
                self.reload(r)
            }
            "llvm.zext" | "llvm.sext" | "llvm.trunc" | "llvm.ptrtoint" | "llvm.inttoptr" => {
                let r = Ops::result(body, op)?;
                self.read(Ops::operand(body, op, 0)?, T[0], name == "llvm.sext")?;
                self.write(r, T[0])
            }
            "llvm.bitcast" => {
                let (r, a) = (Ops::result(body, op)?, Ops::operand(body, op, 0)?);
                let (d, s) = (self.frame.slot(r)?, self.frame.slot(a)?);
                self.flush(a)?;
                self.move_slot(d, s);
                self.reload(r)
            }
            "llvm.sitofp" | "llvm.uitofp" => self.int_to_float(op, name == "llvm.sitofp"),
            "llvm.fptosi" | "llvm.fptoui" => self.float_to_int(op, name == "llvm.fptosi"),
            "llvm.load" => {
                let r = Ops::result(body, op)?;
                if !self.mvt(r)?.is_float() {
                    let p = self.src(Ops::operand(body, op, 0)?, T[1], false)?;
                    let d = self.dst(r);
                    self.inst(Self::load_op(self.bytes(r)?, self.canonical(r)?), &[A::R(g(d)), A::M(g(p), 0)]);
                    return self.write(r, d);
                }
                self.read(Ops::operand(body, op, 0)?, T[1], false)?;
                let (bytes, slot) = (self.bytes(r)?, self.frame.slot(r)?);
                self.copy(|s, k| s.near(FP, slot + k), |_, k| A::M(g(T[1]), k.into()), bytes);
                self.reload(r)
            }
            "llvm.store" => {
                let v = Ops::operand(body, op, 0)?;
                if !self.mvt(v)?.is_float() {
                    let p = self.src(Ops::operand(body, op, 1)?, T[1], false)?;
                    let x = self.src(v, T[0], false)?;
                    self.inst(Self::store_op(self.bytes(v)?), &[A::R(g(x)), A::M(g(p), 0)]);
                    return Ok(());
                }
                self.read(Ops::operand(body, op, 1)?, T[1], false)?;
                self.flush(v)?;
                let (bytes, slot) = (self.bytes(v)?, self.frame.slot(v)?);
                self.copy(|_, k| A::M(g(T[1]), k.into()), |s, k| s.near(FP, slot + k), bytes);
                Ok(())
            }
            "llvm.getelementptr" => {
                let r = Ops::result(body, op)?;
                let (base, index) = Ops::gep(body, op, isa::PTR)?;
                self.read(base, T[0], false)?;
                let t0 = A::R(g(T[0]));
                match index {
                    Index::Bytes(0) => {}
                    Index::Bytes(n) if simm(n) => {
                        self.inst(isa::ADDIU, &[t0, t0, A::I(n)]);
                    }
                    Index::Bytes(n) => {
                        self.li(T[1], n);
                        self.inst(isa::ADDU, &[t0, t0, A::R(g(T[1]))]);
                    }
                    Index::Scaled(i, shift) => {
                        self.read(i, T[1], true)?;
                        if shift > 0 {
                            self.shift(0, T[1], shift);
                        }
                        self.inst(isa::ADDU, &[t0, t0, A::R(g(T[1]))]);
                    }
                }
                self.write(r, T[0])
            }
            "llvm.alloca" => {
                let r = Ops::result(body, op)?;
                let Some(&at) = self.frame.allocas.get(&r) else {
                    // the stack lowered by the bytes rounded up to 16, the area past the outgoing arguments
                    self.read(Ops::operand(body, op, 0)?, T[1], false)?;
                    let t1 = A::R(g(T[1]));
                    self.inst(isa::ADDIU, &[t1, t1, A::I(15)]);
                    self.li(T[2], -16);
                    self.inst(isa::AND, &[t1, t1, A::R(g(T[2]))]);
                    self.inst(isa::SUBU, &[A::R(g(SP)), A::R(g(SP)), t1]);
                    self.inst(isa::ADDIU, &[A::R(g(T[0])), A::R(g(SP)), A::I(self.bottom.into())]);
                    return self.write(r, T[0]);
                };
                let t0 = A::R(g(T[0]));
                if simm(at.into()) {
                    self.inst(isa::ADDIU, &[t0, A::R(g(FP)), A::I(at.into())]);
                } else {
                    self.li(T[1], at.into());
                    self.inst(isa::ADDU, &[t0, A::R(g(FP)), A::R(g(T[1]))]);
                }
                self.write(r, T[0])
            }
            "llvm.call" => self.call(op),
            "llvm.mlir.addressof" => {
                let r = Ops::result(body, op)?;
                let sym = match body[op].get("global_name") {
                    Some(a) => String::from(crate::Attrs::as_symbol(&a)?),
                    None => return Err(Error("llvm.mlir.addressof without a symbol".into())),
                };
                let at = self.asm.here();
                if isa::WORD == 4 {
                    self.li(T[0], 0x1234_5678);
                    self.relocs.push(MachineReloc { offset: at, symbol: sym, kind: RelocKind::MipsHiLo });
                } else {
                    self.li(T[0], 0x1234_5678_9abc_def0);
                    self.relocs.push(MachineReloc { offset: at, symbol: sym, kind: RelocKind::MipsAbs64 });
                }
                self.write(r, T[0])
            }
            "llvm.intr.stacksave" => {
                let r = Ops::result(body, op)?;
                self.inst(isa::ADDU, &[A::R(g(T[0])), A::R(g(SP)), A::R(g(ZERO))]);
                self.write(r, T[0])
            }
            "llvm.intr.stackrestore" => {
                let p = self.src(Ops::operand(body, op, 0)?, T[0], false)?;
                self.inst(isa::ADDU, &[A::R(g(SP)), A::R(g(p)), A::R(g(ZERO))]);
                Ok(())
            }
            "llvm.fence" => {
                self.asm.word(0x0000_000f); // sync
                Ok(())
            }
            "llvm.intr.vastart" => {
                if !self.variadic {
                    return Err(Error("va_start in a function that is not variadic".into()));
                }
                let blocks = self.frame.blocks.clone();
                let types = body[blocks[0]].args.iter().map(|&v| self.mvt(v)).collect::<Result<Vec<_>, _>>()?;
                let ap = self.src(Ops::operand(body, op, 0)?, T[1], false)?;
                let off = named_bytes(&types);
                let m = self.near(FP, off);
                let A::M(base, d) = m else { unreachable!("a memory operand") };
                self.inst(isa::ADDIU, &[A::R(g(T[0])), A::R(base), A::I(d)]);
                self.inst(isa::SD, &[A::R(g(T[0])), A::M(g(ap), 0)]);
                Ok(())
            }
            "llvm.intr.threadlocal.address" => {
                // local-exec: `rdhwr $29` is the thread pointer, the variable at its offset from it
                let r = Ops::result(body, op)?;
                let sym = match body[op].get("global_name") {
                    Some(a) => String::from(crate::Attrs::as_symbol(&a)?),
                    None => return Err(Error("a thread-local address without a symbol".into())),
                };
                self.asm.word(0x7c00_e83b | T[1] << 16); // rdhwr $t1, $29
                let at = self.asm.here();
                self.inst(isa::LUI, &[A::R(g(T[0])), A::I(0)]);
                self.inst(isa::ADDIU, &[A::R(g(T[0])), A::R(g(T[0])), A::I(0)]);
                self.relocs.push(MachineReloc { offset: at, symbol: sym, kind: RelocKind::Tls });
                self.inst(isa::ADDU, &[A::R(g(T[0])), A::R(g(T[0])), A::R(g(T[1]))]);
                self.write(r, T[0])
            }
            "llvm.fpext" | "llvm.fptrunc" => {
                let (r, a) = (Ops::result(body, op)?, Ops::operand(body, op, 0)?);
                let ext = name == "llvm.fpext";
                let (from, to) = if ext { (Mvt::F32, Mvt::F64) } else { (Mvt::F64, Mvt::F32) };
                let x = self.fsrc(a, FT[1])?;
                self.inst(if ext { isa::CVT_DS } else { isa::CVT_SD }, &[A::R(freg(to, FT[0])), A::R(freg(from, x))]);
                self.fwrite(r, FT[0])
            }
            "llvm.inline_asm" => self.inline_asm(op),
            "llvm.br" => {
                let to = *body[op].successors().first().ok_or_else(|| Error("llvm.br without a successor".into()))?;
                let values: Vec<ValueId> = body[op].operands().iter().copied().collect();
                self.jump(&values, to, true)
            }
            "llvm.cond_br" => {
                let (c, [(t, tv), (e, ev)]) = Ops::cond_br(body, op)?;
                // To the true block's copies, past the false one's.
                let (branch, x, y) = match body.def_op(c).filter(|d| self.fused.contains(d)) {
                    Some(cmp) => self.compare_branch(cmp)?,
                    None => (isa::BNE, self.src(c, T[0], false)?, ZERO),
                };
                let ops = [A::R(g(x)), A::R(g(y)), A::I(0)];
                let at = self.branch(branch, &ops);
                self.jump(&ev, e, false)?;
                let rel = (self.asm.here() - at) as i64;
                if rel >= 1 << 17 {
                    return Err(Error("a branch's block arguments past 128 kilobytes".into()));
                }
                let ops = [A::R(g(x)), A::R(g(y)), A::I(rel)];
                let desc = branch.desc();
                let ops: Vec<A> = ops.iter().zip(desc.operands).map(|(&a, o)| match (a, o.class) {
                    (A::R(r), Some(c)) => A::R(Reg::of(c, r.code())),
                    (a, _) => a,
                }).collect();
                self.asm.put(at, branch, &ops);
                self.jump(&tv, t, true)
            }
            "llvm.return" => {
                // integers in `$v0`, `$v1`; floats in `$f0`, `$f2`
                let (mut ints, mut floats) = (0u32, 0u32);
                for v in body[op].operands().iter().copied().collect::<Vec<_>>() {
                    if self.mvt(v)?.is_float() {
                        self.fread(v, 2 * floats)?;
                        floats += 1;
                    } else {
                        self.read(v, V0 + ints, self.canonical(v)?)?;
                        ints += 1;
                    }
                }
                let w = i64::from(isa::WORD);
                for (r, at) in self.saved.clone() {
                    self.inst(isa::LD, &[A::R(g(r)), A::M(g(FP), at.into())]);
                }
                for (r, at) in self.fsaved.clone() {
                    self.inst(isa::LDC1, &[A::R(freg(Mvt::F64, r)), A::M(g(FP), at.into())]);
                }
                self.inst(isa::ADDU, &[A::R(g(SP)), A::R(g(FP)), A::R(g(ZERO))]);
                self.inst(isa::LD, &[A::R(g(RA)), A::M(g(SP), -w)]);
                self.inst(isa::LD, &[A::R(g(FP)), A::M(g(SP), -2 * w)]);
                if self.pad != 0 {
                    self.inst(isa::ADDIU, &[A::R(g(SP)), A::R(g(SP)), A::I(self.pad.into())]);
                }
                self.branch(isa::JR, &[A::R(g(RA))]);
                Ok(())
            }
            "llvm.unreachable" => {
                self.inst(Opcode::BREAK, &[A::I(0), A::I(0)]);
                Ok(())
            }
            other => Err(Error(format!("{other} is not supported"))),
        }
    }

    /// A node a pattern of the fast selector takes over registers, the narrower integers
    /// computed in 32 bits (as LLVM promotes them): `false` if none does.
    fn fast(&mut self, op: OpId, node: Isd) -> Result<bool, Error> {
        let body = self.body;
        let args: Vec<ValueId> = body[op].operands().iter().copied().collect();
        let (Some(&first), Some(&r)) = (args.first(), body[op].results.first()) else { return Ok(false) };
        if args.len() > 2 {
            return Ok(false);
        }
        let promote = |t: Mvt| if !t.is_float() && t.bits() < 32 { Mvt::I32 } else { t };
        let (vt, ret) = (promote(self.mvt(first)?), promote(self.mvt(r)?));
        let imm = if args.len() == 2 { Ops::constant(body, args[1]) } else { None };
        let kinds = if args.len() == 1 { Kinds::R } else { Kinds::Rr };
        let pick = imm.and_then(|i| Fast::find(FAST, node, vt, ret, Kinds::Ri, Some(i), ImmPred::holds)).map(|f| (f, imm));
        let Some((f, imm)) = pick.or_else(|| Fast::find(FAST, node, vt, ret, kinds, None, ImmPred::holds).map(|f| (f, None))) else {
            return Ok(false);
        };
        let FastEmit::Inst(mut opcode, class) = f.emit else { return Ok(false) };
        let desc = opcode.desc();
        if desc.encoding.is_none() || desc.outs != 1 || !f.copies.is_empty() {
            return Ok(false);
        }
        // `DSLL` and its kind shift by five bits; past 31, `MipsMCInstLower` takes `DSLL32`.
        let mut imm = imm;
        if let Some(i) = imm.filter(|&i| i >= 32)
            && let Some(&(_, big)) = isa::SHIFTS.iter().find(|(o, _)| *o == opcode)
        {
            opcode = big;
            imm = Some(i - 32);
        }
        let signed = matches!(node, Isd::Sra | Isd::Sdiv | Isd::SignExtend | Isd::SintToFp);
        let float = Class::FLOAT[class as usize];
        let d = if float { self.fhomes.reg(r).unwrap_or(FT[0]) } else { self.dst(r) };
        let mut ops = alloc::vec![A::R(if float { freg(ret, d) } else { g(d) })];
        for (n, &a) in f.args.iter().enumerate() {
            let o = desc.operands[1 + n];
            if o.kind != OperandKind::Reg {
                ops.push(A::I(imm.unwrap_or(0)));
                continue;
            }
            let v = args[usize::from(a)];
            if o.class.is_some_and(|c| Class::FLOAT[c as usize]) {
                let x = self.fsrc(v, FT[1 + n])?;
                ops.push(A::R(freg(self.mvt(v)?, x)));
            } else {
                let signed = signed || self.canonical(v)?;
                ops.push(A::R(g(self.src(v, T[1 + n], signed)?)));
            }
        }
        self.inst(opcode, &ops);
        // A 32-bit instruction's result is an `i32` as MIPS64 holds it, sign-extended.
        if float {
            self.fwrite(r, d)?;
        } else if self.bits(r)? >= 32 && class == Class::GPR32 || self.bits(r)? >= 8 * isa::WORD as u32 {
            self.put(r, d)?;
        } else {
            self.write(r, d)?;
        }
        Ok(true)
    }

    fn icmp(&mut self, op: OpId) -> Result<(), Error> {
        let body = self.body;
        let r = Ops::result(body, op)?;
        let p = Pred::of::<ICmpPredicate>(body, op)?;
        let signed = matches!(p, ICmpPredicate::Slt | ICmpPredicate::Sle | ICmpPredicate::Sgt | ICmpPredicate::Sge);
        let (a, b) = (Ops::operand(body, op, 0)?, Ops::operand(body, op, 1)?);
        // An `i32` of MIPS64 compares as it is held, sign-extended, whatever the predicate.
        let x = self.src(a, T[1], signed || self.canonical(a)?)?;
        let y = self.src(b, T[2], signed || self.canonical(b)?)?;
        let d = self.dst(r);
        let (t, x, y) = (A::R(g(d)), A::R(g(x)), A::R(g(y)));
        let less = if signed { isa::SLT } else { isa::SLTU };
        match p {
            ICmpPredicate::Eq => {
                self.inst(isa::XOR, &[t, x, y]);
                self.inst(isa::SLTIU, &[t, t, A::I(1)]);
            }
            ICmpPredicate::Ne => {
                self.inst(isa::XOR, &[t, x, y]);
                self.inst(isa::SLTU, &[t, A::R(g(ZERO)), t]);
            }
            ICmpPredicate::Slt | ICmpPredicate::Ult => {
                self.inst(less, &[t, x, y]);
            }
            ICmpPredicate::Sgt | ICmpPredicate::Ugt => {
                self.inst(less, &[t, y, x]);
            }
            ICmpPredicate::Sle | ICmpPredicate::Ule => {
                self.inst(less, &[t, y, x]);
                self.inst(isa::XORI, &[t, t, A::I(1)]);
            }
            ICmpPredicate::Sge | ICmpPredicate::Uge => {
                self.inst(less, &[t, x, y]);
                self.inst(isa::XORI, &[t, t, A::I(1)]);
            }
        }
        self.put(r, d)
    }

    /// The branch an `icmp` fused into its `llvm.cond_br` is, taken when the predicate holds:
    /// `beq` / `bne` of the operands, or of `slt` / `sltu` into `$t0` and `$zero`.
    fn compare_branch(&mut self, cmp: OpId) -> Result<(Opcode, u32, u32), Error> {
        let body = self.body;
        let p = Pred::of::<ICmpPredicate>(body, cmp)?;
        let signed = matches!(p, ICmpPredicate::Slt | ICmpPredicate::Sle | ICmpPredicate::Sgt | ICmpPredicate::Sge);
        let (a, b) = (Ops::operand(body, cmp, 0)?, Ops::operand(body, cmp, 1)?);
        let x = self.src(a, T[1], signed || self.canonical(a)?)?;
        let y = self.src(b, T[2], signed || self.canonical(b)?)?;
        let less = if signed { isa::SLT } else { isa::SLTU };
        let (t, xx, yy) = (A::R(g(T[0])), A::R(g(x)), A::R(g(y)));
        Ok(match p {
            ICmpPredicate::Eq => (isa::BEQ, x, y),
            ICmpPredicate::Ne => (isa::BNE, x, y),
            ICmpPredicate::Slt | ICmpPredicate::Ult | ICmpPredicate::Sge | ICmpPredicate::Uge => {
                self.inst(less, &[t, xx, yy]);
                (if matches!(p, ICmpPredicate::Slt | ICmpPredicate::Ult) { isa::BNE } else { isa::BEQ }, T[0], ZERO)
            }
            ICmpPredicate::Sgt | ICmpPredicate::Ugt | ICmpPredicate::Sle | ICmpPredicate::Ule => {
                self.inst(less, &[t, yy, xx]);
                (if matches!(p, ICmpPredicate::Sgt | ICmpPredicate::Ugt) { isa::BNE } else { isa::BEQ }, T[0], ZERO)
            }
        })
    }

    /// `MipsFastISel::selectFPCmp`: `c.cond.fmt` into `$fcc0`, and `1` cleared by `movf` (or
    /// `movt`, a condition the negation of one `c.cond` gives).
    fn fcmp(&mut self, op: OpId) -> Result<(), Error> {
        let body = self.body;
        let r = Ops::result(body, op)?;
        let pred = Pred::of::<FCmpPredicate>(body, op)?;
        // `c.cond`: f, un, eq, ueq, olt, ult, ole, ule (`isa::C_S` / `isa::C_D`'s order).
        let (cond, negate) = match pred {
            FCmpPredicate::False | FCmpPredicate::True => {
                self.li(T[0], i64::from(pred == FCmpPredicate::True));
                return self.write(r, T[0]);
            }
            FCmpPredicate::Oeq => (2, false),
            FCmpPredicate::Ogt => (7, true),
            FCmpPredicate::Oge => (5, true),
            FCmpPredicate::Olt => (4, false),
            FCmpPredicate::Ole => (6, false),
            FCmpPredicate::One => (3, true),
            FCmpPredicate::Ord => (1, true),
            FCmpPredicate::Ueq => (3, false),
            FCmpPredicate::Ugt => (6, true),
            FCmpPredicate::Uge => (4, true),
            FCmpPredicate::Ult => (5, false),
            FCmpPredicate::Ule => (7, false),
            FCmpPredicate::Une => (2, true),
            FCmpPredicate::Uno => (1, false),
        };
        let (a, b) = (Ops::operand(body, op, 0)?, Ops::operand(body, op, 1)?);
        let t = self.mvt(a)?;
        let (x, y) = (self.fsrc(a, FT[1])?, self.fsrc(b, FT[2])?);
        let c = if t == Mvt::F64 { isa::C_D[cond] } else { isa::C_S[cond] };
        let fcc = A::R(Reg::of(isa::FCC, 0));
        self.inst(c, &[fcc, A::R(freg(t, x)), A::R(freg(t, y))]);
        self.li(T[0], 1);
        let t0 = A::R(g(T[0]));
        self.inst(if negate { isa::MOVT } else { isa::MOVF }, &[t0, A::R(g(ZERO)), fcc, t0]);
        self.write(r, T[0])
    }

    /// `mtc1` (`dmtc1`) and `cvt.fmt.w` (`cvt.fmt.l`), from an integer extended to the word.
    fn int_to_float(&mut self, op: OpId, signed: bool) -> Result<(), Error> {
        let body = self.body;
        let (r, a) = (Ops::result(body, op)?, Ops::operand(body, op, 0)?);
        let to = self.mvt(r)?;
        self.read(a, T[0], signed)?;
        if !signed && self.bits(a)? >= 8 * isa::WORD as u32 {
            // the top bit set: half of it (the low bit kept, for the rounding), doubled
            let (src, dst) = (freg(if isa::WORD == 8 { Mvt::F64 } else { Mvt::F32 }, FT[0]), freg(to, FT[0]));
            let cvt = if to == Mvt::F64 { isa::CVT_D } else { isa::CVT_S };
            let (t0, t1, t2) = (A::R(g(T[0])), A::R(g(T[1])), A::R(g(T[2])));
            self.inst(isa::MTC1, &[A::R(src), t0]);
            self.inst(cvt, &[A::R(dst), A::R(src)]);
            self.inst(isa::SLT, &[t2, t0, A::R(g(ZERO))]);
            let at = self.branch(isa::BEQ, &[t2, A::R(g(ZERO)), A::I(0)]);
            self.inst(isa::ADDU, &[t1, t0, A::R(g(ZERO))]);
            self.shift(1, T[1], 1);
            self.inst(isa::ANDI, &[t2, t0, A::I(1)]);
            self.inst(isa::OR, &[t1, t1, t2]);
            self.inst(isa::MTC1, &[A::R(src), t1]);
            self.inst(cvt, &[A::R(dst), A::R(src)]);
            self.inst(if to == Mvt::F64 { isa::FADD_D } else { isa::FADD_S }, &[A::R(dst), A::R(dst), A::R(dst)]);
            self.patch_branch(at, isa::BEQ, &[t2, A::R(g(ZERO)), A::I(0)], 2)?;
            return self.fwrite(r, FT[0]);
        }
        let (src, dst) = (freg(if isa::WORD == 8 { Mvt::F64 } else { Mvt::F32 }, FT[0]), freg(to, FT[0]));
        self.inst(isa::MTC1, &[A::R(src), A::R(g(T[0]))]);
        self.inst(if to == Mvt::F64 { isa::CVT_D } else { isa::CVT_S }, &[A::R(dst), A::R(src)]);
        self.fwrite(r, FT[0])
    }

    /// `trunc.w.fmt` (`trunc.l.fmt`) and `mfc1` (`dmfc1`).
    fn float_to_int(&mut self, op: OpId, signed: bool) -> Result<(), Error> {
        let body = self.body;
        let (r, a) = (Ops::result(body, op)?, Ops::operand(body, op, 0)?);
        let from = self.mvt(a)?;
        let x = self.fsrc(a, FT[1])?;
        let int = freg(if isa::WORD == 8 { Mvt::F64 } else { Mvt::F32 }, FT[0]);
        if !signed && self.bits(r)? >= 8 * isa::WORD as u32 {
            // 2^(n-1) and up: converted less 2^(n-1), the top bit set again
            let n = 8 * isa::WORD as u32;
            let (fx, c) = (freg(from, x), freg(from, FT[2]));
            let trunc = if from == Mvt::F64 { isa::TRUNC_D } else { isa::TRUNC_S };
            self.li(T[0], 1i64 << (n - 2));
            self.inst(isa::MTC1, &[A::R(int), A::R(g(T[0]))]);
            self.inst(if from == Mvt::F64 { isa::CVT_D } else { isa::CVT_S }, &[A::R(c), A::R(int)]);
            self.inst(if from == Mvt::F64 { isa::FADD_D } else { isa::FADD_S }, &[A::R(c), A::R(c), A::R(c)]);
            self.inst(trunc, &[A::R(int), A::R(fx)]);
            self.inst(isa::MFC1, &[A::R(g(T[0])), A::R(int)]);
            let fcc = A::R(Reg::of(isa::FCC, 0));
            self.inst(if from == Mvt::F64 { isa::C_D[6] } else { isa::C_S[6] }, &[fcc, A::R(c), A::R(fx)]);
            let d = freg(from, FT[0]);
            self.inst(if from == Mvt::F64 { isa::FSUB_D } else { isa::FSUB_S }, &[A::R(d), A::R(fx), A::R(c)]);
            self.inst(trunc, &[A::R(int), A::R(d)]);
            self.inst(isa::MFC1, &[A::R(g(T[1])), A::R(int)]);
            self.li(T[2], i64::MIN >> (64 - n));
            self.inst(isa::XOR, &[A::R(g(T[1])), A::R(g(T[1])), A::R(g(T[2]))]);
            let t0 = A::R(g(T[0]));
            self.inst(isa::MOVT, &[t0, A::R(g(T[1])), fcc, t0]);
            return self.write(r, T[0]);
        }
        self.inst(if from == Mvt::F64 { isa::TRUNC_D } else { isa::TRUNC_S }, &[A::R(int), A::R(freg(from, x))]);
        self.inst(isa::MFC1, &[A::R(g(T[0])), A::R(int)]);
        self.write(r, T[0])
    }

    /// A call by its absolute address in `$t9` (`lui` / `addiu`, or the six instructions of a
    /// 64-bit address), the arguments where `CC_MipsO32` / `CC_MipsN` puts them.
    fn call(&mut self, op: OpId) -> Result<(), Error> {
        let body = self.body;
        let callee = Template::callee(body, op).map(String::from);
        let all: Vec<ValueId> = body[op].operands().iter().copied().collect();
        let (target, args) = if callee.is_some() { (None, all) } else { (Some(all[0]), all[1..].to_vec()) };
        let types = args.iter().map(|&v| self.mvt(v)).collect::<Result<Vec<_>, _>>()?;
        let fixed = match body[op].get("legal.fixed") {
            Some(a) => usize::try_from(crate::Attrs::as_int(&a)?).unwrap_or(0) - usize::from(target.is_some()),
            None => args.len(),
        };
        // The stack arguments first: they go through `$t0`.., which on n64 are `$a4`..`$a6`.
        let mut locs: Vec<(ValueId, Mvt, Loc)> = args.iter().zip(&types).zip(assign(&types, fixed)).map(|((&v, &t), l)| (v, t, l)).collect();
        locs.sort_by_key(|&(.., l)| !matches!(l, Loc::Stack(_)));
        for (v, t, loc) in locs {
            match loc {
                Loc::Gpr(r) => {
                    if t.is_float() {
                        // a float's bits (in its slot)
                        self.flush(v)?;
                        let m = self.slot(v, 0)?;
                        self.inst(if t == Mvt::F64 { isa::LD } else { isa::LW }, &[A::R(g(r)), m]);
                    } else {
                        self.read(v, r, self.canonical(v)?)?
                    }
                }
                Loc::Pair(r) => {
                    self.flush(v)?;
                    for k in 0..2 {
                        let m = self.slot(v, 4 * k)?;
                        self.inst(isa::LW, &[A::R(g(r + k as u32)), m]);
                    }
                }
                Loc::Fpr(r) => self.fread(v, r)?,
                Loc::Stack(o) => {
                    let slot = self.frame.slot(v)?;
                    if t.is_float() || isa::WORD == 4 {
                        self.flush(v)?;
                        let bytes = if t == Mvt::F64 { 8 } else { 4 };
                        self.copy(|_, k| A::M(g(SP), (o + k).into()), |s, k| s.near(FP, slot + k), bytes);
                    } else {
                        self.read(v, T[0], self.canonical(v)?)?;
                        self.inst(isa::SD, &[A::R(g(T[0])), A::M(g(SP), o.into())]);
                    }
                }
            }
        }
        let at = self.asm.here();
        match (callee, target) {
            (Some(callee), _) if isa::WORD == 4 => {
                self.li(T9, 0x1234_5678);
                self.relocs.push(MachineReloc { offset: at, symbol: callee, kind: RelocKind::MipsHiLo });
            }
            (Some(callee), _) => {
                self.li(T9, 0x1234_5678_9abc_def0);
                self.relocs.push(MachineReloc { offset: at, symbol: callee, kind: RelocKind::MipsAbs64 });
            }
            (None, Some(t)) => self.read(t, T9, false)?,
            (None, None) => return Err(Error("a call without a callee".into())),
        }
        self.branch(isa::JALR, &[A::R(g(RA)), A::R(g(T9))]);
        // integers from `$v0`, `$v1`, floats from `$f0`, `$f2`: the last first (`$v1` may be a home)
        let results: Vec<ValueId> = body[op].results.iter().copied().collect();
        let mut places = Vec::new();
        let (mut ints, mut floats) = (0u32, 0u32);
        for &r in &results {
            if self.mvt(r)?.is_float() {
                places.push((r, true, 2 * floats));
                floats += 1;
            } else {
                places.push((r, false, V0 + ints));
                ints += 1;
            }
        }
        for (r, float, reg) in places.into_iter().rev() {
            if float {
                self.fwrite(r, reg)?;
            } else {
                self.write(r, reg)?;
            }
        }
        Ok(())
    }

    /// Block arguments copied (`Homes::copies`), then `b to`, unless `last` (the block's last
    /// instruction) and `to` comes next.
    fn jump(&mut self, values: &[ValueId], to: BlockId, last: bool) -> Result<(), Error> {
        let moves = Ops::moves(self.body, values, to)?;
        let (fmoves, imoves): (Vec<_>, Vec<_>) = moves.iter().copied().partition(|&(s, _)| self.mvt(s).is_ok_and(|t| t.is_float()));
        // A float through `$f0` (its slot if `O3` gives it no register), an integer through `$t0`
        // as its register holds it: the two kinds of homes apart.
        let mut steps = self.homes.copies(&self.frame, &imoves)?;
        steps.extend(self.fhomes.copies(&self.frame, &fmoves)?);
        for step in steps {
            match step {
                Step::Copy(s, d) if self.mvt(s)?.is_float() => {
                    let x = self.fsrc(s, FT[0])?;
                    self.fwrite(d, x)?;
                }
                Step::Copy(s, d) => {
                    let x = self.src(s, T[0], self.canonical(s)?)?;
                    self.put(d, x)?;
                }
                Step::Stash(s, k) => {
                    let at = self.frame.scratch + SLOT * k as i32;
                    let t = self.mvt(s)?;
                    if t.is_float() {
                        let x = self.fsrc(s, FT[0])?;
                        let m = self.near(FP, at);
                        self.inst(if t == Mvt::F64 { isa::SDC1 } else { Opcode::SWC1 }, &[A::R(freg(t, x)), m]);
                    } else {
                        let x = self.src(s, T[0], self.canonical(s)?)?;
                        let m = self.near(FP, at);
                        self.inst(isa::SD, &[A::R(g(x)), m]);
                    }
                }
                Step::Unstash(k, d) => {
                    let at = self.frame.scratch + SLOT * k as i32;
                    let t = self.mvt(d)?;
                    if t.is_float() {
                        let m = self.near(FP, at);
                        self.inst(if t == Mvt::F64 { isa::LDC1 } else { Opcode::LWC1 }, &[A::R(freg(t, FT[0])), m]);
                        self.fwrite(d, FT[0])?;
                    } else {
                        let m = self.near(FP, at);
                        self.inst(isa::LD, &[A::R(g(T[0])), m]);
                        self.put(d, T[0])?;
                    }
                }
            }
        }
        if last && self.next == Some(to) {
            return Ok(());
        }
        let ops = alloc::vec![A::R(g(ZERO)), A::R(g(ZERO)), A::I(0)];
        let at = self.branch(isa::BEQ, &ops);
        self.fixups.push((at, isa::BEQ, ops, 2, to));
        Ok(())
    }

    /// The branch at `at` (`op` with `ops`, its distance the `i`th) to here.
    fn patch_branch(&mut self, at: usize, op: Opcode, ops: &[A], i: usize) -> Result<(), Error> {
        let rel = (self.asm.here() - at) as i64;
        if rel >= 1 << 17 {
            return Err(Error("a branch past 128 kilobytes".into()));
        }
        let mut ops = ops.to_vec();
        ops[i] = A::I(rel);
        let desc = op.desc();
        let ops: Vec<A> = ops
            .iter()
            .zip(desc.operands)
            .map(|(&a, o)| match (a, o.class) {
                (A::R(r), Some(c)) => A::R(Reg::of(c, r.code())),
                (a, _) => a,
            })
            .collect();
        self.asm.put(at, op, &ops);
        Ok(())
    }

    /// `asm` with register operands (`=r` / `r`): each in `$t0`.. in turn, `$N` / `%N` named by
    /// it, the text assembled as the three-register `addu`, `subu`, `and`, `or`, `xor` and `move`
    /// (the rest of an assembler is M6's).
    fn inline_asm(&mut self, op: OpId) -> Result<(), Error> {
        let body = self.body;
        let text = body[op].get_str("asm_string").unwrap_or_default();
        let constraints = body[op].get_str("constraints").unwrap_or_default();
        let ins: Vec<ValueId> = body[op].operands().iter().copied().collect();
        let outs: Vec<ValueId> = body[op].results.iter().copied().collect();
        let (mut n, mut nout) = (0usize, 0usize);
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
        if n > T.len() || nout != outs.len() || n - nout != ins.len() {
            return Err(Error("an asm whose constraints do not match its operands".into()));
        }
        for (i, &v) in ins.iter().enumerate() {
            self.read(v, T[nout + i], self.canonical(v)?)?;
        }
        let mut text = text.replace("\\0A", "\n").replace("\\09", " ");
        for i in (0..n).rev() {
            text = text.replace(&format!("${{{i}}}"), &format!("$r{}", T[i])).replace(&format!("${i}"), &format!("$r{}", T[i]));
        }
        let reg = |s: &str| -> Result<u32, Error> { s.trim().strip_prefix("$r").and_then(|n| n.parse().ok()).ok_or_else(|| Error(format!("the asm operand {s:?} is not a register"))) };
        for line in text.split(['\n', ';']).map(str::trim).filter(|l| !l.is_empty()) {
            let (mnemonic, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            let operands: Vec<&str> = rest.split(',').map(str::trim).collect();
            match (mnemonic, operands.as_slice()) {
                ("move", [d, s]) => {
                    let (d, s) = (reg(d)?, reg(s)?);
                    self.inst(isa::ADDU, &[A::R(g(d)), A::R(g(s)), A::R(g(ZERO))]);
                }
                (m, [d, a, b]) => {
                    let o = match m {
                        "addu" | "daddu" => isa::ADDU,
                        "subu" | "dsubu" => isa::SUBU,
                        "and" => isa::AND,
                        "or" => isa::OR,
                        "xor" => isa::XOR,
                        _ => return Err(Error(format!("the asm instruction {line:?} is not supported"))),
                    };
                    self.inst(o, &[A::R(g(reg(d)?)), A::R(g(reg(a)?)), A::R(g(reg(b)?))]);
                }
                _ => return Err(Error(format!("the asm instruction {line:?} is not supported"))),
            }
        }
        for (i, &r) in outs.iter().enumerate() {
            self.write(r, T[i])?;
        }
        Ok(())
    }
}
