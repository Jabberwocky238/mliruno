//! i686 machine code (SSE2, cdecl) from the llvm dialect, as LLVM's fast instruction selector
//! does: the patterns of one node are `isel.gen.rs` (`scripts/isel.py`, from LLVM's `X86`
//! TableGen without 64-bit mode); what `X86FastISel.cpp` writes by hand (memory, compares,
//! branches, calls, divisions, shifts by a register) is here, and the encoding is `encode.rs`.
//!
//! At `Optimism::O0` every value lives in a frame slot (`machine::Frame`); from `O1` an integer
//! lives in `ebx`, `esi` or `edi` where the allocation (`machine::Homes`) gives it one,
//! zero-extended from its width; from `O2` a constant is put where it is read and an `icmp` only
//! its branch reads is that branch (`cmp` and `jcc`); from `O3` a float no call crosses lives in
//! `xmm3`..`xmm7` (cdecl keeps no `xmm` register across a call). Floats are computed in `xmm` registers
//! and returned in `st(0)`, as cdecl has them. Integers wider than 32 bits are not supported.

mod encode;
#[path = "isel.gen.rs"]
mod isel;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlirformat::llvm_types::LlvmType;
use mlirformat::{Attribute, Error};
use mlirformat::llvm::{FCmpPredicate, ICmpPredicate};

use super::machine::{Constant, Frame, Homes, Index, MachineCode, MachineReloc, Ops, Optimism, Pools, Pred, RelocKind, SLOT, Step, Template, fused_compares, is_call};
use crate::codegen::{Fast, FastEmit, Isd, Kinds, Mvt, OperandKind};
use crate::{BlockId, Body, Emit, OpId, ValueId};
use encode::{Asm, Cc, Mem, X};
use isel::{Class, FAST, ImmPred, Opcode, Reg};

const PTR: Mvt = Mvt::I32;

/// i686 code with SSE2 (cdecl): LLVM's fast selector, its integers in registers from `O1`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct X86Emit {
    pub optimism: Optimism,
}

impl Emit for X86Emit {
    type Output = Vec<MachineCode>;

    fn emit<X: moremath::Executor + Sync>(&self, body: &Body<'_>, op: OpId, x: &X) -> Result<Vec<MachineCode>, Error> {
        Ops::codes(body, op, x, &|f| Lower::code(body, f, self.optimism))
    }
}

impl X86Emit {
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
    #[allow(clippy::unused_self, reason = "the table has no immediate predicates on i686")]
    fn holds(self, _v: i64) -> bool {
        true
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
}

impl Opcode {
    /// Sample operands: registers of each class (a tied pair the same), immediates as wide as the
    /// encoding takes, `[esi + 0x40]`.
    fn sample(self) -> Vec<X> {
        let desc = self.desc();
        let mut out: Vec<X> = Vec::new();
        for (i, o) in desc.operands.iter().enumerate() {
            let tied = desc.tied.iter().find(|&&(a, _)| usize::from(a) == i).map(|&(_, b)| usize::from(b));
            out.push(match (tied, o.kind, o.class) {
                (Some(t), _, _) => out[t],
                (_, OperandKind::Reg, Some(c)) => X::R(c.members()[(i + 1) % c.members().len()]),
                (_, OperandKind::Mem, _) => X::M(Mem::at(Reg::ESI, 0x40)),
                (_, OperandKind::PcRel, _) => X::Rel,
                (_, OperandKind::Cond, _) => X::C(Cc::Ne),
                _ => X::I(match desc.encoding.map(|e| e.imm) {
                    Some(isel::ImmT::Imm8 | isel::ImmT::Imm8PCRel) => 0x12,
                    Some(isel::ImmT::Imm16) => 0x1234,
                    _ => 0x1234_5678,
                }),
            });
        }
        out
    }
}

impl Reg {
    fn is_xmm(self) -> bool {
        Class::FR64.members().contains(&self.unit())
    }
}

/// What one op computes in: the result and two more operands; floats in `xmm0`..`xmm2`.
const TEMPS: [Reg; 3] = [Reg::EAX, Reg::ECX, Reg::EDX];
const FTEMPS: [Reg; 3] = [Reg::XMM0, Reg::XMM1, Reg::XMM2];
const FRAME: Reg = Reg::EBP;
const SIGN32: i64 = 1 << 31;
/// The registers values live in from `O1`, which a call keeps.
const POOL: [Reg; 3] = [Reg::EBX, Reg::ESI, Reg::EDI];
/// The registers floats live in from `O3` where no call crosses them (the lowering's are `xmm0`..`xmm2`).
const FPOOL: [Reg; 5] = [Reg::XMM3, Reg::XMM4, Reg::XMM5, Reg::XMM6, Reg::XMM7];

struct Lower<'b, 'a> {
    body: &'b Body<'a>,
    asm: Asm,
    frame: Frame,
    homes: Homes<Reg>,
    /// The saved registers and their offsets from `ebp`.
    saved: Vec<(Reg, i32)>,
    optimism: Optimism,
    /// The `icmp`s each lowered as part of the branch after it (`O2`).
    fused: BTreeSet<OpId>,
    blocks: BTreeMap<BlockId, usize>,
    /// The block after the one being lowered, which its last jump falls through to.
    next: Option<BlockId>,
    fixups: Vec<(usize, BlockId)>,
    relocs: Vec<MachineReloc>,
    /// Whether the function is variadic; its parameters' stack bytes.
    variadic: bool,
    stack_in: i32,
    /// The outgoing argument area at the stack pointer (a multiple of 16): a dynamic `alloca` is past it.
    bottom: i32,
    /// The bytes of arguments the function pops as it returns: the `sret` pointer's four.
    pops: i32,
}

/// The bytes of a function's arguments (`legal.params`) or a call's (`legal.args`) the callee pops:
/// the four of an `sret` pointer (the i386 SysV ABI).
fn sret_pops(body: &Body<'_>, op: OpId, attr: &str) -> i32 {
    let sret = crate::codegen::ArgAbi::of(body, op, attr).is_some_and(|v| v.first().is_some_and(|a| a.has(crate::codegen::ArgAbi::SRET)));
    if sret { 4 } else { 0 }
}

/// An argument's bytes on the stack: four, or eight for a double.
fn stack_bytes(t: Mvt) -> i32 {
    if t == Mvt::F64 { 8 } else { 4 }
}

/// The condition codes of `X86::getX86SSEConditionCode`: whether the operands swap, the
/// condition, and a second one it is and-ed (`oeq`) or or-ed (`une`) with.
enum Both {
    One,
    And(Cc),
    Or(Cc),
}

impl<'b, 'a> Lower<'b, 'a> {
    fn code(body: &'b Body<'a>, f: OpId, optimism: Optimism) -> Result<MachineCode, Error> {
        let name = Ops::name(body, f).map_err(|e| Error(format!("x86: {}", e.0)))?;
        let at = |e: Error| Error(format!("x86: @{name}: {}", e.0));
        let region = body[f].regions()[0];
        let mut bottom = 0;
        for &block in body[region].blocks.iter() {
            for op in body.block_ops(block) {
                if body[op].name() == "llvm.call" {
                    let bytes = body[op].operands().iter().map(|&v| Ops::mvt(body, v, PTR).map(stack_bytes)).sum::<Result<i32, _>>().map_err(at)?;
                    bottom = bottom.max(bytes);
                }
            }
        }
        // `ebp` is eight bytes past a 16-byte boundary (the return address and the saved `ebp`).
        // `eax`, `ecx` and `edx` are the lowering's: no register a call clobbers is free.
        let calls_at = |op| is_call(body, op);
        let fits = |v| Ops::mvt(body, v, PTR).is_ok_and(|t| !t.is_float()) && Self::remat_of(body, optimism, v).is_none();
        let mut homes = Homes::of(body, f, optimism, Pools { kept: &POOL, clobbered: &[], calls_at: &calls_at }, fits).map_err(at)?;
        // The `xmm` homes beside the integer ones: none of them is saved.
        let floats = |v| optimism.o3() && Ops::mvt(body, v, PTR).is_ok_and(|t| t.is_float());
        homes.regs.extend(Homes::of(body, f, optimism, Pools { kept: &[], clobbered: &FPOOL, calls_at: &calls_at }, floats).map_err(at)?.regs);
        let fused = if optimism.o2() { fused_compares(body, f) } else { BTreeSet::new() };
        let saved: Vec<(Reg, i32)> = homes.saved.iter().enumerate().map(|(k, &r)| (r, -4 * (k as i32 + 1))).collect();
        let top = (4 * saved.len() as i32 + 7) / 8 * 8;
        let frame = Frame::of(body, f, top, bottom, 8).map_err(at)?;
        let variadic = matches!(body[f].get("function_type"), Some(Attribute::Type(t)) if matches!(LlvmType::try_from(&t), Ok(LlvmType::Func { vararg: true, .. })));
        let mut lower = Lower { body, asm: Asm::default(), frame, homes, saved, optimism, fused, blocks: BTreeMap::new(), next: None, fixups: Vec::new(), relocs: Vec::new(), variadic, stack_in: 0, bottom: (bottom + 15) & !15, pops: sret_pops(body, f, "legal.params") };
        lower.function().map_err(at)?;
        Ok(MachineCode { name, bytes: lower.asm.bytes, relocs: lower.relocs })
    }

    /// The integer constant `v` is, if `O2` puts it where it is read instead of anywhere.
    fn remat_of(body: &Body<'_>, optimism: Optimism, v: ValueId) -> Option<i64> {
        let def = body.def_op(v)?;
        (optimism.o2() && body[def].name() == "llvm.mlir.constant").then(|| Ops::constant(body, v)).flatten()
    }

    /// `remat_of`, as `read` gives it: sign-extended from its width, or zero-extended.
    fn remat(&self, v: ValueId, signed: bool) -> Option<i64> {
        let c = Self::remat_of(self.body, self.optimism, v)?;
        let bits = self.bits(v).ok()?;
        Some(if signed || bits >= 32 { c } else { c & ((1 << bits) - 1) })
    }

    fn inst(&mut self, op: Opcode, ops: &[X]) -> encode::Placed {
        self.asm.inst(op, ops)
    }

    fn mvt(&self, v: ValueId) -> Result<Mvt, Error> {
        Ops::mvt(self.body, v, PTR)
    }

    fn bits(&self, v: ValueId) -> Result<u32, Error> {
        Ops::bits(self.body, v, PTR)
    }

    fn mem(&self, v: ValueId, past: i32) -> Result<X, Error> {
        Ok(X::M(Mem::at(FRAME, self.frame.slot(v)? + past)))
    }

    /// `v` in the register of `class` part of `unit` (an integer zero- or sign-extended to 32 bits
    /// in it), or in the `xmm` register `unit`.
    fn read(&mut self, v: ValueId, unit: Reg, class: Class, signed: bool) -> Result<Reg, Error> {
        let t = self.mvt(v)?;
        let m = self.mem(v, 0)?;
        if class.is_float() {
            if let Some(h) = self.homes.reg(v) {
                if h != unit {
                    self.inst(Opcode::MOVAPSrr, &[X::R(unit), X::R(h)]);
                }
                return Ok(unit);
            }
            let load = if t == Mvt::F64 { Opcode::MOVSDrm } else { Opcode::MOVSSrm };
            self.inst(load, &[X::R(unit), m]);
            return Ok(unit);
        }
        let bits = self.bits(v)?;
        let e = Class::GR32.of(unit);
        if let Some(c) = self.remat(v, signed) {
            self.inst(Opcode::MOV32ri, &[X::R(e), X::I(i64::from(c as u32))]);
            return Ok(class.of(unit));
        }
        if let Some(h) = self.homes.reg(v) {
            if h != e {
                self.inst(Opcode::MOV32rr, &[X::R(e), X::R(h)]);
            }
            if signed && bits < 32 {
                let n = i64::from(32 - bits);
                self.inst(Opcode::SHL32ri, &[X::R(e), X::R(e), X::I(n)]);
                self.inst(Opcode::SAR32ri, &[X::R(e), X::R(e), X::I(n)]);
            }
            return Ok(class.of(unit));
        }
        let load = match (bits, signed) {
            (..=8, false) => Opcode::MOVZX32rm8,
            (..=8, true) => Opcode::MOVSX32rm8,
            (..=16, false) => Opcode::MOVZX32rm16,
            (..=16, true) => Opcode::MOVSX32rm16,
            _ => Opcode::MOV32rm,
        };
        self.inst(load, &[X::R(e), m]);
        if signed && !matches!(bits, 8 | 16 | 32) {
            let n = i64::from(32 - bits);
            self.inst(Opcode::SHL32ri, &[X::R(e), X::R(e), X::I(n)]);
            self.inst(Opcode::SAR32ri, &[X::R(e), X::R(e), X::I(n)]);
        }
        Ok(class.of(unit))
    }

    /// `v` in a register of `class` as `read` gives it: its own register's, or the one of `unit`
    /// it is read into.
    fn src(&mut self, v: ValueId, unit: Reg, class: Class, signed: bool) -> Result<Reg, Error> {
        if class.is_float() {
            return match self.homes.reg(v) {
                Some(h) => Ok(h),
                None => self.read(v, unit, class, signed),
            };
        }
        let width = match class {
            Class::GR8 => 8,
            Class::GR16 => 16,
            _ => 32,
        };
        match self.homes.reg(v) {
            Some(h) if (!signed || self.bits(v)? == width) && class.members().iter().any(|r| r.unit() == h) => Ok(class.of(h)),
            _ => self.read(v, unit, class, signed),
        }
    }

    /// The result `v` from `src` (an integer's bits past its width cleared first).
    fn write(&mut self, v: ValueId, src: Reg) -> Result<(), Error> {
        let t = self.mvt(v)?;
        if let Some(h) = self.homes.reg(v)
            && t.is_float()
        {
            if h != src {
                self.inst(Opcode::MOVAPSrr, &[X::R(h), X::R(src)]);
            }
            return Ok(());
        }
        if let Some(h) = self.homes.reg(v) {
            let bits = self.bits(v)?;
            let e = Class::GR32.of(src);
            if e != h {
                self.inst(Opcode::MOV32rr, &[X::R(h), X::R(e)]);
            }
            if bits < 32 {
                self.inst(Opcode::AND32ri, &[X::R(h), X::R(h), X::I((1i64 << bits) - 1)]);
            }
            return Ok(());
        }
        let m = self.mem(v, 0)?;
        if t.is_float() {
            let store = if t == Mvt::F64 { Opcode::MOVSDmr } else { Opcode::MOVSSmr };
            self.inst(store, &[m, X::R(src)]);
            return Ok(());
        }
        let bits = self.bits(v)?;
        if !matches!(bits, 8 | 16 | 32) {
            let e = Class::GR32.of(src);
            self.inst(Opcode::AND32ri, &[X::R(e), X::R(e), X::I((1i64 << bits) - 1)]);
        }
        let (store, class) = match bits {
            ..=8 => (Opcode::MOV8mr, Class::GR8),
            ..=16 => (Opcode::MOV16mr, Class::GR16),
            _ => (Opcode::MOV32mr, Class::GR32),
        };
        self.inst(store, &[m, X::R(class.of(src))]);
        Ok(())
    }

    /// The `xmm` class of a float type.
    fn fclass(t: Mvt) -> Class {
        if t == Mvt::F64 { Class::FR64 } else { Class::FR32 }
    }

    /// The result `v` from the 32-bit `e`, which holds it zero-extended from its width.
    fn put(&mut self, v: ValueId, e: Reg) -> Result<(), Error> {
        match self.homes.reg(v) {
            Some(h) if h != e => {
                self.inst(Opcode::MOV32rr, &[X::R(h), X::R(e)]);
                Ok(())
            }
            Some(_) => Ok(()),
            None => self.write(v, e),
        }
    }

    /// A value in a register into its slot (its low bytes first), for an op that reads the slot.
    fn flush(&mut self, v: ValueId) -> Result<(), Error> {
        if let Some(c) = self.remat(v, false) {
            self.inst(Opcode::MOV32ri, &[X::R(Reg::EAX), X::I(c)]);
            let m = self.mem(v, 0)?;
            self.inst(Opcode::MOV32mr, &[m, X::R(Reg::EAX)]);
        }
        if let Some(h) = self.homes.reg(v) {
            let m = self.mem(v, 0)?;
            let store = match self.mvt(v)? {
                Mvt::F64 => Opcode::MOVSDmr,
                Mvt::F32 => Opcode::MOVSSmr,
                _ => Opcode::MOV32mr,
            };
            self.inst(store, &[m, X::R(h)]);
        }
        Ok(())
    }

    /// A value in a register from its slot, after an op that wrote the slot.
    fn reload(&mut self, v: ValueId) -> Result<(), Error> {
        if let Some(h) = self.homes.reg(v) {
            let m = self.mem(v, 0)?;
            match self.mvt(v)? {
                Mvt::F64 => _ = self.inst(Opcode::MOVSDrm, &[X::R(h), m]),
                Mvt::F32 => _ = self.inst(Opcode::MOVSSrm, &[X::R(h), m]),
                _ => self.load(h, m, self.bits(v)?),
            }
        }
        Ok(())
    }

    /// An integer of `bits` from `m` into the 32-bit `e`, zero-extended.
    fn load(&mut self, e: Reg, m: X, bits: u32) {
        let op = match bits {
            ..=8 => Opcode::MOVZX32rm8,
            ..=16 => Opcode::MOVZX32rm16,
            _ => Opcode::MOV32rm,
        };
        self.inst(op, &[X::R(e), m]);
        if !matches!(bits, 8 | 16 | 32) {
            self.inst(Opcode::AND32ri, &[X::R(e), X::R(e), X::I((1i64 << bits) - 1)]);
        }
    }

    /// `bytes` bytes from `src` to `dst` through `eax`.
    fn copy(&mut self, dst: Mem, src: Mem, bytes: i32) {
        match bytes {
            1 => {
                self.inst(Opcode::MOVZX32rm8, &[X::R(Reg::EAX), X::M(src)]);
                self.inst(Opcode::MOV8mr, &[X::M(dst), X::R(Reg::AL)]);
            }
            2 => {
                self.inst(Opcode::MOVZX32rm16, &[X::R(Reg::EAX), X::M(src)]);
                self.inst(Opcode::MOV16mr, &[X::M(dst), X::R(Reg::AX)]);
            }
            _ => {
                for k in (0..bytes).step_by(4) {
                    self.inst(Opcode::MOV32rm, &[X::R(Reg::EAX), X::M(Mem { disp: src.disp + k, ..src })]);
                    self.inst(Opcode::MOV32mr, &[X::M(Mem { disp: dst.disp + k, ..dst }), X::R(Reg::EAX)]);
                }
            }
        }
    }

    fn bytes(&self, v: ValueId) -> Result<i32, Error> {
        Ok(match self.bits(v)? {
            ..=8 => 1,
            ..=16 => 2,
            ..=32 => 4,
            _ => 8,
        })
    }

    fn function(&mut self) -> Result<(), Error> {
        let body = self.body;
        self.inst(Opcode::PUSH32r, &[X::R(FRAME)]);
        self.inst(Opcode::MOV32rr, &[X::R(FRAME), X::R(Reg::ESP)]);
        let size = self.frame.size + 8;
        self.inst(Opcode::SUB32ri, &[X::R(Reg::ESP), X::R(Reg::ESP), X::I(size.into())]);
        for (r, at) in self.saved.clone() {
            self.inst(Opcode::MOV32mr, &[X::M(Mem::at(FRAME, at)), X::R(r)]);
        }
        let blocks = self.frame.blocks.clone();
        // cdecl: every parameter on the stack past the return address and the saved `ebp`.
        let mut at = 8;
        for &p in body[blocks[0]].args.iter() {
            let t = self.mvt(p)?;
            let n = if t.is_float() { stack_bytes(t) } else { self.bytes(p)? };
            self.copy(Mem::at(FRAME, self.frame.slot(p)?), Mem::at(FRAME, at), n);
            self.reload(p)?;
            at += stack_bytes(t);
        }
        self.stack_in = at - 8;
        for (i, &block) in blocks.iter().enumerate() {
            self.next = blocks.get(i + 1).copied();
            self.blocks.insert(block, self.asm.here());
            for op in body.block_ops(block) {
                self.op(op)?;
            }
        }
        for (at, block) in core::mem::take(&mut self.fixups) {
            let target = self.blocks[&block];
            self.asm.patch(at, 4, target);
        }
        Ok(())
    }

    fn op(&mut self, op: OpId) -> Result<(), Error> {
        let body = self.body;
        let name: &str = &body[op].name();
        // A constant put where it is read, a compare lowered with its branch.
        if self.fused.contains(&op) || name == "llvm.mlir.constant" && body[op].results.first().is_some_and(|&r| self.remat(r, false).is_some()) {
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
                if let Some(h) = self.homes.reg(r)
                    && !t.is_float()
                {
                    self.inst(Opcode::MOV32ri, &[X::R(h), X::I(i64::from(bits as u32))]);
                    return self.write(r, h);
                }
                for k in 0..if t == Mvt::F64 { 2 } else { 1 } {
                    self.inst(Opcode::MOV32ri, &[X::R(Reg::EAX), X::I(i64::from((bits >> (32 * k)) as u32))]);
                    if t.is_float() {
                        let m = self.mem(r, 4 * k)?;
                        self.inst(Opcode::MOV32mr, &[m, X::R(Reg::EAX)]);
                    } else {
                        self.write(r, Reg::EAX)?;
                    }
                }
                if t.is_float() { self.reload(r) } else { Ok(()) }
            }
            "llvm.mlir.zero" | "llvm.mlir.undef" | "llvm.mlir.poison" => {
                let r = Ops::result(body, op)?;
                self.inst(Opcode::XOR32rr, &[X::R(Reg::EAX), X::R(Reg::EAX), X::R(Reg::EAX)]);
                if self.homes.reg(r).is_some() && !self.mvt(r)?.is_float() {
                    return self.write(r, Reg::EAX);
                }
                for k in 0..SLOT / 4 {
                    let m = self.mem(r, 4 * k)?;
                    self.inst(Opcode::MOV32mr, &[m, X::R(Reg::EAX)]);
                }
                self.reload(r)
            }
            "llvm.shl" | "llvm.lshr" | "llvm.ashr" => self.shift(op, name),
            "llvm.sdiv" | "llvm.udiv" | "llvm.srem" | "llvm.urem" => self.divide(op, name),
            "llvm.mul" => {
                let r = Ops::result(body, op)?;
                let a = self.read(Ops::operand(body, op, 0)?, Reg::EAX, Class::GR32, false)?;
                let b = self.src(Ops::operand(body, op, 1)?, Reg::ECX, Class::GR32, false)?;
                self.inst(Opcode::IMUL32rr, &[X::R(a), X::R(a), X::R(b)]);
                self.write(r, Reg::EAX)
            }
            "llvm.icmp" => self.icmp(op),
            "llvm.fcmp" => self.fcmp(op),
            "llvm.fneg" => {
                let (r, a) = (Ops::result(body, op)?, Ops::operand(body, op, 0)?);
                let high = if self.mvt(a)? == Mvt::F64 { 4 } else { 0 };
                self.flush(a)?;
                self.copy(Mem::at(FRAME, self.frame.slot(r)?), Mem::at(FRAME, self.frame.slot(a)?), SLOT);
                let m = self.mem(r, high)?;
                self.inst(Opcode::MOV32rm, &[X::R(Reg::EAX), m]);
                self.inst(Opcode::XOR32ri, &[X::R(Reg::EAX), X::R(Reg::EAX), X::I(SIGN32)]);
                self.inst(Opcode::MOV32mr, &[m, X::R(Reg::EAX)]);
                self.reload(r)
            }
            "llvm.select" => {
                let r = Ops::result(body, op)?;
                let (c, t, e) = (Ops::operand(body, op, 0)?, Ops::operand(body, op, 1)?, Ops::operand(body, op, 2)?);
                let c = self.src(c, Reg::EAX, Class::GR32, false)?;
                self.inst(Opcode::TEST32rr, &[X::R(c), X::R(c)]);
                if !self.mvt(r)?.is_float() {
                    self.read(e, Reg::ECX, Class::GR32, false)?;
                    let t = self.src(t, Reg::EDX, Class::GR32, false)?;
                    self.inst(Opcode::CMOV32rr, &[X::R(Reg::ECX), X::R(Reg::ECX), X::R(t), X::C(Cc::Ne)]);
                    return self.write(r, Reg::ECX);
                }
                // A float's words, chosen in its slot (`mov` keeps the flags).
                self.flush(t)?;
                self.flush(e)?;
                for k in 0..SLOT / 4 {
                    let (em, tm, rm) = (self.mem(e, 4 * k)?, self.mem(t, 4 * k)?, self.mem(r, 4 * k)?);
                    self.inst(Opcode::MOV32rm, &[X::R(Reg::ECX), em]);
                    self.inst(Opcode::MOV32rm, &[X::R(Reg::EDX), tm]);
                    self.inst(Opcode::CMOV32rr, &[X::R(Reg::ECX), X::R(Reg::ECX), X::R(Reg::EDX), X::C(Cc::Ne)]);
                    self.inst(Opcode::MOV32mr, &[rm, X::R(Reg::ECX)]);
                }
                self.reload(r)
            }
            "llvm.zext" | "llvm.sext" | "llvm.trunc" | "llvm.ptrtoint" | "llvm.inttoptr" => {
                let r = Ops::result(body, op)?;
                self.read(Ops::operand(body, op, 0)?, Reg::EAX, Class::GR32, name == "llvm.sext")?;
                self.write(r, Reg::EAX)
            }
            "llvm.bitcast" => {
                let (r, a) = (Ops::result(body, op)?, Ops::operand(body, op, 0)?);
                self.flush(a)?;
                self.copy(Mem::at(FRAME, self.frame.slot(r)?), Mem::at(FRAME, self.frame.slot(a)?), SLOT);
                self.reload(r)
            }
            "llvm.sitofp" | "llvm.uitofp" => {
                let (r, a) = (Ops::result(body, op)?, Ops::operand(body, op, 0)?);
                let signed = name == "llvm.sitofp";
                if !signed && self.bits(a)? >= 32 {
                    // exactly in a double: half of it (and its low bit) doubled; a float rounded once from it
                    let src = self.read(a, Reg::EAX, Class::GR32, false)?;
                    if src != Reg::EAX {
                        self.inst(Opcode::MOV32rr, &[X::R(Reg::EAX), X::R(src)]);
                    }
                    let (x, y) = (Class::FR64.of(FTEMPS[0]), Class::FR64.of(FTEMPS[1]));
                    self.inst(Opcode::MOV32rr, &[X::R(Reg::ECX), X::R(Reg::EAX)]);
                    self.inst(Opcode::SHR32ri, &[X::R(Reg::ECX), X::R(Reg::ECX), X::I(1)]);
                    self.inst(Opcode::CVTSI2SDrr, &[X::R(x), X::R(Reg::ECX)]);
                    self.inst(Opcode::ADDSDrr, &[X::R(x), X::R(x), X::R(x)]);
                    self.inst(Opcode::AND32ri, &[X::R(Reg::EAX), X::R(Reg::EAX), X::I(1)]);
                    self.inst(Opcode::CVTSI2SDrr, &[X::R(y), X::R(Reg::EAX)]);
                    self.inst(Opcode::ADDSDrr, &[X::R(x), X::R(x), X::R(y)]);
                    if self.mvt(r)? == Mvt::F32 {
                        self.inst(Opcode::CVTSD2SSrr, &[X::R(Class::FR32.of(FTEMPS[0])), X::R(x)]);
                    }
                    return self.write(r, FTEMPS[0]);
                }
                let src = self.read(a, Reg::EAX, Class::GR32, signed)?;
                let (cvt, class) = if self.mvt(r)? == Mvt::F64 { (Opcode::CVTSI2SDrr, Class::FR64) } else { (Opcode::CVTSI2SSrr, Class::FR32) };
                self.inst(cvt, &[X::R(class.of(FTEMPS[0])), X::R(src)]);
                self.write(r, FTEMPS[0])
            }
            "llvm.fptosi" | "llvm.fptoui" => {
                let (r, a) = (Ops::result(body, op)?, Ops::operand(body, op, 0)?);
                let from = self.mvt(a)?;
                if name == "llvm.fptoui" && self.bits(r)? >= 32 {
                    // 2^31 and up: converted less 2^31, the top bit set again (in a double)
                    let (x, c) = (Class::FR64.of(FTEMPS[0]), Class::FR64.of(FTEMPS[1]));
                    let v = self.read(a, FTEMPS[2], Self::fclass(from), false)?;
                    if from == Mvt::F32 {
                        self.inst(Opcode::CVTSS2SDrr, &[X::R(x), X::R(v)]);
                    } else {
                        self.inst(Opcode::MOVAPSrr, &[X::R(x), X::R(v)]);
                    }
                    self.inst(Opcode::MOV32ri, &[X::R(Reg::EAX), X::I(1 << 30)]);
                    self.inst(Opcode::CVTSI2SDrr, &[X::R(c), X::R(Reg::EAX)]);
                    self.inst(Opcode::ADDSDrr, &[X::R(c), X::R(c), X::R(c)]);
                    self.inst(Opcode::UCOMISDrr, &[X::R(x), X::R(c)]);
                    let big = self.inst(Opcode::JCC_1, &[X::Rel, X::C(Cc::Ae)]).imm.expect("a jump");
                    self.inst(Opcode::CVTTSD2SIrr, &[X::R(Reg::EAX), X::R(x)]);
                    let done = self.inst(Opcode::JMP_1, &[X::Rel]).imm.expect("a jump");
                    let here = self.asm.here();
                    self.asm.patch(big, 1, here);
                    self.inst(Opcode::SUBSDrr, &[X::R(x), X::R(x), X::R(c)]);
                    self.inst(Opcode::CVTTSD2SIrr, &[X::R(Reg::EAX), X::R(x)]);
                    self.inst(Opcode::XOR32ri, &[X::R(Reg::EAX), X::R(Reg::EAX), X::I(SIGN32)]);
                    let here = self.asm.here();
                    self.asm.patch(done, 1, here);
                    return self.write(r, Reg::EAX);
                }
                let x = self.read(a, FTEMPS[1], if from == Mvt::F64 { Class::FR64 } else { Class::FR32 }, false)?;
                let cvt = if from == Mvt::F64 { Opcode::CVTTSD2SIrr } else { Opcode::CVTTSS2SIrr };
                self.inst(cvt, &[X::R(Reg::EAX), X::R(x)]);
                self.write(r, Reg::EAX)
            }
            "llvm.load" => {
                let r = Ops::result(body, op)?;
                let p = self.src(Ops::operand(body, op, 0)?, Reg::ECX, Class::GR32, false)?;
                if !self.mvt(r)?.is_float() {
                    self.load(Reg::EAX, X::M(Mem::at(p, 0)), self.bits(r)?);
                    return self.write(r, Reg::EAX);
                }
                let n = if self.mvt(r)?.is_float() { stack_bytes(self.mvt(r)?) } else { self.bytes(r)? };
                self.copy(Mem::at(FRAME, self.frame.slot(r)?), Mem::at(p, 0), n);
                self.reload(r)
            }
            "llvm.store" => {
                let v = Ops::operand(body, op, 0)?;
                let p = self.src(Ops::operand(body, op, 1)?, Reg::ECX, Class::GR32, false)?;
                if !self.mvt(v)?.is_float() {
                    let (store, class) = match self.bits(v)? {
                        ..=8 => (Opcode::MOV8mr, Class::GR8),
                        ..=16 => (Opcode::MOV16mr, Class::GR16),
                        _ => (Opcode::MOV32mr, Class::GR32),
                    };
                    let x = self.src(v, Reg::EAX, class, false)?;
                    self.inst(store, &[X::M(Mem::at(p, 0)), X::R(x)]);
                    return Ok(());
                }
                let n = if self.mvt(v)?.is_float() { stack_bytes(self.mvt(v)?) } else { self.bytes(v)? };
                self.flush(v)?;
                self.copy(Mem::at(p, 0), Mem::at(FRAME, self.frame.slot(v)?), n);
                Ok(())
            }
            "llvm.getelementptr" => {
                let r = Ops::result(body, op)?;
                let (base, index) = Ops::gep(body, op, PTR)?;
                let a = self.read(base, Reg::EAX, Class::GR32, false)?;
                match index {
                    Index::Bytes(0) => {}
                    Index::Bytes(n) => {
                        self.inst(Opcode::ADD32ri, &[X::R(a), X::R(a), X::I(i64::from(n as i32))]);
                    }
                    Index::Scaled(i, shift) => {
                        let b = self.read(i, Reg::ECX, Class::GR32, true)?;
                        if shift > 0 {
                            self.inst(Opcode::SHL32ri, &[X::R(b), X::R(b), X::I(shift.into())]);
                        }
                        self.inst(Opcode::ADD32rr, &[X::R(a), X::R(a), X::R(b)]);
                    }
                }
                self.write(r, Reg::EAX)
            }
            "llvm.alloca" => {
                let r = Ops::result(body, op)?;
                let Some(&at) = self.frame.allocas.get(&r) else {
                    // the stack lowered by the bytes rounded up to 16, the area past the outgoing arguments
                    let n = self.read(Ops::operand(body, op, 0)?, Reg::EAX, Class::GR32, false)?;
                    self.inst(Opcode::ADD32ri, &[X::R(n), X::R(n), X::I(15)]);
                    self.inst(Opcode::AND32ri, &[X::R(n), X::R(n), X::I(-16)]);
                    self.inst(Opcode::SUB32rr, &[X::R(Reg::ESP), X::R(Reg::ESP), X::R(n)]);
                    self.inst(Opcode::LEA32r, &[X::R(Reg::EAX), X::M(Mem::at(Reg::ESP, self.bottom))]);
                    return self.write(r, Reg::EAX);
                };
                self.inst(Opcode::LEA32r, &[X::R(Reg::EAX), X::M(Mem::at(FRAME, at))]);
                self.write(r, Reg::EAX)
            }
            "llvm.call" => self.call(op),
            "llvm.mlir.addressof" => {
                let r = Ops::result(body, op)?;
                let sym = match body[op].get("global_name") {
                    Some(a) => String::from(crate::Attrs::as_symbol(&a)?),
                    None => return Err(Error("llvm.mlir.addressof without a symbol".into())),
                };
                let imm = self.inst(Opcode::MOV32ri, &[X::R(Reg::EAX), X::I(0)]).imm.expect("an immediate");
                self.relocs.push(MachineReloc { offset: imm, symbol: sym, kind: RelocKind::Abs32 });
                self.write(r, Reg::EAX)
            }
            "llvm.intr.stacksave" => {
                let r = Ops::result(body, op)?;
                self.inst(Opcode::MOV32rr, &[X::R(Reg::EAX), X::R(Reg::ESP)]);
                self.write(r, Reg::EAX)
            }
            "llvm.intr.stackrestore" => {
                let p = self.src(Ops::operand(body, op, 0)?, Reg::EAX, Class::GR32, false)?;
                self.inst(Opcode::MOV32rr, &[X::R(Reg::ESP), X::R(p)]);
                Ok(())
            }
            "llvm.fence" => {
                self.asm.bytes.extend_from_slice(&[0x0f, 0xae, 0xf0]); // mfence
                Ok(())
            }
            "llvm.intr.vastart" => {
                if !self.variadic {
                    return Err(Error("va_start in a function that is not variadic".into()));
                }
                let ap = self.src(Ops::operand(body, op, 0)?, Reg::ECX, Class::GR32, false)?;
                self.inst(Opcode::LEA32r, &[X::R(Reg::EAX), X::M(Mem::at(FRAME, 8 + self.stack_in))]);
                self.inst(Opcode::MOV32mr, &[X::M(Mem::at(ap, 0)), X::R(Reg::EAX)]);
                Ok(())
            }
            "llvm.intr.threadlocal.address" => {
                // local-exec: `gs:0` is the thread pointer, the variable at its offset from it
                let r = Ops::result(body, op)?;
                let sym = match body[op].get("global_name") {
                    Some(a) => String::from(crate::Attrs::as_symbol(&a)?),
                    None => return Err(Error("a thread-local address without a symbol".into())),
                };
                self.asm.bytes.extend_from_slice(&[0x65, 0xa1, 0, 0, 0, 0]); // mov eax, gs:0
                self.asm.bytes.extend_from_slice(&[0x8d, 0x80]); // lea eax, [eax + sym@ntpoff]
                let at = self.asm.here();
                self.asm.bytes.extend_from_slice(&[0; 4]);
                self.relocs.push(MachineReloc { offset: at, symbol: sym, kind: RelocKind::Tls });
                self.write(r, Reg::EAX)
            }
            "llvm.fpext" | "llvm.fptrunc" => {
                let (r, a) = (Ops::result(body, op)?, Ops::operand(body, op, 0)?);
                let ext = name == "llvm.fpext";
                let x = self.read(a, FTEMPS[1], if ext { Class::FR32 } else { Class::FR64 }, false)?;
                self.inst(if ext { Opcode::CVTSS2SDrr } else { Opcode::CVTSD2SSrr }, &[X::R(FTEMPS[0]), X::R(x)]);
                self.write(r, FTEMPS[0])
            }
            "llvm.inline_asm" => self.inline_asm(op),
            "llvm.br" => {
                let to = *body[op].successors().first().ok_or_else(|| Error("llvm.br without a successor".into()))?;
                let values: Vec<ValueId> = body[op].operands().iter().copied().collect();
                self.jump(&values, to, true)
            }
            "llvm.cond_br" => {
                let (c, [(t, tv), (e, ev)]) = Ops::cond_br(body, op)?;
                // To the false block's copies, past the true one's.
                let unless = match body.def_op(c).filter(|d| self.fused.contains(d)) {
                    Some(cmp) => Self::negate(self.compare(cmp)?),
                    None => {
                        let c = self.src(c, Reg::EAX, Class::GR32, false)?;
                        self.inst(Opcode::TEST32rr, &[X::R(c), X::R(c)]);
                        Cc::E
                    }
                };
                let to_false = self.inst(Opcode::JCC_4, &[X::Rel, X::C(unless)]).imm.expect("a jump");
                self.jump(&tv, t, false)?;
                let here = self.asm.here();
                self.asm.patch(to_false, 4, here);
                self.jump(&ev, e, true)
            }
            "llvm.return" => {
                if let Some(&v) = body[op].operands().first() {
                    // A float is returned in `st(0)`, loaded from its slot.
                    if self.mvt(v)?.is_float() {
                        self.flush(v)?;
                    }
                    match self.mvt(v)? {
                        Mvt::F32 => {
                            let m = self.mem(v, 0)?;
                            self.inst(Opcode::LD_F32m, &[m]);
                        }
                        Mvt::F64 => {
                            let m = self.mem(v, 0)?;
                            self.inst(Opcode::LD_F64m, &[m]);
                        }
                        _ => {
                            let x = self.read(v, Reg::EAX, Class::GR32, false)?;
                            if x != Reg::EAX {
                                self.inst(Opcode::MOV32rr, &[X::R(Reg::EAX), X::R(x)]);
                            }
                        }
                    }
                }
                // the high half of a split `i64` in `edx`
                if let Some(&v) = body[op].operands().get(1) {
                    let x = self.read(v, Reg::EDX, Class::GR32, false)?;
                    if x != Reg::EDX {
                        self.inst(Opcode::MOV32rr, &[X::R(Reg::EDX), X::R(x)]);
                    }
                }
                for (r, at) in self.saved.clone() {
                    self.inst(Opcode::MOV32rm, &[X::R(r), X::M(Mem::at(FRAME, at))]);
                }
                self.inst(Opcode::MOV32rr, &[X::R(Reg::ESP), X::R(FRAME)]);
                self.inst(Opcode::POP32r, &[X::R(FRAME)]);
                if self.pops > 0 {
                    // `ret $n`
                    self.asm.bytes.extend_from_slice(&[0xc2, self.pops as u8, 0]);
                } else {
                    self.inst(Opcode::RET32, &[X::I(0)]);
                }
                Ok(())
            }
            "llvm.unreachable" => {
                self.inst(Opcode::TRAP, &[]);
                Ok(())
            }
            other => Err(Error(format!("{other} is not supported"))),
        }
    }

    /// A node a pattern of the fast selector takes: `false` if none does.
    fn fast(&mut self, op: OpId, node: Isd) -> Result<bool, Error> {
        let body = self.body;
        let args: Vec<ValueId> = body[op].operands().iter().copied().collect();
        let (Some(&first), Some(&r)) = (args.first(), body[op].results.first()) else { return Ok(false) };
        if args.len() > 2 {
            return Ok(false);
        }
        let (vt, ret) = (self.mvt(first)?.legal(), self.mvt(r)?.legal());
        // An `i1` or `i7` is not the `i8` it is selected as when its sign is read.
        let exact = |s: &Self, v: ValueId| -> Result<bool, Error> { Ok(s.mvt(v)?.is_float() || s.bits(v)? == s.mvt(v)?.legal().bits()) };
        if matches!(node, Isd::SignExtend | Isd::Sra | Isd::SintToFp) && (!exact(self, first)? || !exact(self, r)?) {
            return Ok(false);
        }
        let imm = if args.len() == 2 { Ops::constant(body, args[1]) } else { None };
        let kinds = if args.len() == 1 { Kinds::R } else { Kinds::Rr };
        let pick = imm.and_then(|i| Fast::find(FAST, node, vt, ret, Kinds::Ri, Some(i), ImmPred::holds)).map(|f| (f, imm));
        let Some((f, imm)) = pick.or_else(|| Fast::find(FAST, node, vt, ret, kinds, None, ImmPred::holds).map(|f| (f, None))) else {
            return Ok(false);
        };
        let signed = matches!(node, Isd::SignExtend | Isd::Sra | Isd::SintToFp);
        let (opcode, class) = match f.emit {
            FastEmit::Inst(o, c) => (o, c),
            FastEmit::Extract(_) => {
                self.read(first, Reg::EAX, Class::GR32, false)?;
                self.write(r, Reg::EAX)?;
                return Ok(true);
            }
        };
        let desc = opcode.desc();
        if desc.encoding.is_none() {
            return Ok(false);
        }
        let mut taken: Vec<Reg> = Vec::new();
        for &(k, phys) in f.copies {
            let v = args[usize::from(k)];
            self.read(v, phys.unit(), Class::GR32, signed)?;
            taken.push(phys.unit());
        }
        let tied = desc.tied.contains(&(1, 0));
        // A 32-bit result straight in its register (`esi` and `edi` have no 8-bit part).
        let dst = match self.homes.reg(r) {
            Some(h) if (class == Class::GR32 || class.is_float()) && desc.outs == 1 && f.copies.is_empty() => h,
            _ if class.is_float() => FTEMPS[0],
            _ => TEMPS[0],
        };
        let mut temps: Vec<Reg> = TEMPS.iter().chain(&FTEMPS).copied().filter(|t| !taken.contains(t) && *t != dst).collect();
        let outs = usize::from(desc.outs);
        let mut ops: Vec<X> = Vec::new();
        if outs == 1 {
            ops.push(X::R(class.of(dst)));
        }
        for (n, &a) in f.args.iter().enumerate() {
            let o = desc.operands[outs + n];
            if o.kind != OperandKind::Reg {
                ops.push(X::I(imm.unwrap_or(0)));
                continue;
            }
            let c = o.class.unwrap_or(class);
            let v = args[usize::from(a)];
            if tied && outs + n == 1 {
                ops.push(X::R(self.read(v, dst, c, signed)?));
                continue;
            }
            let pos = temps.iter().position(|t| t.is_xmm() == c.is_float()).ok_or_else(|| Error("out of temporaries".into()))?;
            let t = temps.remove(pos);
            ops.push(X::R(self.src(v, t, c, signed)?));
        }
        self.inst(opcode, &ops);
        let out = if outs == 1 { class.of(dst) } else { *desc.defs.first().ok_or_else(|| Error(format!("{} has no result", opcode.name())))? };
        self.write(r, out)?;
        Ok(true)
    }

    /// `X86FastISel::X86SelectShift`: the amount in `cl`, in 32 bits.
    fn shift(&mut self, op: OpId, name: &str) -> Result<(), Error> {
        let body = self.body;
        let r = Ops::result(body, op)?;
        let opcode = match name {
            "llvm.shl" => Opcode::SHL32rCL,
            "llvm.lshr" => Opcode::SHR32rCL,
            _ => Opcode::SAR32rCL,
        };
        self.read(Ops::operand(body, op, 1)?, Reg::ECX, Class::GR32, false)?;
        self.read(Ops::operand(body, op, 0)?, Reg::EAX, Class::GR32, name == "llvm.ashr")?;
        self.inst(opcode, &[X::R(Reg::EAX), X::R(Reg::EAX)]);
        self.write(r, Reg::EAX)
    }

    /// `X86FastISel::X86SelectDivRem`: `cdq` + `idiv`, or zeroed `edx` + `div`, on operands
    /// extended to 32 bits.
    fn divide(&mut self, op: OpId, name: &str) -> Result<(), Error> {
        let body = self.body;
        let r = Ops::result(body, op)?;
        let signed = matches!(name, "llvm.sdiv" | "llvm.srem");
        let y = self.src(Ops::operand(body, op, 1)?, Reg::ECX, Class::GR32, signed)?;
        self.read(Ops::operand(body, op, 0)?, Reg::EAX, Class::GR32, signed)?;
        if signed {
            self.inst(Opcode::CDQ, &[]);
        } else {
            self.inst(Opcode::XOR32rr, &[X::R(Reg::EDX), X::R(Reg::EDX), X::R(Reg::EDX)]);
        }
        self.inst(if signed { Opcode::IDIV32r } else { Opcode::DIV32r }, &[X::R(y)]);
        self.write(r, if matches!(name, "llvm.srem" | "llvm.urem") { Reg::EDX } else { Reg::EAX })
    }

    fn icmp(&mut self, op: OpId) -> Result<(), Error> {
        let r = Ops::result(self.body, op)?;
        let cc = self.compare(op)?;
        self.inst(Opcode::SETCCr, &[X::R(Reg::AL), X::C(cc)]);
        self.inst(Opcode::MOVZX32rr8, &[X::R(Reg::EAX), X::R(Reg::AL)]);
        self.put(r, Reg::EAX)
    }

    /// The `cmp` of an `icmp`'s operands (`cmp reg, imm` against a constant put there), and the
    /// condition that holds when the predicate does.
    fn compare(&mut self, op: OpId) -> Result<Cc, Error> {
        let body = self.body;
        let p = Pred::of::<ICmpPredicate>(body, op)?;
        let (cc, signed) = match p {
            ICmpPredicate::Eq => (Cc::E, false),
            ICmpPredicate::Ne => (Cc::Ne, false),
            ICmpPredicate::Slt => (Cc::L, true),
            ICmpPredicate::Sle => (Cc::Le, true),
            ICmpPredicate::Sgt => (Cc::G, true),
            ICmpPredicate::Sge => (Cc::Ge, true),
            ICmpPredicate::Ult => (Cc::B, false),
            ICmpPredicate::Ule => (Cc::Be, false),
            ICmpPredicate::Ugt => (Cc::A, false),
            ICmpPredicate::Uge => (Cc::Ae, false),
        };
        let x = self.src(Ops::operand(body, op, 0)?, Reg::ECX, Class::GR32, signed)?;
        let b = Ops::operand(body, op, 1)?;
        if let Some(c) = self.remat(b, signed) {
            self.inst(Opcode::CMP32ri, &[X::R(x), X::I(i64::from(c as u32))]);
        } else {
            let y = self.src(b, Reg::EDX, Class::GR32, signed)?;
            self.inst(Opcode::CMP32rr, &[X::R(x), X::R(y)]);
        }
        Ok(cc)
    }

    /// The condition that holds when `cc` does not.
    fn negate(cc: Cc) -> Cc {
        match cc {
            Cc::O => Cc::No,
            Cc::No => Cc::O,
            Cc::B => Cc::Ae,
            Cc::Ae => Cc::B,
            Cc::E => Cc::Ne,
            Cc::Ne => Cc::E,
            Cc::Be => Cc::A,
            Cc::A => Cc::Be,
            Cc::S => Cc::Ns,
            Cc::Ns => Cc::S,
            Cc::P => Cc::Np,
            Cc::Np => Cc::P,
            Cc::L => Cc::Ge,
            Cc::Ge => Cc::L,
            Cc::Le => Cc::G,
            Cc::G => Cc::Le,
        }
    }

    fn fcmp(&mut self, op: OpId) -> Result<(), Error> {
        let body = self.body;
        let r = Ops::result(body, op)?;
        let pred = Pred::of::<FCmpPredicate>(body, op)?;
        let (a, b) = (Ops::operand(body, op, 0)?, Ops::operand(body, op, 1)?);
        let (swap, cc, both) = match pred {
            FCmpPredicate::False | FCmpPredicate::True => {
                self.inst(Opcode::MOV32ri, &[X::R(Reg::EAX), X::I(i64::from(pred == FCmpPredicate::True))]);
                return self.write(r, Reg::EAX);
            }
            FCmpPredicate::Oeq => (false, Cc::E, Both::And(Cc::Np)),
            FCmpPredicate::Une => (false, Cc::Ne, Both::Or(Cc::P)),
            FCmpPredicate::Ogt => (false, Cc::A, Both::One),
            FCmpPredicate::Oge => (false, Cc::Ae, Both::One),
            FCmpPredicate::Olt => (true, Cc::A, Both::One),
            FCmpPredicate::Ole => (true, Cc::Ae, Both::One),
            FCmpPredicate::Ugt => (true, Cc::B, Both::One),
            FCmpPredicate::Uge => (true, Cc::Be, Both::One),
            FCmpPredicate::Ult => (false, Cc::B, Both::One),
            FCmpPredicate::Ule => (false, Cc::Be, Both::One),
            FCmpPredicate::One => (false, Cc::Ne, Both::One),
            FCmpPredicate::Ueq => (false, Cc::E, Both::One),
            FCmpPredicate::Ord => (false, Cc::Np, Both::One),
            FCmpPredicate::Uno => (false, Cc::P, Both::One),
        };
        let (x, y) = if swap { (b, a) } else { (a, b) };
        let t = self.mvt(x)?;
        let class = if t == Mvt::F32 { Class::FR32 } else { Class::FR64 };
        let xr = self.read(x, FTEMPS[0], class, false)?;
        let yr = self.read(y, FTEMPS[1], class, false)?;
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
        self.write(r, Reg::EAX)
    }

    /// `X86FastISel::fastLowerCall` for cdecl: the arguments at the stack pointer, the callee's
    /// absolute address in `eax` (`R_386_32`), a float result from `st(0)`.
    fn call(&mut self, op: OpId) -> Result<(), Error> {
        let body = self.body;
        let callee = Template::callee(body, op).map(String::from);
        let mut at = 0;
        let all: Vec<ValueId> = body[op].operands().iter().copied().collect();
        let (target, args) = if callee.is_some() { (None, &all[..]) } else { (Some(all[0]), &all[1..]) };
        for &v in args {
            let t = self.mvt(v)?;
            if t.is_float() {
                self.flush(v)?;
                self.copy(Mem::at(Reg::ESP, at), Mem::at(FRAME, self.frame.slot(v)?), stack_bytes(t));
            } else {
                self.read(v, Reg::EAX, Class::GR32, false)?;
                self.inst(Opcode::MOV32mr, &[X::M(Mem::at(Reg::ESP, at)), X::R(Reg::EAX)]);
            }
            at += stack_bytes(t);
        }
        match (callee, target) {
            (Some(callee), _) => {
                let imm = self.inst(Opcode::MOV32ri, &[X::R(Reg::EAX), X::I(0)]).imm.expect("an immediate");
                self.relocs.push(MachineReloc { offset: imm, symbol: callee, kind: RelocKind::Abs32 });
            }
            (None, Some(t)) => {
                let x = self.read(t, Reg::EAX, Class::GR32, false)?;
                if x != Reg::EAX {
                    self.inst(Opcode::MOV32rr, &[X::R(Reg::EAX), X::R(x)]);
                }
            }
            (None, None) => return Err(Error("a call without a callee".into())),
        }
        self.inst(Opcode::CALL32r, &[X::R(Reg::EAX)]);
        // the callee popped its `sret` pointer: the outgoing area back where it was
        let popped = sret_pops(body, op, "legal.args");
        if popped > 0 {
            self.inst(Opcode::SUB32ri, &[X::R(Reg::ESP), X::R(Reg::ESP), X::I(popped.into())]);
        }
        if let Some(&r) = body[op].results.get(1) {
            // the high half of a split `i64` from `edx`, before `eax` is written
            self.write(r, Reg::EDX)?;
        }
        if let Some(&r) = body[op].results.first() {
            match self.mvt(r)? {
                Mvt::F32 => {
                    let m = self.mem(r, 0)?;
                    self.inst(Opcode::ST_FP32m, &[m]);
                    self.reload(r)?;
                }
                Mvt::F64 => {
                    let m = self.mem(r, 0)?;
                    self.inst(Opcode::ST_FP64m, &[m]);
                    self.reload(r)?;
                }
                _ => self.write(r, Reg::EAX)?,
            }
        }
        Ok(())
    }

    /// Block arguments copied (`Homes::copies`), then `jmp to`, unless `last` (the block's last
    /// instruction) and `to` comes next.
    fn jump(&mut self, values: &[ValueId], to: BlockId, last: bool) -> Result<(), Error> {
        let moves = Ops::moves(self.body, values, to)?;
        let at = |o: i32| Mem::at(FRAME, o);
        // A float through `xmm0`, an integer through `eax`, zero-extended.
        for step in self.homes.copies(&self.frame, &moves)? {
            match step {
                Step::Copy(s, d) if self.mvt(s)?.is_float() => {
                    let x = self.src(s, FTEMPS[0], Self::fclass(self.mvt(s)?), false)?;
                    self.write(d, x)?;
                }
                Step::Copy(s, d) => {
                    let x = self.src(s, Reg::EAX, Class::GR32, false)?;
                    self.put(d, x)?;
                }
                Step::Stash(s, k) => {
                    let scratch = at(self.frame.scratch + SLOT * k as i32);
                    let t = self.mvt(s)?;
                    if t.is_float() {
                        let x = self.src(s, FTEMPS[0], Self::fclass(t), false)?;
                        self.inst(if t == Mvt::F64 { Opcode::MOVSDmr } else { Opcode::MOVSSmr }, &[X::M(scratch), X::R(x)]);
                    } else {
                        let x = self.src(s, Reg::EAX, Class::GR32, false)?;
                        self.inst(Opcode::MOV32mr, &[X::M(scratch), X::R(x)]);
                    }
                }
                Step::Unstash(k, d) => {
                    let scratch = at(self.frame.scratch + SLOT * k as i32);
                    let t = self.mvt(d)?;
                    if t.is_float() {
                        self.inst(if t == Mvt::F64 { Opcode::MOVSDrm } else { Opcode::MOVSSrm }, &[X::R(FTEMPS[0]), X::M(scratch)]);
                        self.write(d, FTEMPS[0])?;
                    } else {
                        self.inst(Opcode::MOV32rm, &[X::R(Reg::EAX), X::M(scratch)]);
                        self.put(d, Reg::EAX)?;
                    }
                }
            }
        }
        if last && self.next == Some(to) {
            return Ok(());
        }
        let fix = self.inst(Opcode::JMP_4, &[X::Rel]).imm.expect("a jump");
        self.fixups.push((fix, to));
        Ok(())
    }

    /// `asm` with register operands (`=r` / `r`): each in `eax`, `ecx`, `edx` in turn, `$N` named
    /// by it, the AT&T text assembled as `lea (b,i), d`, `mov` and the two-operand `add`, `sub`,
    /// `and`, `or`, `xor`, `imul` (the rest of an assembler is M6's).
    fn inline_asm(&mut self, op: OpId) -> Result<(), Error> {
        let body = self.body;
        let text = body[op].get_str("asm_string").unwrap_or_default();
        let constraints = body[op].get_str("constraints").unwrap_or_default();
        let ins: Vec<ValueId> = body[op].operands().iter().copied().collect();
        let outs: Vec<ValueId> = body[op].results.iter().copied().collect();
        const REGS: [Reg; 3] = [Reg::EAX, Reg::ECX, Reg::EDX];
        const NAMES: [&str; 3] = ["eax", "ecx", "edx"];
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
        if n > REGS.len() || nout != outs.len() || n - nout != ins.len() {
            return Err(Error("an asm whose constraints do not match its operands".into()));
        }
        for (i, &v) in ins.iter().enumerate() {
            let r = REGS[nout + i];
            let x = self.read(v, r, Class::GR32, false)?;
            if x != r {
                self.inst(Opcode::MOV32rr, &[X::R(r), X::R(x)]);
            }
        }
        let mut text = text.replace("\\0A", "\n").replace("\\09", " ");
        for i in (0..n).rev() {
            text = text.replace(&format!("${{{i}}}"), &format!("%{}", NAMES[i])).replace(&format!("${i}"), &format!("%{}", NAMES[i]));
        }
        let reg = |s: &str| -> Result<Reg, Error> {
            let name = s.trim().strip_prefix('%').ok_or_else(|| Error(format!("the asm operand {s:?} is not a register")))?;
            NAMES.iter().position(|&x| x == name).map(|i| REGS[i]).ok_or_else(|| Error(format!("the asm register {s} is not supported")))
        };
        for line in text.split(['\n', ';']).map(str::trim).filter(|l| !l.is_empty()) {
            let (mnemonic, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            let mnemonic = mnemonic.trim_end_matches('l');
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
                self.inst(Opcode::LEA32r, &[X::R(reg(d)?), X::M(Mem { base, index, disp: 0, wide: false })]);
                continue;
            }
            let [s, d] = rest.split(',').collect::<Vec<_>>()[..] else { return Err(Error(format!("the asm instruction {line:?} is not supported"))) };
            let (s, d) = (reg(s)?, reg(d)?);
            let o = match mnemonic {
                "mov" => {
                    self.inst(Opcode::MOV32rr, &[X::R(d), X::R(s)]);
                    continue;
                }
                "add" => Opcode::ADD32rr,
                "sub" => Opcode::SUB32rr,
                "and" => Opcode::AND32rr,
                "or" => Opcode::OR32rr,
                "xor" => Opcode::XOR32rr,
                "imul" => Opcode::IMUL32rr,
                _ => return Err(Error(format!("the asm instruction {line:?} is not supported"))),
            };
            self.inst(o, &[X::R(d), X::R(d), X::R(s)]);
        }
        for (i, &r) in outs.iter().enumerate() {
            self.write(r, REGS[i])?;
        }
        Ok(())
    }
}
