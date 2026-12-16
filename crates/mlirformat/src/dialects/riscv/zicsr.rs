//! Zicsr 扩展一族的共用实现：`csrrw`、`csrrs`、`csrrc`，立即数形式 `csrrwi`、`csrrsi`、`csrrci`，及其 RV32 版 `*_rv32`。不是 op。
//!
//! ```text
//! 31     20 19        15 14  12 11  7 6      0
//!       csr  rs1 / uimm   funct3   rd  1110011      funct3：001 rw，010 rs，011 rc，101 rwi，110 rsi，111 rci
//! ```
//!
//! - `csr` 是 12 位编号（[`Csr`]，汇编里写名字或编号）；立即数形式的源是 5 位无符号数 `uimm`。
//! - 别名（按 llvm-mc，次序即优先次序）：
//!   - `csrrw`：`fscsr` / `fsrm` / `fsflags [rd,] rs`（`fcsr` / `frm` / `fflags`，rd 为 `zero` 时不写），否则 rd 为 `zero` 时 `csrw csr, rs`；
//!   - `csrrs`：rs1 为 `zero` 时 `frcsr` / `frrm` / `frflags` / `rdcycle` / `rdtime` / `rdinstret rd`，其余 `csrr rd, csr`；
//!     rd 为 `zero` 时 `csrs csr, rs`；
//!   - `csrrc`：rd 为 `zero` 时 `csrc csr, rs`；
//!   - `csrrwi`：`fsrmi` / `fsflagsi [rd,] uimm`，否则 rd 为 `zero` 时 `csrwi csr, uimm`；
//!   - `csrrsi` / `csrrci`：rd 为 `zero` 时 `csrsi` / `csrci csr, uimm`。
//! - RV32 的 `*_rv32`（编码相同）另认 RV32 独有的 CSR 名，`csrrs_rv32` 另有 `rdcycleh` / `rdtimeh` / `rdinstreth`。
//! - IR 文字：` %rs1 [csr = 768] : !riscv.x<11> -> !riscv.x<10>`；立即数形式 ` [csr = 2, uimm = 3] : -> !riscv.x<0>`
//! - 写 `frm` / `fcsr` 时多一个隐式写的结果 `!riscv.frm`（[`Fields::frm`]，IR ` -> !riscv.x<0>, !riscv.frm`，汇编不写）：
//!   `csrrw*` 总是写；`csrrs*` / `csrrc*` 在源不为 `zero` / 0 时写（同 LLVM 对 `fsrm` / `frrm` 的区分）。
//!   读汇编 / 机器码时按此规则定；`fflags` 不建模，同 LLVM。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Interners, Operation, OperationState, Ty, Type, ValueId, NamedAttr};

use super::common::{IrParts, asm_gpr, asm_int, gpr_of, gpr_result, ir_parse, ir_print, name, phys, rd_of, rs1_of};
use super::csr::Csr;
use super::reg::{Frm, Gpr};
use crate::{AsmCursor, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// 别名：助记符、固定的 CSR（`None` 时汇编里写）、写不写 rd（不写即 rd 为 `zero`）、写不写源（不写即 rs1 为 `zero`）
#[derive(Debug, Clone, Copy)]
pub(super) struct Alias {
    pub(super) m: &'static str,
    pub(super) csr: Option<Csr>,
    pub(super) rd: bool,
    pub(super) src: bool,
}

impl Alias {
    pub(super) const fn new(m: &'static str, csr: Option<Csr>, rd: bool, src: bool) -> Self {
        Self { m, csr, rd, src }
    }

    /// 字段 `f`（rs1 为 `rs1`）能写成这个别名
    fn fits(&self, f: &Fields, rs1: Gpr) -> bool {
        self.csr.is_none_or(|c| c == f.csr) && (self.rd || f.rd == Gpr::ZERO) && (self.src || rs1 == Gpr::ZERO)
    }
}

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// 1 rw，2 rs，3 rc；立即数形式另加 4
    pub(super) funct3: u32,
    pub(super) aliases: &'static [Alias],
    /// RV32：也认 RV32 独有的 CSR 名（`cycleh` …）
    pub(super) rv32: bool,
}

/// 各成员共有的字段（寄存器形式不用 `uimm`，立即数形式不用 `rs1`）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rs1: ValueId,
    pub(super) uimm: u8,
    pub(super) rd: Gpr,
    pub(super) csr: Csr,
    /// 隐式写 `frm`（多一个 `!riscv.frm` 结果）
    pub(super) frm: bool,
}

const MASK: u32 = 0x0000_707F;

impl Form {
    const fn bits(&self) -> u32 {
        self.funct3 << 12 | 0x73
    }

    /// 立即数形式
    const fn imm(&self) -> bool {
        self.funct3 & 4 != 0
    }

    /// 源为 `rs1` / `uimm` 时写不写 `frm`
    fn writes_frm(&self, csr: Csr, rs1: Gpr, uimm: u8) -> bool {
        let src = if self.imm() { uimm != 0 } else { rs1 != Gpr::ZERO };
        (csr == Csr::FRM || csr == Csr::FCSR) && (self.funct3 & 3 == 1 || src)
    }

    /// 读完一条汇编 / 机器码：登记写的 rd（与 `frm`）
    fn def(&self, csr: Csr, rs1: Gpr, uimm: u8, rd: Gpr, def: &mut dyn FnMut(Option<u32>)) -> bool {
        def(rd.def_unit());
        let frm = self.writes_frm(csr, rs1, uimm);
        if frm {
            def(crate::Reg::def_unit(&Frm));
        }
        frm
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    fn attrs<'a>(&self, f: &Fields) -> Vec<mlircontext::NamedAttr<'a>> {
        let mut v = alloc::vec![NamedAttr::int("csr", i64::from(f.csr.0))];
        if self.imm() {
            v.push(NamedAttr::int("uimm", i64::from(f.uimm)));
        }
        v
    }

    pub(super) fn state<'a>(&self, f: &Fields, itn: &mlircontext::Interners) -> OperationState<'a> {
        let s = OperationState::default().result_ty(itn.legacy_ty(&Type::from(f.rd)));
        let s = if f.frm { s.result_ty(itn.legacy_ty(&Type::from(Frm))) } else { s };
        let s = if self.imm() { s } else { s.operand(f.rs1) };
        OperationState { attrs: self.attrs(f), ..s }
    }

    fn checked(&self, csr: i64, uimm: i64) -> Option<(Csr, u8)> {
        let csr = u16::try_from(csr).ok().filter(|v| *v < 4096)?;
        let uimm = u8::try_from(uimm).ok().filter(|v| *v < 32)?;
        Some((Csr(csr), uimm))
    }

    pub(super) fn from_op(&self, op: &Operation<'_>, itn: &Interners) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let (rd, frm) = rd_frm(op.result_types(), itn)?;
        let uimm = if self.imm() { op.int_attr(itn, "uimm").ok_or(())? } else { 0 };
        let (csr, uimm) = self.checked(op.int_attr(itn, "csr").ok_or(())?, uimm).ok_or(())?;
        match (op.operands(), self.imm()) {
            (&[], true) => Ok(Fields { rd, csr, uimm, frm, ..Fields::default() }),
            (&[rs1], false) => Ok(Fields { rs1, rd, csr, uimm, frm }),
            _ => Err(()),
        }
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let n = usize::from(!self.imm());
        let IrParts { operands, attrs, results, .. } = ir_parse(ssa, p, n, &["csr", "uimm"])?;
        let Ok((rd, frm)) = rd_frm(&results, ssa.interners()) else {
            return p.err("结果须为 !riscv.x，写 frm 时另跟 !riscv.frm");
        };
        let (Some(csr), uimm) = (attrs[0], attrs[1]) else { return p.err("缺 `csr`") };
        if uimm.is_some() != self.imm() {
            return p.err(if self.imm() { "缺 `uimm`" } else { "寄存器形式没有 `uimm`" });
        }
        let Some((csr, uimm)) = self.checked(csr, uimm.unwrap_or(0)) else {
            return p.err("`csr` 须为 12 位、`uimm` 须为 5 位无符号数");
        };
        Ok(Fields { rs1: operands.first().copied().unwrap_or_default(), uimm, rd, csr, frm })
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut attrs = alloc::vec![("csr", i64::from(f.csr.0))];
        let operands: &[ValueId] = if self.imm() {
            attrs.push(("uimm", i64::from(f.uimm)));
            &[]
        } else {
            core::slice::from_ref(&f.rs1)
        };
        let results: &[Type<'_>] = if f.frm { &[Type::from(f.rd), Type::from(Frm)] } else { &[Type::from(f.rd)] };
        ir_print(ssa, p, operands, None, &attrs, results)
    }

    /// 读源：寄存器或 5 位立即数
    fn asm_src(&self, p: &mut AsmCursor<'_>) -> Result<(Gpr, u8), ParseError> {
        if !self.imm() {
            return Ok((asm_gpr(p)?, 0));
        }
        let v = asm_int(p)?;
        match u8::try_from(v).ok().filter(|v| *v < 32) {
            Some(v) => Ok((Gpr::ZERO, v)),
            None => p.err(format!("立即数 {v} 须为 5 位无符号数")),
        }
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let (rd, csr, (rs1, uimm)) = if m == self.mnemonic {
            let rd = asm_gpr(p)?;
            p.expect(",")?;
            let csr = Csr::asm_parse(p, self.rv32)?;
            p.expect(",")?;
            (rd, csr, self.asm_src(p)?)
        } else {
            let cands: Vec<&Alias> = self.aliases.iter().filter(|a| a.m == m).collect();
            let Some(&first) = cands.first() else { return p.err(format!("不是 {}", self.mnemonic)) };
            // 同名的别名只差写不写 rd：两种都有时先当作写了 rd 试，后面没有逗号再退回
            let (with_rd, without) = (cands.iter().find(|a| a.rd).copied(), cands.iter().find(|a| !a.rd).copied());
            let mut rd = Gpr::ZERO;
            let a = match (with_rd, without) {
                (Some(w), None) => {
                    rd = asm_gpr(p)?;
                    if w.csr.is_none() || w.src {
                        p.expect(",")?;
                    }
                    w
                }
                (Some(w), Some(n)) => {
                    let at = p.pos();
                    match asm_gpr(p) {
                        Ok(r) if p.eat(",") => {
                            rd = r;
                            w
                        }
                        _ => {
                            p.reset(at);
                            n
                        }
                    }
                }
                _ => first,
            };
            let csr = match a.csr {
                Some(c) => c,
                None => {
                    let c = Csr::asm_parse(p, self.rv32)?;
                    if a.src {
                        p.expect(",")?;
                    }
                    c
                }
            };
            let src = if a.src { self.asm_src(p)? } else { (Gpr::ZERO, 0) };
            (rd, csr, src)
        };
        p.end_line()?;
        let v = if self.imm() { ValueId::default() } else { p.read_reg(ssa, rs1.unit(), rs1.into()) };
        let frm = self.def(csr, rs1, uimm, rd, &mut |u| p.def_reg(u));
        Ok(Fields { rs1: v, uimm, rd, csr, frm })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let rs1 = if self.imm() { Gpr::ZERO } else { gpr_of(ssa, f.rs1, self.op)? };
        let src = if self.imm() { format!("{}", f.uimm) } else { String::from(name(rs1, self.op)?) };
        let rd = name(f.rd, self.op)?;
        // 立即数形式的别名不看源
        let fit_rs1 = if self.imm() { Gpr::ZERO } else { rs1 };
        let Some(a) = self.aliases.iter().find(|a| a.fits(f, fit_rs1)) else {
            return Ok(format!("{} {rd}, {}, {src}", self.mnemonic, f.csr.asm(self.rv32)));
        };
        let mut parts: Vec<String> = Vec::new();
        if a.rd {
            parts.push(String::from(rd));
        }
        if a.csr.is_none() {
            parts.push(f.csr.asm(self.rv32));
        }
        if a.src {
            parts.push(src);
        }
        Ok(format!("{} {}", a.m, parts.join(", ")))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(w) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if w & MASK != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let (rd, csr) = (rd_of(w), Csr((w >> 20) as u16));
        let (rs1, uimm) = (rs1_of(w), ((w >> 15) & 31) as u8);
        let (v, uimm) = if self.imm() { (ValueId::default(), uimm) } else { (p.read_reg(ssa, rs1.unit(), rs1.into()), 0) };
        let frm = self.def(csr, rs1, uimm, rd, &mut |u| p.def_reg(u));
        Ok(Fields { rs1: v, uimm, rd, csr, frm })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let src = if self.imm() { u32::from(f.uimm) } else { phys(gpr_of(ssa, f.rs1, self.op)?, self.op)? };
        out.u32_le(self.bits() | u32::from(f.csr.0) << 20 | src << 15 | phys(f.rd, self.op)? << 7);
        Ok(())
    }
}

/// 结果：rd，写 `frm` 时另跟 `!riscv.frm`
fn rd_frm(types: &[Ty], itn: &Interners) -> Result<(Gpr, bool), ()> {
    match types {
        [rd, t] if Frm::try_from(itn.legacy_type(*t)).is_ok() => Ok((gpr_result(core::slice::from_ref(rd), itn)?, true)),
        _ => Ok((gpr_result(types, itn)?, false)),
    }
}
