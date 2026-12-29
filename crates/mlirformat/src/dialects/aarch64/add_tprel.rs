//! `aarch64.add_tprel`：线程局部量的 Local Exec 地址，ADD (immediate) 带 TLS 重定位：
//! `add <Xd>, <Xn>, :tprel_hi12:<sym>, lsl #12`（`hi`）与 `add <Xd>, <Xn>, :tprel_lo12_nc:<sym>`。
//!
//! 编码同 `add_imm`（imm12 填 0），登记 fixup `tprel_hi12` / `tprel_lo12_nc`，由 mlirtarget 成为
//! `R_AARCH64_TLSLE_ADD_TPREL_HI12` / `_LO12_NC`。机器码读回是普通的 `add_imm`，所以不参与机器码判定（`MATCH` 为空）。
//! IR 文字：` %n, @sym, hi : !aarch64.x<1> -> !aarch64.x<0>`（低 12 位不写 `hi`）

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::common::{asm_gpr, asm_lsl12, gpr_read, name, phys};
use super::branch::{TPREL_HI12, TPREL_LO12_NC};
use super::reg::{Gpr, R31};
use super::symbol::Symbol;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError, Reg, Target};
use crate::traits::{Checked, Encodable};

/// ADD 立即数带 tprel 重定位
#[mlir::op(
    "aarch64.add_tprel",
    format = "$rn `,` $sym (`,` `hi` $hi^)? attr-dict `:` type($rn) `->` type($rd)",
    traits(NoMemoryEffect, Fits())
)]
#[derive(PartialEq)]
pub struct AddTprel {
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    #[dtype]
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

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<AddTprel>;

impl Checked for AddTprel {
    fn checked(&self) -> Result<(), String> {
        self.check()
    }
}

impl<'a> AsmParse<'a> for AddTprel {
    const MNEMONICS: &'static [&'static str] = &["add"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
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
        let ty = rn.ty(ssa.cfg().interners());
        let rnv = p.read_reg(ssa, rn.unit(R31::Sp), ty);
        p.def_reg(rd.def_unit(R31::Sp));
        Ok(Self { rn: rnv, rd, sym, hi, ..Self::default() })
    }
}

impl AsmPrint for AddTprel {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        self.check().map_err(|e| PrintError::new(format!("{OP}: {e}")))?;
        let rn = gpr_read(ssa, self.rn, true, OP)?;
        let shift = if self.hi { ", lsl #12" } else { "" };
        Ok(format!("add {}, {}, {}{}{shift}", name(self.rd, R31::Sp, OP)?, name(rn, R31::Sp, OP)?, self.modifier(), self.sym.asm()))
    }
}

/// 机器码读回是普通的 `add_imm`（重定位不在指令字里），所以这里不参与判定
impl<'a> MCParse<'a> for AddTprel {
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        p.err("add_tprel 不从机器码读入")
    }
}

impl MCPrint for AddTprel {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        self.check().map_err(|e| PrintError::new(format!("{OP}: {e}")))?;
        let rn = phys(gpr_read(ssa, self.rn, true, OP)?, OP)?;
        let rd = phys(self.rd, OP)?;
        // sf=1 op=0 S=0 100010 sh imm12=0 Rn Rd
        out.u32_le(0x9100_0000 | u32::from(self.hi) << 22 | rn << 5 | rd);
        out.fixup(0, if self.hi { TPREL_HI12 } else { TPREL_LO12_NC }, Target::Symbol(self.sym.name.clone()), self.sym.addend);
        Ok(())
    }
}
