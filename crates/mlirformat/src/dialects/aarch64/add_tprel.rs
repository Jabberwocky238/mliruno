//! `aarch64.add_tprel`：线程局部量的 Local Exec 地址，ADD (immediate) 带 TLS 重定位：
//! `add <Xd>, <Xn>, :tprel_hi12:<sym>, lsl #12`（`hi`）与 `add <Xd>, <Xn>, :tprel_lo12_nc:<sym>`。
//!
//! 编码同 `add_imm`（imm12 填 0），登记 fixup `tprel_hi12` / `tprel_lo12_nc`，由 mlirtarget 成为
//! `R_AARCH64_TLSLE_ADD_TPREL_HI12` / `_LO12_NC`。机器码读回是普通的 `add_imm`，所以不参与机器码判定（`MATCH` 为空）。
//! IR 文字：` %n, @sym, hi : !aarch64.x<1> -> !aarch64.x<0>`（`lo` 为低 12 位）

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, Type, ValueId};

use super::branch::{TPREL_HI12, TPREL_LO12_NC};
use super::common::{asm_gpr, asm_lsl12, flag, flag_attr, gpr_read, name, phys};
use super::reg::{Gpr, R31};
use super::symbol::Symbol;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCPrint, McOut, ParseError, PrintError, Printer, SsaCfg, Target, MCParse, McCursor};

/// ADD 立即数带 tprel 重定位
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AddTprel {
    pub rn: ValueId,
    pub rd: Gpr,
    pub sym: Symbol,
    /// 高 12 位（`:tprel_hi12:`，带 `lsl #12`）；否则低 12 位（`:tprel_lo12_nc:`）
    pub hi: bool,
}

const OP: &str = "aarch64.add_tprel";

impl AddTprel {
    fn check(&self) -> Result<(), String> {
        if !self.rd.wide { Err(String::from("只能是 x 寄存器")) } else { Ok(()) }
    }

    fn modifier(&self) -> &'static str {
        if self.hi { ":tprel_hi12:" } else { ":tprel_lo12_nc:" }
    }
}

impl<'a> Op<'a> for AddTprel {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "add_tprel";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        let mut attrs = self.sym.attrs();
        if self.hi {
            attrs.push(flag("hi"));
        }
        OperationState { attrs, ..OperationState::default() }.operand(self.rn).result_ty(itn.legacy_ty(&Type::from(self.rd)))
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        if &**op.name() != OP {
            return Err(());
        }
        let (&[rn], [rd]) = (op.operands(), op.result_types()) else { return Err(()) };
        let sym = Symbol::from_attrs(op, itn)?.ok_or(())?;
        let f = Self { rn, rd: Gpr::try_from(itn.legacy_type(*rd))?, sym, hi: flag_attr(op, itn, "hi")? };
        f.check().map_err(|_| ())?;
        Ok(f)
    }
}

impl<'a> IRParse<'a> for AddTprel {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let rn = p.value(ssa)?;
        p.expect(",")?;
        let sym = Symbol::ir_parse(p)?;
        p.expect(",")?;
        let hi = if p.eat_kw("hi") {
            true
        } else if p.eat_kw("lo") {
            false
        } else {
            return p.err("要 hi 或 lo");
        };
        p.expect(":")?;
        let rn_ty = p.ty()?;
        if Gpr::try_from(&rn_ty).is_err() {
            return p.err("rn 必须是 !aarch64.x");
        }
        p.typed(ssa, rn, rn_ty);
        p.expect("->")?;
        let Ok(rd) = Gpr::try_from(&p.ty()?) else { return p.err("rd 必须是 !aarch64.x") };
        let f = Self { rn, rd, sym, hi };
        f.check().or_else(|e| p.err(e))?;
        Ok(f)
    }
}

impl IRPrint for AddTprel {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        format!(" {}, {}, {} : {} -> {}", p.value(self.rn), self.sym.ir(), if self.hi { "hi" } else { "lo" }, ssa.value(self.rn).ty(), Type::from(self.rd))
    }
}

impl<'a> AsmParse<'a> for AddTprel {
    const MNEMONICS: &'static [&'static str] = &["add"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        if p.word()? != "add" {
            return p.err("不是 add");
        }
        let rd = asm_gpr(p, R31::Sp)?;
        p.expect(",")?;
        let rn = asm_gpr(p, R31::Sp)?;
        p.expect(",")?;
        p.ws();
        let hi = if p.eat(":tprel_hi12:") {
            true
        } else if p.eat(":tprel_lo12_nc:") {
            false
        } else {
            return p.err("不是 :tprel_hi12: / :tprel_lo12_nc:");
        };
        let sym = Symbol::asm_parse(p)?;
        if asm_lsl12(p)? != hi {
            return p.err(":tprel_hi12: 要 lsl #12，:tprel_lo12_nc: 不移位");
        }
        p.end_line()?;
        if !rd.wide || !rn.wide {
            return p.err("只能是 x 寄存器");
        }
        let rnv = p.read_reg(ssa, rn.unit(R31::Sp), rn.into());
        p.def_reg(rd.def_unit(R31::Sp));
        Ok(Self { rn: rnv, rd, sym, hi })
    }
}

impl AsmPrint for AddTprel {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        self.check().map_err(|e| PrintError::new(format!("{OP}: {e}")))?;
        let rn = gpr_read(ssa, self.rn, true, OP)?;
        let shift = if self.hi { ", lsl #12" } else { "" };
        Ok(format!("add {}, {}, {}{}{shift}", name(self.rd, R31::Sp, OP)?, name(rn, R31::Sp, OP)?, self.modifier(), self.sym.asm()))
    }
}

/// 机器码读回是普通的 `add_imm`（重定位不在指令字里），所以这里不参与判定
impl<'a> MCParse<'a> for AddTprel {
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("add_tprel 不从机器码读入")
    }
}

impl MCPrint for AddTprel {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        self.check().map_err(|e| PrintError::new(format!("{OP}: {e}")))?;
        let rn = phys(gpr_read(ssa, self.rn, true, OP)?, OP)?;
        let rd = phys(self.rd, OP)?;
        // sf=1 op=0 S=0 100010 sh imm12=0 Rn Rd
        out.u32_le(0x9100_0000 | u32::from(self.hi) << 22 | rn << 5 | rd);
        out.fixup(0, if self.hi { TPREL_HI12 } else { TPREL_LO12_NC }, Target::Symbol(self.sym.name.clone()), self.sym.addend);
        Ok(())
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for AddTprel {}
impl crate::MemAccess for AddTprel {}

