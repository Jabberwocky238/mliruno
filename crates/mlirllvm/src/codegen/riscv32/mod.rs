//! RV32I machine code from legalized LLVM IR (`lir`), selected as LLVM's fast instruction selector does: the patterns of one node and their instructions are `isel.gen.rs` (`scripts/isel.py`,
//! from LLVM's `RISCV` TableGen for RV32I: no `M`, no `F`); the rest (memory, compares, branches,
//! calls and the `ilp32` convention) is here, and the encoding is `encode.rs`.
//!
//! At `Optimism::O0` every value lives in a frame slot (`machine::Frame`); from `O1` an integer
//! lives in one of `s1`..`s11` where the allocation (`machine::Homes`) gives it one (from `O2`
//! also `t3`..`t5` if no call crosses it); from `O2` a constant is put where it is read and an
//! `icmp` only its branch reads is that branch (`blt`, `bgeu`, ...). Without `M`, a multiplication or a
//! division is LLVM's libcall (`__mulsi3`, `__divsi3`, ...); without `F`, floats are not supported,
//! nor are integers wider than 32 bits.

mod encode;
#[path = "isel.gen.rs"]
#[allow(clippy::upper_case_acronyms, clippy::enum_variant_names, reason = "the names are LLVM's (opcodes, registers, classes), as its TableGen spells them")]
mod isel;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::lir::{ArgAbi, BlockId, Function, InstId, Op, Val};
use super::machine::{Fast, FastEmit, Frame, Func, Homes, Index, Isd, Kinds, OperandKind, Ops, Optimism, Pools, SLOT, Step, Template, fused_compares, is_call};
use super::{Emit, Insts, MachineCode, MachineReloc, Mvt, NoInsts, Operand, RelocKind, Words};
use crate::ir::{BinOp, CastOp, Error, IPred};
use encode::{A, Asm};
use isel::{FAST, ImmPred, Opcode, Reg};

const PTR: Mvt = Mvt::I32;

/// RV32I code (`ilp32`): LLVM's fast selector, its values in registers from `O1`; the
/// instructions plugins bring encoded by `insts`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Riscv32Emit<I = NoInsts> {
    pub optimism: Optimism,
    pub insts: I,
}

impl<I: Insts + Sync> Emit for Riscv32Emit<I> {
    fn emit<X: moremath::Executor + Sync>(&self, fs: &[Function], x: &X) -> Result<Vec<MachineCode>, Error> {
        Ops::codes(fs, x, &|f| code(f, self.optimism, &self.insts))
    }
}

fn code<I: Insts>(f: &Function, optimism: Optimism, insts: &I) -> Result<MachineCode, Error> {
    let func = Func::new(f);
    let name = f.name.clone();
    let at = |e: Error| Error(format!("riscv32: @{name}: {}", e.0));
    let mut lower = Lower::new(&func, optimism, insts).map_err(at)?;
    lower.function().map_err(at)?;
    Ok(MachineCode { name: name.clone(), bytes: lower.asm.bytes, relocs: lower.relocs })
}

impl Riscv32Emit {
    /// Every instruction the selector emits, each encoded once with sample operands: the LLVM
    /// instruction a disassembler should read back and the bytes.
    pub fn encodings() -> Vec<(String, Vec<u8>)> {
        Opcode::ALL
            .iter()
            .filter(|op| op.desc().encoding.is_some())
            .map(|&op| {
                let mut asm = Asm::default();
                asm.inst(op, &op.sample());
                (op.name().to_string(), asm.bytes)
            })
            .collect()
    }
}

impl Opcode {
    /// Registers past the first eight of each class, an immediate every field takes.
    fn sample(self) -> Vec<A> {
        let desc = self.desc();
        desc.operands
            .iter()
            .enumerate()
            .map(|(i, o)| match (o.kind, o.class) {
                (OperandKind::Reg, Some(c)) => {
                    let m = isel::Class::MEMBERS[c as usize];
                    A::R(m[(i + 9) % m.len()])
                }
                (OperandKind::PcRel, _) => A::I(0x40),
                _ => A::I(0x12),
            })
            .collect()
    }
}

impl ImmPred {
    fn holds(self, v: i64) -> bool {
        match self {
            ImmPred::Simm12Lo => Simm::fits(v),
            ImmPred::Uimmlog2xlen => (0..32).contains(&v),
        }
    }
}

/// A 12-bit signed immediate (`addi`, a load's offset).
struct Simm;

impl Simm {
    fn fits(v: i64) -> bool {
        (-2048..2048).contains(&v)
    }
}

const ZERO: Reg = Reg::X0;
const RA: Reg = Reg::X1;
const SP: Reg = Reg::X2;
const FP: Reg = Reg::X8;
/// What one op computes in: the result and two operands.
const T: [Reg; 3] = [Reg::X5, Reg::X6, Reg::X7];
/// The address of a slot too far from the frame pointer for an offset.
const FAR: Reg = Reg::X31;
const ARGS: [Reg; 8] = [Reg::X10, Reg::X11, Reg::X12, Reg::X13, Reg::X14, Reg::X15, Reg::X16, Reg::X17];

/// The stack offset of each argument word past `a7` (`None` for one in a register) and the area's
/// bytes: the ilp32 psABI puts a two-word scalar (an `i64`, a `double`) that starts on the stack
/// at an 8-aligned offset; a composite's words are 4-aligned.
fn stack_offsets(abi: &[ArgAbi], n: usize) -> (Vec<Option<i32>>, i32) {
    let (mut out, mut at) = (Vec::with_capacity(n), 0);
    for i in 0..n {
        if i < ARGS.len() {
            out.push(None);
            continue;
        }
        if let Some(a) = abi.get(i) {
            let first = i == 0 || abi.get(i - 1).map(|p| p.group) != Some(a.group);
            if first && !a.has(ArgAbi::COMPOSITE) && a.align >= 8 {
                at = (at + 7) & !7;
            }
        }
        out.push(Some(at));
        at += 4;
    }
    (out, at)
}
/// The frame pointer and return address, saved at the frame's top.
const SAVED: i32 = 16;
/// The registers values live in from `O1`: `s1`..`s11`, which a call keeps.
const POOL: [Reg; 11] = [Reg::X9, Reg::X18, Reg::X19, Reg::X20, Reg::X21, Reg::X22, Reg::X23, Reg::X24, Reg::X25, Reg::X26, Reg::X27];
/// And from `O2`, for a value no call crosses: `t3`..`t5`, which the lowering leaves alone.
const CLOBBERED: [Reg; 3] = [Reg::X28, Reg::X29, Reg::X30];

struct Lower<'b, 'a, I> {
    /// The instructions plugins bring.
    insts: &'b I,
    f: &'b Func<'a>,
    asm: Asm,
    frame: Frame,
    /// The values in registers (each zero-extended from its width), and the saved registers' offsets.
    homes: Homes<Reg>,
    saved: Vec<(Reg, i32)>,
    optimism: Optimism,
    /// The `icmp`s each lowered as part of the branch after it (`O2`).
    fused: BTreeSet<InstId>,
    blocks: BTreeMap<BlockId, usize>,
    /// The block after the one being lowered, which its last jump falls through to.
    next: Option<BlockId>,
    /// A jump's instruction, its operands, the one that is the distance, and its target.
    fixups: Vec<(usize, Opcode, Vec<A>, usize, BlockId)>,
    relocs: Vec<MachineReloc>,
    variadic: bool,
    /// A variadic function's register save area (`a0`..`a7`, below the caller's stack
    /// arguments), which its prologue lowers the stack by first; or 0.
    pad: i32,
    /// The outgoing argument area at the stack pointer, rounded up to 16: a dynamic `alloca` is past it.
    bottom: i32,
    /// What the legalizer says of the parameters (`legal.params`).
    params: Vec<ArgAbi>,
}

/// The thread pointer.
const TP: Reg = Reg::X4;
/// A variadic function's register save area: eight words.
const VA_PAD: i32 = 32;

impl<'b, 'a, I: Insts> Lower<'b, 'a, I> {
    fn new(func: &'b Func<'a>, optimism: Optimism, insts: &'b I) -> Result<Self, Error> {
        // A multiplication or a division is a call too (a libcall).
        let calls_at = |op: InstId| is_call(func, op) || libcall(func.op(op)).is_some();
        let pools = Pools { kept: &POOL, clobbered: &CLOBBERED, calls_at: &calls_at };
        let fits = |v| Ops::mvt(func, v, PTR).is_ok_and(|t| !t.is_float()) && Self::remat_of(func, optimism, v).is_none();
        let homes = Homes::of(func, optimism, pools, fits)?;
        let fused = if optimism.o2() { fused_compares(func) } else { BTreeSet::new() };
        let saved: Vec<(Reg, i32)> = homes.saved.iter().enumerate().map(|(k, &r)| (r, -SAVED - 4 * (k as i32 + 1))).collect();
        let top = SAVED + (4 * saved.len() as i32 + 7) / 8 * 8;
        let mut bottom = 0;
        for &block in &func.layout {
            for &op in func.insts_of(block) {
                if let Op::Call { abi, .. } = func.op(op) {
                    bottom = bottom.max(stack_offsets(abi, func.args(op).len()).1);
                }
            }
        }
        let frame = Frame::of(func, top, bottom, 0)?;
        let variadic = func.variadic;
        let pad = if variadic { VA_PAD } else { 0 };
        Ok(Lower { insts, f: func, asm: Asm::default(), frame, homes, saved, optimism, fused, blocks: BTreeMap::new(), next: None, fixups: Vec::new(), relocs: Vec::new(), variadic, pad, bottom: (bottom + 15) & !15, params: func.params.clone() })
    }

    /// The constant `v` is, if `O2` puts it where it is read instead of anywhere.
    fn remat_of(func: &Func<'_>, optimism: Optimism, v: Val) -> Option<i64> {
        let def = func.def_of(v)?;
        (optimism.o2() && matches!(func.op(def), Op::Int(_))).then(|| Ops::constant(func, v)).flatten()
    }

    fn remat(&self, v: Val) -> Option<i64> {
        Self::remat_of(self.f, self.optimism, v)
    }

    fn inst(&mut self, op: Opcode, ops: &[A]) -> usize {
        self.asm.inst(op, ops)
    }

    fn mvt(&self, v: Val) -> Result<Mvt, Error> {
        let t = Ops::mvt(self.f, v, PTR)?;
        if t.is_float() {
            return Err(Error("floats need the F extension, which RV32I has not".into()));
        }
        Ok(t)
    }

    /// `rd = v` (`li`): `addi`, or `lui` and `addi`.
    fn li(&mut self, rd: Reg, v: i64) {
        let v = i64::from(v as i32);
        if Simm::fits(v) {
            self.inst(Opcode::ADDI, &[A::R(rd), A::R(ZERO), A::I(v)]);
            return;
        }
        let hi = ((v + 0x800) >> 12) & 0xfffff;
        let lo = i64::from((v as i32).wrapping_sub((hi << 12) as i32));
        self.inst(Opcode::LUI, &[A::R(rd), A::I(hi)]);
        if lo != 0 {
            self.inst(Opcode::ADDI, &[A::R(rd), A::R(rd), A::I(lo)]);
        }
    }

    /// `base + off` as a register and an offset an instruction takes.
    fn near(&mut self, base: Reg, off: i32) -> (Reg, i64) {
        if Simm::fits(off.into()) {
            return (base, off.into());
        }
        self.li(FAR, off.into());
        self.inst(Opcode::ADD, &[A::R(FAR), A::R(FAR), A::R(base)]);
        (FAR, 0)
    }

    /// `v` into `r`, zero-extended (or sign-extended, `signed`) from its width.
    fn read(&mut self, v: Val, r: Reg, signed: bool) -> Result<(), Error> {
        self.mvt(v)?;
        let bits = Ops::bits(self.f, v, PTR)?;
        if let Some(c) = self.remat(v) {
            // Sign-extended from its width already.
            self.li(r, if signed || bits >= 32 { c } else { c & ((1 << bits) - 1) });
            return Ok(());
        }
        if let Some(h) = self.homes.reg(v) {
            if h != r {
                self.inst(Opcode::ADDI, &[A::R(r), A::R(h), A::I(0)]);
            }
            if signed && bits < 32 {
                self.sext(r, bits);
            }
            return Ok(());
        }
        let (base, off) = self.near(FP, self.frame.slot(v)?);
        let load = match (bits, signed) {
            (..=8, true) => Opcode::LB,
            (..=8, false) => Opcode::LBU,
            (..=16, true) => Opcode::LH,
            (..=16, false) => Opcode::LHU,
            _ => Opcode::LW,
        };
        self.inst(load, &[A::R(r), A::R(base), A::I(off)]);
        if signed && !matches!(bits, 8 | 16 | 32) {
            self.sext(r, bits);
        }
        Ok(())
    }

    /// The register `v` is read from as `read` gives it: its own, or `temp` it is read into.
    fn src(&mut self, v: Val, temp: Reg, signed: bool) -> Result<Reg, Error> {
        if self.remat(v) == Some(0) {
            return Ok(ZERO);
        }
        match self.homes.reg(v) {
            Some(h) if !signed || Ops::bits(self.f, v, PTR)? >= 32 => Ok(h),
            _ => self.read(v, temp, signed).map(|()| temp),
        }
    }

    /// The register a result is computed in: its own, or `T[0]`.
    fn dst(&self, v: Val) -> Reg {
        self.homes.reg(v).unwrap_or(T[0])
    }

    fn sext(&mut self, r: Reg, bits: u32) {
        let n = i64::from(32 - bits);
        self.inst(Opcode::SLLI, &[A::R(r), A::R(r), A::I(n)]);
        self.inst(Opcode::SRAI, &[A::R(r), A::R(r), A::I(n)]);
    }

    /// The result `v` from `r`: its bits past the width cleared, stored at the width.
    fn write(&mut self, v: Val, r: Reg) -> Result<(), Error> {
        self.mvt(v)?;
        let bits = Ops::bits(self.f, v, PTR)?;
        if let Some(h) = self.homes.reg(v) {
            if bits >= 32 || r == ZERO {
                if h != r {
                    self.inst(Opcode::ADDI, &[A::R(h), A::R(r), A::I(0)]);
                }
            } else if bits < 12 {
                self.inst(Opcode::ANDI, &[A::R(h), A::R(r), A::I((1 << bits) - 1)]);
            } else {
                let n = i64::from(32 - bits);
                self.inst(Opcode::SLLI, &[A::R(h), A::R(r), A::I(n)]);
                self.inst(Opcode::SRLI, &[A::R(h), A::R(h), A::I(n)]);
            }
            return Ok(());
        }
        if !matches!(bits, 8 | 16 | 32) && r != ZERO {
            if bits < 12 {
                self.inst(Opcode::ANDI, &[A::R(r), A::R(r), A::I((1 << bits) - 1)]);
            } else {
                let n = i64::from(32 - bits);
                self.inst(Opcode::SLLI, &[A::R(r), A::R(r), A::I(n)]);
                self.inst(Opcode::SRLI, &[A::R(r), A::R(r), A::I(n)]);
            }
        }
        let (base, off) = self.near(FP, self.frame.slot(v)?);
        let store = match bits {
            ..=8 => Opcode::SB,
            9..=16 => Opcode::SH,
            _ => Opcode::SW,
        };
        self.inst(store, &[A::R(r), A::R(base), A::I(off)]);
        Ok(())
    }

    /// The result `v` from `r`, which holds it as its register would (no bits past its width).
    fn put(&mut self, v: Val, r: Reg) -> Result<(), Error> {
        match self.homes.reg(v) {
            Some(h) if h != r => {
                self.inst(Opcode::ADDI, &[A::R(h), A::R(r), A::I(0)]);
                Ok(())
            }
            Some(_) => Ok(()),
            None => self.write(v, r),
        }
    }

    /// `sp += by`.
    fn bump(&mut self, by: i64) {
        if by == 0 {
            return;
        }
        if Simm::fits(by) {
            self.inst(Opcode::ADDI, &[A::R(SP), A::R(SP), A::I(by)]);
        } else {
            self.li(T[0], by);
            self.inst(Opcode::ADD, &[A::R(SP), A::R(SP), A::R(T[0])]);
        }
    }

    fn function(&mut self) -> Result<(), Error> {
        let func = self.f;
        if self.pad != 0 {
            self.inst(Opcode::ADDI, &[A::R(SP), A::R(SP), A::I(-i64::from(self.pad))]);
            for (k, &r) in ARGS.iter().enumerate() {
                self.inst(Opcode::SW, &[A::R(r), A::R(SP), A::I(4 * k as i64)]);
            }
        }
        self.inst(Opcode::ADDI, &[A::R(SP), A::R(SP), A::I(-i64::from(SAVED))]);
        self.inst(Opcode::SW, &[A::R(RA), A::R(SP), A::I(12)]);
        self.inst(Opcode::SW, &[A::R(FP), A::R(SP), A::I(8)]);
        self.inst(Opcode::ADDI, &[A::R(FP), A::R(SP), A::I(SAVED.into())]);
        self.bump(-i64::from(self.frame.size - SAVED));
        for (r, at) in self.saved.clone() {
            self.inst(Opcode::SW, &[A::R(r), A::R(FP), A::I(at.into())]);
        }
        let blocks = self.frame.blocks.clone();
        let params: Vec<Val> = func.blk(blocks[0]).params.to_vec();
        let (offsets, _) = stack_offsets(&self.params, params.len());
        for (i, &p) in params.iter().enumerate() {
            match ARGS.get(i) {
                Some(&r) => self.write(p, r)?,
                None => {
                    // past the register save area, if any: the caller's stack arguments
                    let (b, o) = self.near(FP, self.pad + offsets[i].unwrap_or(0));
                    self.inst(Opcode::LW, &[A::R(T[0]), A::R(b), A::I(o)]);
                    self.write(p, T[0])?;
                }
            }
        }
        for (i, &block) in blocks.iter().enumerate() {
            self.next = blocks.get(i + 1).copied();
            self.blocks.insert(block, self.asm.here());
            for &op in func.insts_of(block) {
                self.op(op)?;
            }
        }
        for (at, op, mut ops, i, block) in core::mem::take(&mut self.fixups) {
            let rel = self.blocks[&block] as i64 - at as i64;
            if op == Opcode::JAL && !(-(1 << 20)..1 << 20).contains(&rel) {
                return Err(Error("a jump past a megabyte".into()));
            }
            ops[i] = A::I(rel);
            self.asm.put(at, op, &ops);
        }
        Ok(())
    }

    fn op(&mut self, op: InstId) -> Result<(), Error> {
        let func = self.f;
        let kind = func.op(op);
        // A constant put where it is read, a compare lowered with its branch.
        if self.fused.contains(&op) || matches!(kind, Op::Int(_)) && func.result(op).is_some_and(|r| self.remat(r).is_some()) {
            return Ok(());
        }
        if let Some(node) = Isd::of(kind)
            && self.fast(op, node)?
        {
            return Ok(());
        }
        match kind {
            Op::Int(_) => {
                let r = Ops::result(func, op)?;
                self.mvt(r)?;
                let v = Ops::constant(func, r).ok_or_else(|| Error("a constant not an integer".into()))?;
                let d = self.dst(r);
                self.li(d, v);
                self.write(r, d)
            }
            Op::Zero | Op::Undef => self.write(Ops::result(func, op)?, ZERO),
            &Op::Bin(b @ (BinOp::Mul | BinOp::SDiv | BinOp::UDiv | BinOp::SRem | BinOp::URem), _) => self.libcall(op, b),
            &Op::Bin(b @ (BinOp::Shl | BinOp::LShr | BinOp::AShr), _) => {
                let r = Ops::result(func, op)?;
                let signed = b == BinOp::AShr;
                let x = self.src(Ops::operand(func, op, 0)?, T[1], signed)?;
                let y = self.src(Ops::operand(func, op, 1)?, T[2], false)?;
                let inst = match b {
                    BinOp::Shl => Opcode::SLL,
                    BinOp::LShr => Opcode::SRL,
                    _ => Opcode::SRA,
                };
                let d = self.dst(r);
                self.inst(inst, &[A::R(d), A::R(x), A::R(y)]);
                self.write(r, d)
            }
            Op::ICmp(_) => self.icmp(op),
            Op::Select => {
                let r = Ops::result(func, op)?;
                self.read(Ops::operand(func, op, 0)?, T[0], false)?;
                self.read(Ops::operand(func, op, 2)?, T[1], false)?;
                self.read(Ops::operand(func, op, 1)?, T[2], false)?;
                self.inst(Opcode::BEQ, &[A::R(T[0]), A::R(ZERO), A::I(8)]);
                self.inst(Opcode::ADDI, &[A::R(T[1]), A::R(T[2]), A::I(0)]);
                self.write(r, T[1])
            }
            &Op::Cast(c @ (CastOp::ZExt | CastOp::SExt | CastOp::Trunc | CastOp::PtrToInt | CastOp::IntToPtr | CastOp::BitCast)) => {
                let r = Ops::result(func, op)?;
                self.read(Ops::operand(func, op, 0)?, T[0], c == CastOp::SExt)?;
                self.write(r, T[0])
            }
            Op::Load { .. } => {
                let r = Ops::result(func, op)?;
                let p = self.src(Ops::operand(func, op, 0)?, T[1], false)?;
                let load = match Ops::bits(func, r, PTR)? {
                    ..=8 => Opcode::LBU,
                    9..=16 => Opcode::LHU,
                    _ => Opcode::LW,
                };
                self.mvt(r)?;
                let d = self.dst(r);
                self.inst(load, &[A::R(d), A::R(p), A::I(0)]);
                self.write(r, d)
            }
            Op::Store { .. } => {
                let v = Ops::operand(func, op, 0)?;
                let x = self.src(v, T[0], false)?;
                let p = self.src(Ops::operand(func, op, 1)?, T[1], false)?;
                let store = match Ops::bits(func, v, PTR)? {
                    ..=8 => Opcode::SB,
                    9..=16 => Opcode::SH,
                    _ => Opcode::SW,
                };
                self.inst(store, &[A::R(x), A::R(p), A::I(0)]);
                Ok(())
            }
            Op::Gep(_) => {
                let r = Ops::result(func, op)?;
                let (base, index) = Ops::gep(func, op)?;
                self.read(base, T[0], false)?;
                match index {
                    Index::Bytes(0) => {}
                    Index::Bytes(n) if Simm::fits(n) => {
                        self.inst(Opcode::ADDI, &[A::R(T[0]), A::R(T[0]), A::I(n)]);
                    }
                    Index::Bytes(n) => {
                        self.li(T[1], n);
                        self.inst(Opcode::ADD, &[A::R(T[0]), A::R(T[0]), A::R(T[1])]);
                    }
                    Index::Scaled(i, shift) => {
                        self.read(i, T[1], true)?;
                        if shift > 0 {
                            self.inst(Opcode::SLLI, &[A::R(T[1]), A::R(T[1]), A::I(shift.into())]);
                        }
                        self.inst(Opcode::ADD, &[A::R(T[0]), A::R(T[0]), A::R(T[1])]);
                    }
                }
                self.write(r, T[0])
            }
            Op::Alloca { .. } => {
                let r = Ops::result(func, op)?;
                let Some(&at) = self.frame.allocas.get(&r) else {
                    // the stack lowered by the bytes rounded up to 16, the area past the outgoing arguments
                    self.read(Ops::operand(func, op, 0)?, T[1], false)?;
                    self.inst(Opcode::ADDI, &[A::R(T[1]), A::R(T[1]), A::I(15)]);
                    self.inst(Opcode::ANDI, &[A::R(T[1]), A::R(T[1]), A::I(-16)]);
                    self.inst(Opcode::SUB, &[A::R(SP), A::R(SP), A::R(T[1])]);
                    self.inst(Opcode::ADDI, &[A::R(T[0]), A::R(SP), A::I(self.bottom.into())]);
                    return self.write(r, T[0]);
                };
                if Simm::fits(at.into()) {
                    self.inst(Opcode::ADDI, &[A::R(T[0]), A::R(FP), A::I(at.into())]);
                } else {
                    self.li(T[1], at.into());
                    self.inst(Opcode::ADD, &[A::R(T[0]), A::R(FP), A::R(T[1])]);
                }
                self.write(r, T[0])
            }
            Op::Call { abi, .. } => {
                let all: Vec<Val> = func.args(op).to_vec();
                match Template::callee(func, op) {
                    Some(callee) => self.call_at(None, callee, &all, false, abi)?,
                    None => self.call_at(Some(all[0]), "", &all[1..], false, abi)?,
                }
                // from `a0`, `a1`: the last first (neither is a home)
                let results: Vec<Val> = func.inst(op).results.to_vec();
                for (k, &r) in results.iter().enumerate().rev() {
                    self.write(r, ARGS[k])?;
                }
                Ok(())
            }
            Op::Addr(sym) => {
                let r = Ops::result(func, op)?;
                let sym = sym.clone();
                let at = self.inst(Opcode::LUI, &[A::R(T[0]), A::I(0)]);
                self.inst(Opcode::ADDI, &[A::R(T[0]), A::R(T[0]), A::I(0)]);
                self.relocs.push(MachineReloc { offset: at, symbol: sym, kind: RelocKind::RiscvHiLo });
                self.write(r, T[0])
            }
            Op::StackSave => {
                let r = Ops::result(func, op)?;
                self.inst(Opcode::ADDI, &[A::R(T[0]), A::R(SP), A::I(0)]);
                self.write(r, T[0])
            }
            Op::StackRestore => {
                let p = self.src(Ops::operand(func, op, 0)?, T[0], false)?;
                self.inst(Opcode::ADDI, &[A::R(SP), A::R(p), A::I(0)]);
                Ok(())
            }
            Op::Fence(_) => {
                self.asm.word(0x0ff0_000f); // fence iorw, iorw
                Ok(())
            }
            Op::VaStart => {
                if !self.variadic {
                    return Err(Error("va_start in a function that is not variadic".into()));
                }
                let blocks = self.frame.blocks.clone();
                let n = func.blk(blocks[0]).params.len() as i32;
                let ap = self.src(Ops::operand(func, op, 0)?, T[1], false)?;
                let (b, o) = self.near(FP, 4 * n);
                self.inst(Opcode::ADDI, &[A::R(T[0]), A::R(b), A::I(o)]);
                self.inst(Opcode::SW, &[A::R(T[0]), A::R(ap), A::I(0)]);
                Ok(())
            }
            Op::TlsAddr(sym) => {
                // local-exec: the variable at its offset from the thread pointer
                let r = Ops::result(func, op)?;
                let sym = sym.clone();
                let at = self.inst(Opcode::LUI, &[A::R(T[0]), A::I(0)]);
                self.inst(Opcode::ADDI, &[A::R(T[0]), A::R(T[0]), A::I(0)]);
                self.relocs.push(MachineReloc { offset: at, symbol: sym, kind: RelocKind::Tls });
                self.inst(Opcode::ADD, &[A::R(T[0]), A::R(T[0]), A::R(TP)]);
                self.write(r, T[0])
            }
            Op::InlineAsm(a) => self.inline_asm(op, a),
            Op::Ext(name) => self.ext(op, name),
            &Op::Br(to) => {
                let values: Vec<Val> = func.branch_args(op, 0).to_vec();
                self.jump(&values, to, true)
            }
            Op::CondBr { .. } => {
                let (c, [(t, tv), (f, fv)]) = Ops::cond_br(func, op)?;
                // To the true block's copies, past the false one's.
                let (branch, x, y) = match func.def_of(c).filter(|d| self.fused.contains(d)) {
                    Some(cmp) => self.compare_branch(cmp)?,
                    None => (Opcode::BNE, self.src(c, T[0], false)?, ZERO),
                };
                let at = self.inst(branch, &[A::R(x), A::R(y), A::I(0)]);
                self.jump(&fv, f, false)?;
                let rel = (self.asm.here() - at) as i64;
                if rel >= 1 << 12 {
                    return Err(Error("a branch's block arguments past four kilobytes".into()));
                }
                self.asm.put(at, branch, &[A::R(x), A::R(y), A::I(rel)]);
                self.jump(&tv, t, true)
            }
            Op::Ret => {
                for (k, v) in func.args(op).iter().copied().enumerate().collect::<Vec<_>>() {
                    let r = *ARGS.get(k).filter(|_| k < 2).ok_or_else(|| Error("more than two values returned".into()))?;
                    self.read(v, r, false)?;
                }
                for (r, at) in self.saved.clone() {
                    self.inst(Opcode::LW, &[A::R(r), A::R(FP), A::I(at.into())]);
                }
                self.inst(Opcode::ADDI, &[A::R(SP), A::R(FP), A::I(0)]);
                self.inst(Opcode::LW, &[A::R(RA), A::R(SP), A::I(-4)]);
                self.inst(Opcode::LW, &[A::R(FP), A::R(SP), A::I(-8)]);
                if self.pad != 0 {
                    self.inst(Opcode::ADDI, &[A::R(SP), A::R(SP), A::I(self.pad.into())]);
                }
                self.inst(Opcode::JALR, &[A::R(ZERO), A::R(RA), A::I(0)]);
                Ok(())
            }
            Op::Unreachable => {
                self.inst(Opcode::UNIMP, &[]);
                Ok(())
            }
            other => Err(Error(format!("{other:?} is not supported"))),
        }
    }

    /// A node a pattern of the fast selector takes over registers, the narrower integers
    /// computed in 32 bits (as LLVM promotes them): `false` if none does.
    fn fast(&mut self, op: InstId, node: Isd) -> Result<bool, Error> {
        let func = self.f;
        let args: Vec<Val> = func.args(op).to_vec();
        let (Some(&first), Some(&r)) = (args.first(), func.inst(op).results.first()) else { return Ok(false) };
        if self.mvt(first)?.is_float() || self.mvt(r)?.is_float() || args.len() > 2 {
            return Ok(false);
        }
        let imm = if args.len() == 2 { Ops::constant(func, args[1]) } else { None };
        let kinds = if args.len() == 1 { Kinds::R } else { Kinds::Rr };
        let pick = imm.and_then(|i| Fast::find(FAST, node, PTR, PTR, Kinds::Ri, Some(i), ImmPred::holds)).map(|f| (f, imm));
        let Some((f, imm)) = pick.or_else(|| Fast::find(FAST, node, PTR, PTR, kinds, None, ImmPred::holds).map(|f| (f, None))) else {
            return Ok(false);
        };
        let FastEmit::Inst(opcode, _) = f.emit else { return Ok(false) };
        let desc = opcode.desc();
        if desc.encoding.is_none() || desc.outs != 1 || !f.copies.is_empty() {
            return Ok(false);
        }
        let signed = matches!(node, Isd::Sra | Isd::Sdiv | Isd::SignExtend);
        let d = self.dst(r);
        let mut ops = alloc::vec![A::R(d)];
        for (n, &a) in f.args.iter().enumerate() {
            if desc.operands[1 + n].kind != OperandKind::Reg {
                ops.push(A::I(imm.unwrap_or(0)));
                continue;
            }
            ops.push(A::R(self.src(args[usize::from(a)], T[1 + n], signed)?));
        }
        self.inst(opcode, &ops);
        self.write(r, d)?;
        Ok(true)
    }

    /// `X86SelectCmp`'s work in RV32I: `slt` / `sltu`, `xor` and `sltiu` for equality.
    fn icmp(&mut self, op: InstId) -> Result<(), Error> {
        let func = self.f;
        let r = Ops::result(func, op)?;
        let &Op::ICmp(p) = func.op(op) else { return Err(Error("not an icmp".into())) };
        let signed = matches!(p, IPred::Slt | IPred::Sle | IPred::Sgt | IPred::Sge);
        let (a, b) = (Ops::operand(func, op, 0)?, Ops::operand(func, op, 1)?);
        let (x, y) = (A::R(self.src(a, T[1], signed)?), A::R(self.src(b, T[2], signed)?));
        let d = self.dst(r);
        let t = A::R(d);
        let less = if signed { Opcode::SLT } else { Opcode::SLTU };
        match p {
            IPred::Eq | IPred::Ne => {
                self.inst(Opcode::XOR, &[t, x, y]);
                if p == IPred::Eq {
                    self.inst(Opcode::SLTIU, &[t, t, A::I(1)]);
                } else {
                    self.inst(Opcode::SLTU, &[t, A::R(ZERO), t]);
                }
            }
            IPred::Slt | IPred::Ult => {
                self.inst(less, &[t, x, y]);
            }
            IPred::Sgt | IPred::Ugt => {
                self.inst(less, &[t, y, x]);
            }
            IPred::Sle | IPred::Ule => {
                self.inst(less, &[t, y, x]);
                self.inst(Opcode::XORI, &[t, t, A::I(1)]);
            }
            IPred::Sge | IPred::Uge => {
                self.inst(less, &[t, x, y]);
                self.inst(Opcode::XORI, &[t, t, A::I(1)]);
            }
        }
        self.put(r, d)
    }

    /// The branch an `icmp` fused into its `llvm.cond_br` is: the instruction and the registers it
    /// compares, taken when the predicate holds.
    fn compare_branch(&mut self, cmp: InstId) -> Result<(Opcode, Reg, Reg), Error> {
        let func = self.f;
        let &Op::ICmp(p) = func.op(cmp) else { return Err(Error("not an icmp".into())) };
        let signed = matches!(p, IPred::Slt | IPred::Sle | IPred::Sgt | IPred::Sge);
        let x = self.src(Ops::operand(func, cmp, 0)?, T[1], signed)?;
        let y = self.src(Ops::operand(func, cmp, 1)?, T[2], signed)?;
        Ok(match p {
            IPred::Eq => (Opcode::BEQ, x, y),
            IPred::Ne => (Opcode::BNE, x, y),
            IPred::Slt => (Opcode::BLT, x, y),
            IPred::Sge => (Opcode::BGE, x, y),
            IPred::Sgt => (Opcode::BLT, y, x),
            IPred::Sle => (Opcode::BGE, y, x),
            IPred::Ult => (Opcode::BLTU, x, y),
            IPred::Uge => (Opcode::BGEU, x, y),
            IPred::Ugt => (Opcode::BLTU, y, x),
            IPred::Ule => (Opcode::BGEU, y, x),
        })
    }

    /// An op RV32I has no instruction for, as LLVM's libcall (`RTLIB`).
    fn libcall(&mut self, op: InstId, b: BinOp) -> Result<(), Error> {
        let func = self.f;
        let r = Ops::result(func, op)?;
        self.mvt(r)?;
        let callee = libcall(func.op(op)).expect("a libcall");
        let args: Vec<Val> = func.args(op).to_vec();
        self.call(callee, &args, matches!(b, BinOp::SDiv | BinOp::SRem))?;
        self.write(r, ARGS[0])
    }

    /// `call callee` (`auipc` / `jalr`, `R_RISCV_CALL_PLT`) with `args` in `a0`..`a7`.
    fn call(&mut self, callee: &str, args: &[Val], signed: bool) -> Result<(), Error> {
        self.call_at(None, callee, args, signed, &[])
    }

    /// `call_at`: the arguments past `a7` in words at the stack pointer; through `target`'s
    /// address (`jalr`) if given.
    fn call_at(&mut self, target: Option<Val>, callee: &str, args: &[Val], signed: bool, abi: &[ArgAbi]) -> Result<(), Error> {
        let (offsets, _) = stack_offsets(abi, args.len());
        for (k, &v) in args.iter().enumerate() {
            if let Some(o) = offsets[k] {
                let x = self.src(v, T[0], signed)?;
                self.inst(Opcode::SW, &[A::R(x), A::R(SP), A::I(o.into())]);
            }
        }
        for (&v, &r) in args.iter().zip(&ARGS) {
            self.read(v, r, signed)?;
        }
        if let Some(t) = target {
            self.read(t, T[0], false)?;
            self.inst(Opcode::JALR, &[A::R(RA), A::R(T[0]), A::I(0)]);
            return Ok(());
        }
        let at = self.inst(Opcode::AUIPC, &[A::R(RA), A::I(0)]);
        self.inst(Opcode::JALR, &[A::R(RA), A::R(RA), A::I(0)]);
        self.relocs.push(MachineReloc { offset: at, symbol: callee.to_string(), kind: RelocKind::RiscvCall });
        Ok(())
    }

    /// `asm` with register operands (`=r` / `r`): each in `t0`.. in turn, `$N` / `%N` named by it,
    /// the text assembled as the three-register `add`, `sub`, `and`, `or`, `xor` and `mv` (the
    /// rest of an assembler is M6's).
    fn inline_asm(&mut self, op: InstId, a: &crate::ir::InlineAsm) -> Result<(), Error> {
        let func = self.f;
        let text = String::from_utf8_lossy(&a.asm).into_owned();
        let constraints = String::from_utf8_lossy(&a.constraints).into_owned();
        let ins: Vec<Val> = func.args(op).to_vec();
        let outs: Vec<Val> = func.inst(op).results.to_vec();
        const NAMES: [&str; 3] = ["t0", "t1", "t2"];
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
            self.read(v, T[nout + i], false)?;
        }
        let mut text = text.replace("\\0A", "\n").replace("\\09", " ");
        for i in (0..n).rev() {
            text = text.replace(&format!("${{{i}}}"), NAMES[i]).replace(&format!("${i}"), NAMES[i]);
        }
        let reg = |s: &str| -> Result<Reg, Error> { NAMES.iter().position(|&x| x == s.trim()).map(|i| T[i]).ok_or_else(|| Error(format!("the asm operand {s:?} is not a register"))) };
        for line in text.split(['\n', ';']).map(str::trim).filter(|l| !l.is_empty()) {
            let (mnemonic, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            let operands: Vec<&str> = rest.split(',').map(str::trim).collect();
            match (mnemonic, operands.as_slice()) {
                ("mv", [d, s]) => {
                    let (d, s) = (reg(d)?, reg(s)?);
                    self.inst(Opcode::ADDI, &[A::R(d), A::R(s), A::I(0)]);
                }
                (m, [d, a, b]) => {
                    let o = match m {
                        "add" => Opcode::ADD,
                        "sub" => Opcode::SUB,
                        "and" => Opcode::AND,
                        "or" => Opcode::OR,
                        "xor" => Opcode::XOR,
                        _ => return Err(Error(format!("the asm instruction {line:?} is not supported"))),
                    };
                    self.inst(o, &[A::R(reg(d)?), A::R(reg(a)?), A::R(reg(b)?)]);
                }
                _ => return Err(Error(format!("the asm instruction {line:?} is not supported"))),
            }
        }
        for (i, &r) in outs.iter().enumerate() {
            self.write(r, T[i])?;
        }
        Ok(())
    }

    /// An instruction a plugin brings: its operands but the constants read into `t0`..`t2`
    /// past its results', its words, its results written from `t0`...
    fn ext(&mut self, op: InstId, name: &str) -> Result<(), Error> {
        let func = self.f;
        let ins: Vec<Val> = func.args(op).to_vec();
        let outs: Vec<Val> = func.inst(op).results.to_vec();
        let constant = |v: Val| {
            func.def_of(v).and_then(|d| match func.op(d) {
                Op::Int(x) => Some(crate::ir::sign_extend(*x, Ops::bits(func, v, PTR).ok()?) as i64),
                _ => None,
            })
        };
        let mut next = outs.len();
        let mut ops = Vec::new();
        for &v in &ins {
            if let Some(c) = constant(v) {
                ops.push(Operand::Imm(c));
                continue;
            }
            let Some(&r) = T.get(next) else {
                return Err(Error(format!("{name}: more than {} registers of operands and results", T.len())));
            };
            next += 1;
            self.read(v, r, false)?;
            ops.push(Operand::Reg(r.code() as u8));
        }
        if outs.len() > T.len() {
            return Err(Error(format!("{name}: more than {} results", T.len())));
        }
        let results: Vec<u8> = (0..outs.len()).map(|k| T[k].code() as u8).collect();
        let mut words = Words::default();
        match self.insts.riscv32(name, &ops, &results, &mut words) {
            Some(r) => r?,
            None => return Err(Error(format!("the instruction {name} is not one the target has"))),
        }
        for w in words.0 {
            self.asm.word(w);
        }
        for (k, &r) in outs.iter().enumerate() {
            self.write(r, T[k])?;
        }
        Ok(())
    }

    /// Block arguments copied (`Homes::copies`), then `j to`, unless `last` (the block's last
    /// instruction) and `to` comes next.
    fn jump(&mut self, values: &[Val], to: BlockId, last: bool) -> Result<(), Error> {
        let moves = Ops::moves(self.f, values, to)?;
        for step in self.homes.copies(&self.frame, &moves)? {
            match step {
                Step::Copy(s, d) => {
                    let x = self.src(s, T[0], false)?;
                    self.put(d, x)?;
                }
                Step::Stash(s, k) => {
                    let x = self.src(s, T[0], false)?;
                    let (b, o) = self.near(FP, self.frame.scratch + SLOT * k as i32);
                    self.inst(Opcode::SW, &[A::R(x), A::R(b), A::I(o)]);
                }
                Step::Unstash(k, d) => {
                    let (b, o) = self.near(FP, self.frame.scratch + SLOT * k as i32);
                    self.inst(Opcode::LW, &[A::R(T[0]), A::R(b), A::I(o)]);
                    self.put(d, T[0])?;
                }
            }
        }
        if last && self.next == Some(to) {
            return Ok(());
        }
        let ops = alloc::vec![A::R(ZERO), A::I(0)];
        let at = self.inst(Opcode::JAL, &ops);
        self.fixups.push((at, Opcode::JAL, ops, 1, to));
        Ok(())
    }
}

/// The libcall LLVM makes for an op a target has no instruction for (`RTLIB`'s names).
fn libcall<'s>(op: &Op) -> Option<&'s str> {
    let Op::Bin(b, _) = op else { return None };
    Some(match b {
        BinOp::Mul => "__mulsi3",
        BinOp::SDiv => "__divsi3",
        BinOp::UDiv => "__udivsi3",
        BinOp::SRem => "__modsi3",
        BinOp::URem => "__umodsi3",
        _ => return None,
    })
}
