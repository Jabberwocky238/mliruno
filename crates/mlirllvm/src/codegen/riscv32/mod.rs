//! RV32I machine code from the llvm dialect, selected as LLVM's fast instruction selector does: the patterns of one node and their instructions are `isel.gen.rs` (`scripts/isel.py`,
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
mod isel;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlirformat::Error;
use mlirformat::llvm::ICmpPredicate;

use super::machine::{Frame, Homes, Index, MachineCode, MachineReloc, Ops, Optimism, Pools, Pred, RelocKind, SLOT, Step, fused_compares, is_call};
use crate::codegen::{Fast, FastEmit, Isd, Kinds, Mvt, OperandKind};
use crate::{BlockId, Body, Emit, OpId, ValueId};
use encode::{A, Asm};
use isel::{FAST, ImmPred, Opcode, Reg};

const PTR: Mvt = Mvt::I32;

/// RV32I code (`ilp32`): LLVM's fast selector, its values in registers from `O1`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Riscv32Emit {
    pub optimism: Optimism,
}

impl Emit for Riscv32Emit {
    type Output = Vec<MachineCode>;

    fn emit(&self, body: &Body<'_>, op: OpId) -> Result<Vec<MachineCode>, Error> {
        let mut fs = Vec::new();
        Ops::functions(body, op, &mut fs);
        fs.into_iter().map(|f| Lower::code(body, f, self.optimism)).collect()
    }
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
/// The frame pointer and return address, saved at the frame's top.
const SAVED: i32 = 16;
/// The registers values live in from `O1`: `s1`..`s11`, which a call keeps.
const POOL: [Reg; 11] = [Reg::X9, Reg::X18, Reg::X19, Reg::X20, Reg::X21, Reg::X22, Reg::X23, Reg::X24, Reg::X25, Reg::X26, Reg::X27];
/// And from `O2`, for a value no call crosses: `t3`..`t5`, which the lowering leaves alone.
const CLOBBERED: [Reg; 3] = [Reg::X28, Reg::X29, Reg::X30];

struct Lower<'b, 'a> {
    body: &'b Body<'a>,
    asm: Asm,
    frame: Frame,
    /// The values in registers (each zero-extended from its width), and the saved registers' offsets.
    homes: Homes<Reg>,
    saved: Vec<(Reg, i32)>,
    optimism: Optimism,
    /// The `icmp`s each lowered as part of the branch after it (`O2`).
    fused: BTreeSet<OpId>,
    blocks: BTreeMap<BlockId, usize>,
    /// The block after the one being lowered, which its last jump falls through to.
    next: Option<BlockId>,
    /// A jump's instruction, its operands, the one that is the distance, and its target.
    fixups: Vec<(usize, Opcode, Vec<A>, usize, BlockId)>,
    relocs: Vec<MachineReloc>,
}

impl<'b, 'a> Lower<'b, 'a> {
    fn code(body: &'b Body<'a>, f: OpId, optimism: Optimism) -> Result<MachineCode, Error> {
        let name = Ops::name(body, f).map_err(|e| Error(format!("riscv32: {}", e.0)))?;
        let at = |e: Error| Error(format!("riscv32: @{name}: {}", e.0));
        // A multiplication or a division is a call too (a libcall).
        let calls_at = |op: OpId| is_call(body, op) || libcall(&body[op].name, 32).is_some();
        let pools = Pools { kept: &POOL, clobbered: &CLOBBERED, calls_at: &calls_at };
        let fits = |v| Ops::mvt(body, v, PTR).is_ok_and(|t| !t.is_float()) && Self::remat_of(body, optimism, v).is_none();
        let homes = Homes::of(body, f, optimism, pools, fits).map_err(at)?;
        let fused = if optimism.o2() { fused_compares(body, f) } else { BTreeSet::new() };
        let saved: Vec<(Reg, i32)> = homes.saved.iter().enumerate().map(|(k, &r)| (r, -SAVED - 4 * (k as i32 + 1))).collect();
        let top = SAVED + (4 * saved.len() as i32 + 7) / 8 * 8;
        let frame = Frame::of(body, f, top, 0, 0).map_err(at)?;
        let mut lower = Lower { body, asm: Asm::default(), frame, homes, saved, optimism, fused, blocks: BTreeMap::new(), next: None, fixups: Vec::new(), relocs: Vec::new() };
        lower.function().map_err(at)?;
        Ok(MachineCode { name, bytes: lower.asm.bytes, relocs: lower.relocs })
    }

    /// The constant `v` is, if `O2` puts it where it is read instead of anywhere.
    fn remat_of(body: &Body<'_>, optimism: Optimism, v: ValueId) -> Option<i64> {
        let def = body.def_op(v)?;
        (optimism.o2() && body[def].name == "llvm.mlir.constant").then(|| Ops::constant(body, v)).flatten()
    }

    fn remat(&self, v: ValueId) -> Option<i64> {
        Self::remat_of(self.body, self.optimism, v)
    }

    fn inst(&mut self, op: Opcode, ops: &[A]) -> usize {
        self.asm.inst(op, ops)
    }

    fn mvt(&self, v: ValueId) -> Result<Mvt, Error> {
        let t = Ops::mvt(self.body, v, PTR)?;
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
    fn read(&mut self, v: ValueId, r: Reg, signed: bool) -> Result<(), Error> {
        self.mvt(v)?;
        let bits = Ops::bits(self.body, v, PTR)?;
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
    fn src(&mut self, v: ValueId, temp: Reg, signed: bool) -> Result<Reg, Error> {
        if self.remat(v) == Some(0) {
            return Ok(ZERO);
        }
        match self.homes.reg(v) {
            Some(h) if !signed || Ops::bits(self.body, v, PTR)? >= 32 => Ok(h),
            _ => self.read(v, temp, signed).map(|()| temp),
        }
    }

    /// The register a result is computed in: its own, or `T[0]`.
    fn dst(&self, v: ValueId) -> Reg {
        self.homes.reg(v).unwrap_or(T[0])
    }

    fn sext(&mut self, r: Reg, bits: u32) {
        let n = i64::from(32 - bits);
        self.inst(Opcode::SLLI, &[A::R(r), A::R(r), A::I(n)]);
        self.inst(Opcode::SRAI, &[A::R(r), A::R(r), A::I(n)]);
    }

    /// The result `v` from `r`: its bits past the width cleared, stored at the width.
    fn write(&mut self, v: ValueId, r: Reg) -> Result<(), Error> {
        self.mvt(v)?;
        let bits = Ops::bits(self.body, v, PTR)?;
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
            ..=16 => Opcode::SH,
            _ => Opcode::SW,
        };
        self.inst(store, &[A::R(r), A::R(base), A::I(off)]);
        Ok(())
    }

    /// The result `v` from `r`, which holds it as its register would (no bits past its width).
    fn put(&mut self, v: ValueId, r: Reg) -> Result<(), Error> {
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
        let body = self.body;
        self.inst(Opcode::ADDI, &[A::R(SP), A::R(SP), A::I(-i64::from(SAVED))]);
        self.inst(Opcode::SW, &[A::R(RA), A::R(SP), A::I(12)]);
        self.inst(Opcode::SW, &[A::R(FP), A::R(SP), A::I(8)]);
        self.inst(Opcode::ADDI, &[A::R(FP), A::R(SP), A::I(SAVED.into())]);
        self.bump(-i64::from(self.frame.size - SAVED));
        for (r, at) in self.saved.clone() {
            self.inst(Opcode::SW, &[A::R(r), A::R(FP), A::I(at.into())]);
        }
        let blocks = self.frame.blocks.clone();
        let params: Vec<ValueId> = body[blocks[0]].args.iter().copied().collect();
        if params.len() > ARGS.len() {
            return Err(Error(format!("more than {} parameters", ARGS.len())));
        }
        for (&p, &r) in params.iter().zip(&ARGS) {
            self.write(p, r)?;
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
            if op == Opcode::JAL && !(-(1 << 20)..1 << 20).contains(&rel) {
                return Err(Error("a jump past a megabyte".into()));
            }
            ops[i] = A::I(rel);
            self.asm.put(at, op, &ops);
        }
        Ok(())
    }

    fn op(&mut self, op: OpId) -> Result<(), Error> {
        let body = self.body;
        let name: &str = &body[op].name;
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
                self.mvt(r)?;
                let v = Ops::constant(body, r).ok_or_else(|| Error("a constant not an integer".into()))?;
                let d = self.dst(r);
                self.li(d, v);
                self.write(r, d)
            }
            "llvm.mlir.zero" | "llvm.mlir.undef" | "llvm.mlir.poison" => self.write(Ops::result(body, op)?, ZERO),
            "llvm.mul" | "llvm.sdiv" | "llvm.udiv" | "llvm.srem" | "llvm.urem" => self.libcall(op, name),
            "llvm.shl" | "llvm.lshr" | "llvm.ashr" => {
                let r = Ops::result(body, op)?;
                let signed = name == "llvm.ashr";
                let x = self.src(Ops::operand(body, op, 0)?, T[1], signed)?;
                let y = self.src(Ops::operand(body, op, 1)?, T[2], false)?;
                let inst = match name {
                    "llvm.shl" => Opcode::SLL,
                    "llvm.lshr" => Opcode::SRL,
                    _ => Opcode::SRA,
                };
                let d = self.dst(r);
                self.inst(inst, &[A::R(d), A::R(x), A::R(y)]);
                self.write(r, d)
            }
            "llvm.icmp" => self.icmp(op),
            "llvm.select" => {
                let r = Ops::result(body, op)?;
                self.read(Ops::operand(body, op, 0)?, T[0], false)?;
                self.read(Ops::operand(body, op, 2)?, T[1], false)?;
                self.read(Ops::operand(body, op, 1)?, T[2], false)?;
                self.inst(Opcode::BEQ, &[A::R(T[0]), A::R(ZERO), A::I(8)]);
                self.inst(Opcode::ADDI, &[A::R(T[1]), A::R(T[2]), A::I(0)]);
                self.write(r, T[1])
            }
            "llvm.zext" | "llvm.sext" | "llvm.trunc" | "llvm.ptrtoint" | "llvm.inttoptr" | "llvm.bitcast" => {
                let r = Ops::result(body, op)?;
                self.read(Ops::operand(body, op, 0)?, T[0], name == "llvm.sext")?;
                self.write(r, T[0])
            }
            "llvm.load" => {
                let r = Ops::result(body, op)?;
                let p = self.src(Ops::operand(body, op, 0)?, T[1], false)?;
                let load = match Ops::bits(body, r, PTR)? {
                    ..=8 => Opcode::LBU,
                    ..=16 => Opcode::LHU,
                    _ => Opcode::LW,
                };
                self.mvt(r)?;
                let d = self.dst(r);
                self.inst(load, &[A::R(d), A::R(p), A::I(0)]);
                self.write(r, d)
            }
            "llvm.store" => {
                let v = Ops::operand(body, op, 0)?;
                let x = self.src(v, T[0], false)?;
                let p = self.src(Ops::operand(body, op, 1)?, T[1], false)?;
                let store = match Ops::bits(body, v, PTR)? {
                    ..=8 => Opcode::SB,
                    ..=16 => Opcode::SH,
                    _ => Opcode::SW,
                };
                self.inst(store, &[A::R(x), A::R(p), A::I(0)]);
                Ok(())
            }
            "llvm.getelementptr" => {
                let r = Ops::result(body, op)?;
                let (base, index) = Ops::gep(body, op, PTR)?;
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
            "llvm.alloca" => {
                let r = Ops::result(body, op)?;
                let at = *self.frame.allocas.get(&r).ok_or_else(|| Error("an llvm.alloca without a frame area".into()))?;
                if Simm::fits(at.into()) {
                    self.inst(Opcode::ADDI, &[A::R(T[0]), A::R(FP), A::I(at.into())]);
                } else {
                    self.li(T[1], at.into());
                    self.inst(Opcode::ADD, &[A::R(T[0]), A::R(FP), A::R(T[1])]);
                }
                self.write(r, T[0])
            }
            "llvm.call" => {
                let callee = Ops::callee(body, op)?;
                let args: Vec<ValueId> = body[op].operands.iter().copied().collect();
                self.call(&callee, &args, false)?;
                if let Some(&r) = body[op].results.first() {
                    self.write(r, ARGS[0])?;
                }
                Ok(())
            }
            "llvm.br" => {
                let to = *body[op].successors.first().ok_or_else(|| Error("llvm.br without a successor".into()))?;
                let values: Vec<ValueId> = body[op].operands.iter().copied().collect();
                self.jump(&values, to, true)
            }
            "llvm.cond_br" => {
                let (c, [(t, tv), (f, fv)]) = Ops::cond_br(body, op)?;
                // To the true block's copies, past the false one's.
                let (branch, x, y) = match body.def_op(c).filter(|d| self.fused.contains(d)) {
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
            "llvm.return" => {
                if let Some(&v) = body[op].operands.first() {
                    self.read(v, ARGS[0], false)?;
                }
                for (r, at) in self.saved.clone() {
                    self.inst(Opcode::LW, &[A::R(r), A::R(FP), A::I(at.into())]);
                }
                self.inst(Opcode::ADDI, &[A::R(SP), A::R(FP), A::I(0)]);
                self.inst(Opcode::LW, &[A::R(RA), A::R(SP), A::I(-4)]);
                self.inst(Opcode::LW, &[A::R(FP), A::R(SP), A::I(-8)]);
                self.inst(Opcode::JALR, &[A::R(ZERO), A::R(RA), A::I(0)]);
                Ok(())
            }
            "llvm.unreachable" => {
                self.inst(Opcode::UNIMP, &[]);
                Ok(())
            }
            other => Err(Error(format!("{other} is not supported"))),
        }
    }

    /// A node a pattern of the fast selector takes over registers, the narrower integers
    /// computed in 32 bits (as LLVM promotes them): `false` if none does.
    fn fast(&mut self, op: OpId, node: Isd) -> Result<bool, Error> {
        let body = self.body;
        let args: Vec<ValueId> = body[op].operands.iter().copied().collect();
        let (Some(&first), Some(&r)) = (args.first(), body[op].results.first()) else { return Ok(false) };
        if self.mvt(first)?.is_float() || self.mvt(r)?.is_float() || args.len() > 2 {
            return Ok(false);
        }
        let imm = if args.len() == 2 { Ops::constant(body, args[1]) } else { None };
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
    fn icmp(&mut self, op: OpId) -> Result<(), Error> {
        let body = self.body;
        let r = Ops::result(body, op)?;
        let p = Pred::of::<ICmpPredicate>(body, op)?;
        let signed = matches!(p, ICmpPredicate::Slt | ICmpPredicate::Sle | ICmpPredicate::Sgt | ICmpPredicate::Sge);
        let (a, b) = (Ops::operand(body, op, 0)?, Ops::operand(body, op, 1)?);
        let (x, y) = (A::R(self.src(a, T[1], signed)?), A::R(self.src(b, T[2], signed)?));
        let d = self.dst(r);
        let t = A::R(d);
        let less = if signed { Opcode::SLT } else { Opcode::SLTU };
        match p {
            ICmpPredicate::Eq | ICmpPredicate::Ne => {
                self.inst(Opcode::XOR, &[t, x, y]);
                if p == ICmpPredicate::Eq {
                    self.inst(Opcode::SLTIU, &[t, t, A::I(1)]);
                } else {
                    self.inst(Opcode::SLTU, &[t, A::R(ZERO), t]);
                }
            }
            ICmpPredicate::Slt | ICmpPredicate::Ult => {
                self.inst(less, &[t, x, y]);
            }
            ICmpPredicate::Sgt | ICmpPredicate::Ugt => {
                self.inst(less, &[t, y, x]);
            }
            ICmpPredicate::Sle | ICmpPredicate::Ule => {
                self.inst(less, &[t, y, x]);
                self.inst(Opcode::XORI, &[t, t, A::I(1)]);
            }
            ICmpPredicate::Sge | ICmpPredicate::Uge => {
                self.inst(less, &[t, x, y]);
                self.inst(Opcode::XORI, &[t, t, A::I(1)]);
            }
        }
        self.put(r, d)
    }

    /// The branch an `icmp` fused into its `llvm.cond_br` is: the instruction and the registers it
    /// compares, taken when the predicate holds.
    fn compare_branch(&mut self, cmp: OpId) -> Result<(Opcode, Reg, Reg), Error> {
        let body = self.body;
        let p = Pred::of::<ICmpPredicate>(body, cmp)?;
        let signed = matches!(p, ICmpPredicate::Slt | ICmpPredicate::Sle | ICmpPredicate::Sgt | ICmpPredicate::Sge);
        let x = self.src(Ops::operand(body, cmp, 0)?, T[1], signed)?;
        let y = self.src(Ops::operand(body, cmp, 1)?, T[2], signed)?;
        Ok(match p {
            ICmpPredicate::Eq => (Opcode::BEQ, x, y),
            ICmpPredicate::Ne => (Opcode::BNE, x, y),
            ICmpPredicate::Slt => (Opcode::BLT, x, y),
            ICmpPredicate::Sge => (Opcode::BGE, x, y),
            ICmpPredicate::Sgt => (Opcode::BLT, y, x),
            ICmpPredicate::Sle => (Opcode::BGE, y, x),
            ICmpPredicate::Ult => (Opcode::BLTU, x, y),
            ICmpPredicate::Uge => (Opcode::BGEU, x, y),
            ICmpPredicate::Ugt => (Opcode::BLTU, y, x),
            ICmpPredicate::Ule => (Opcode::BGEU, y, x),
        })
    }

    /// An op RV32I has no instruction for, as LLVM's libcall (`RTLIB`).
    fn libcall(&mut self, op: OpId, name: &str) -> Result<(), Error> {
        let body = self.body;
        let r = Ops::result(body, op)?;
        self.mvt(r)?;
        let callee = libcall(name, 32).expect("a libcall");
        let args: Vec<ValueId> = body[op].operands.iter().copied().collect();
        self.call(callee, &args, matches!(name, "llvm.sdiv" | "llvm.srem"))?;
        self.write(r, ARGS[0])
    }

    /// `call callee` (`auipc` / `jalr`, `R_RISCV_CALL_PLT`) with `args` in `a0`..`a7`.
    fn call(&mut self, callee: &str, args: &[ValueId], signed: bool) -> Result<(), Error> {
        if args.len() > ARGS.len() {
            return Err(Error(format!("a call with more than {} arguments", ARGS.len())));
        }
        for (&v, &r) in args.iter().zip(&ARGS) {
            self.read(v, r, signed)?;
        }
        let at = self.inst(Opcode::AUIPC, &[A::R(RA), A::I(0)]);
        self.inst(Opcode::JALR, &[A::R(RA), A::R(RA), A::I(0)]);
        self.relocs.push(MachineReloc { offset: at, symbol: callee.to_string(), kind: RelocKind::RiscvCall });
        Ok(())
    }

    /// Block arguments copied (`Homes::copies`), then `j to`, unless `last` (the block's last
    /// instruction) and `to` comes next.
    fn jump(&mut self, values: &[ValueId], to: BlockId, last: bool) -> Result<(), Error> {
        let moves = Ops::moves(self.body, values, to)?;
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
fn libcall(name: &str, bits: u32) -> Option<&'static str> {
    Some(match (name, bits) {
        ("llvm.mul", 32) => "__mulsi3",
        ("llvm.sdiv", 32) => "__divsi3",
        ("llvm.udiv", 32) => "__udivsi3",
        ("llvm.srem", 32) => "__modsi3",
        ("llvm.urem", 32) => "__umodsi3",
        _ => return None,
    })
}
