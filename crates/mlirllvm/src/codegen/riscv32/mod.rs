//! RV32I machine code from the llvm dialect, selected as LLVM's fast instruction selector does at
//! `-O0`: the patterns of one node and their instructions are `isel.gen.rs` (`scripts/isel.py`,
//! from LLVM's `RISCV` TableGen for RV32I: no `M`, no `F`); the rest (memory, compares, branches,
//! calls and the `ilp32` convention) is here, and the encoding is `encode.rs`.
//!
//! Every value lives in a frame slot (`machine::Frame`). Without `M`, a multiplication or a
//! division is LLVM's libcall (`__mulsi3`, `__divsi3`, ...); without `F`, floats are not supported,
//! nor are integers wider than 32 bits.

mod encode;
#[path = "isel.gen.rs"]
mod isel;

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlirformat::Error;
use mlirformat::llvm::ICmpPredicate;

use super::machine::{Frame, Index, MachineCode, MachineReloc, Ops, Pred, RelocKind, SLOT};
use crate::codegen::{Fast, FastEmit, Isd, Kinds, Mvt, OperandKind};
use crate::{BlockId, Body, Emit, OpId, ValueId};
use encode::{A, Asm};
use isel::{FAST, ImmPred, Opcode, Reg};

const PTR: Mvt = Mvt::I32;

/// RV32I code (`ilp32`), at `-O0`: LLVM's fast selector.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Riscv32Emit;

impl Emit for Riscv32Emit {
    type Output = Vec<MachineCode>;

    fn emit(&self, body: &Body<'_>, op: OpId) -> Result<Vec<MachineCode>, Error> {
        let mut fs = Vec::new();
        Ops::functions(body, op, &mut fs);
        fs.into_iter().map(|f| Lower::code(body, f)).collect()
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

struct Lower<'b, 'a> {
    body: &'b Body<'a>,
    asm: Asm,
    frame: Frame,
    blocks: BTreeMap<BlockId, usize>,
    /// A jump's instruction, its operands, the one that is the distance, and its target.
    fixups: Vec<(usize, Opcode, Vec<A>, usize, BlockId)>,
    relocs: Vec<MachineReloc>,
}

impl<'b, 'a> Lower<'b, 'a> {
    fn code(body: &'b Body<'a>, f: OpId) -> Result<MachineCode, Error> {
        let name = Ops::name(body, f).map_err(|e| Error(format!("riscv32: {}", e.0)))?;
        let at = |e: Error| Error(format!("riscv32: @{name}: {}", e.0));
        let frame = Frame::of(body, f, SAVED, 0, 0).map_err(at)?;
        let mut lower = Lower { body, asm: Asm::default(), frame, blocks: BTreeMap::new(), fixups: Vec::new(), relocs: Vec::new() };
        lower.function().map_err(at)?;
        Ok(MachineCode { name, bytes: lower.asm.bytes, relocs: lower.relocs })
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

    fn sext(&mut self, r: Reg, bits: u32) {
        let n = i64::from(32 - bits);
        self.inst(Opcode::SLLI, &[A::R(r), A::R(r), A::I(n)]);
        self.inst(Opcode::SRAI, &[A::R(r), A::R(r), A::I(n)]);
    }

    /// The result `v` from `r`: its bits past the width cleared, stored at the width.
    fn write(&mut self, v: ValueId, r: Reg) -> Result<(), Error> {
        self.mvt(v)?;
        let bits = Ops::bits(self.body, v, PTR)?;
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

    /// The word of slot `src` into slot `dst`.
    fn move_slot(&mut self, dst: i32, src: i32) {
        let (b, o) = self.near(FP, src);
        self.inst(Opcode::LW, &[A::R(T[0]), A::R(b), A::I(o)]);
        let (b, o) = self.near(FP, dst);
        self.inst(Opcode::SW, &[A::R(T[0]), A::R(b), A::I(o)]);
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
        let blocks = self.frame.blocks.clone();
        let params: Vec<ValueId> = body[blocks[0]].args.iter().copied().collect();
        if params.len() > ARGS.len() {
            return Err(Error(format!("more than {} parameters", ARGS.len())));
        }
        for (&p, &r) in params.iter().zip(&ARGS) {
            self.write(p, r)?;
        }
        for &block in &blocks {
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
                self.li(T[0], v);
                self.write(r, T[0])
            }
            "llvm.mlir.zero" | "llvm.mlir.undef" | "llvm.mlir.poison" => self.write(Ops::result(body, op)?, ZERO),
            "llvm.mul" | "llvm.sdiv" | "llvm.udiv" | "llvm.srem" | "llvm.urem" => self.libcall(op, name),
            "llvm.shl" | "llvm.lshr" | "llvm.ashr" => {
                let r = Ops::result(body, op)?;
                let signed = name == "llvm.ashr";
                self.read(Ops::operand(body, op, 0)?, T[1], signed)?;
                self.read(Ops::operand(body, op, 1)?, T[2], false)?;
                let inst = match name {
                    "llvm.shl" => Opcode::SLL,
                    "llvm.lshr" => Opcode::SRL,
                    _ => Opcode::SRA,
                };
                self.inst(inst, &[A::R(T[0]), A::R(T[1]), A::R(T[2])]);
                self.write(r, T[0])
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
                self.read(Ops::operand(body, op, 0)?, T[1], false)?;
                let load = match Ops::bits(body, r, PTR)? {
                    ..=8 => Opcode::LBU,
                    ..=16 => Opcode::LHU,
                    _ => Opcode::LW,
                };
                self.mvt(r)?;
                self.inst(load, &[A::R(T[0]), A::R(T[1]), A::I(0)]);
                self.write(r, T[0])
            }
            "llvm.store" => {
                let v = Ops::operand(body, op, 0)?;
                self.read(v, T[0], false)?;
                self.read(Ops::operand(body, op, 1)?, T[1], false)?;
                let store = match Ops::bits(body, v, PTR)? {
                    ..=8 => Opcode::SB,
                    ..=16 => Opcode::SH,
                    _ => Opcode::SW,
                };
                self.inst(store, &[A::R(T[0]), A::R(T[1]), A::I(0)]);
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
                self.jump(&values, to)
            }
            "llvm.cond_br" => {
                let (c, [(t, tv), (f, fv)]) = Ops::cond_br(body, op)?;
                self.read(c, T[0], false)?;
                let at = self.inst(Opcode::BNE, &[A::R(T[0]), A::R(ZERO), A::I(0)]);
                self.jump(&fv, f)?;
                let rel = (self.asm.here() - at) as i64;
                if rel >= 1 << 12 {
                    return Err(Error("a branch's block arguments past four kilobytes".into()));
                }
                self.asm.put(at, Opcode::BNE, &[A::R(T[0]), A::R(ZERO), A::I(rel)]);
                self.jump(&tv, t)
            }
            "llvm.return" => {
                if let Some(&v) = body[op].operands.first() {
                    self.read(v, ARGS[0], false)?;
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
        let mut ops = alloc::vec![A::R(T[0])];
        for (n, &a) in f.args.iter().enumerate() {
            if desc.operands[1 + n].kind != OperandKind::Reg {
                ops.push(A::I(imm.unwrap_or(0)));
                continue;
            }
            self.read(args[usize::from(a)], T[1 + n], signed)?;
            ops.push(A::R(T[1 + n]));
        }
        self.inst(opcode, &ops);
        self.write(r, T[0])?;
        Ok(true)
    }

    /// `X86SelectCmp`'s work in RV32I: `slt` / `sltu`, `xor` and `sltiu` for equality.
    fn icmp(&mut self, op: OpId) -> Result<(), Error> {
        let body = self.body;
        let r = Ops::result(body, op)?;
        let p = Pred::of::<ICmpPredicate>(body, op)?;
        let signed = matches!(p, ICmpPredicate::Slt | ICmpPredicate::Sle | ICmpPredicate::Sgt | ICmpPredicate::Sge);
        let (a, b) = (Ops::operand(body, op, 0)?, Ops::operand(body, op, 1)?);
        self.read(a, T[1], signed)?;
        self.read(b, T[2], signed)?;
        let (x, y) = (A::R(T[1]), A::R(T[2]));
        let t = A::R(T[0]);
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
        self.write(r, T[0])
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

    /// Block arguments copied (through the scratch slots if they overlap), then `j to`.
    fn jump(&mut self, values: &[ValueId], to: BlockId) -> Result<(), Error> {
        let moves = Ops::moves(self.body, values, to)?;
        if Ops::overlap(&moves) {
            for (i, &(s, _)) in moves.iter().enumerate() {
                self.move_slot(self.frame.scratch + SLOT * i as i32, self.frame.slot(s)?);
            }
            for (i, &(_, d)) in moves.iter().enumerate() {
                self.move_slot(self.frame.slot(d)?, self.frame.scratch + SLOT * i as i32);
            }
        } else {
            for &(s, d) in &moves {
                self.move_slot(self.frame.slot(d)?, self.frame.slot(s)?);
            }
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
