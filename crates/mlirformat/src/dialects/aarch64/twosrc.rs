//! 可变移位 `lslv`、`lsrv`、`asrv`、`rorv` 的汇编读写（这几个有别名，不进 asmfmt；IR 与机器码由 op 宏生成）。不是 op。
//!
//! - 别名：总是写成 `lsl`/`lsr`/`asr`/`ror`（首选），读入两种写法都接受。三个寄存器编号 31 都是零寄存器。

use alloc::format;
use alloc::string::String;

use mlircontext::{StaticSingleAssignment, ValueId};

use super::common::{asm_gpr, gpr_read, name};
use super::reg::{Gpr, R31};
use crate::{AsmCursor, ParseError, PrintError, Reg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// 首选别名（打印用）
    pub(super) alias: Option<&'static str>,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rn: ValueId,
    pub(super) rm: ValueId,
    pub(super) rd: Gpr,
}

impl Form {
    fn sources(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<(Gpr, Gpr), PrintError> {
        let (rn, rm) = (gpr_read(ssa, f.rn, f.rd.wide, self.op)?, gpr_read(ssa, f.rm, f.rd.wide, self.op)?);
        Ok((rn, rm))
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        if m != self.mnemonic && Some(m) != self.alias {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rd = asm_gpr(p, R31::Zr)?;
        p.expect(",")?;
        let rn = asm_gpr(p, R31::Zr)?;
        p.expect(",")?;
        let rm = asm_gpr(p, R31::Zr)?;
        if rd.wide != rn.wide || rd.wide != rm.wide {
            return p.err("寄存器位宽不一致");
        }
        p.end_line()?;
        let ty = rn.ty(ssa.cfg().interners());
        let n = p.read_reg(ssa, rn.unit(R31::Zr), ty);
        let ty = rm.ty(ssa.cfg().interners());
        let mv = p.read_reg(ssa, rm.unit(R31::Zr), ty);
        p.def_reg(rd.def_unit(R31::Zr));
        Ok(Fields { rn: n, rm: mv, rd })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &StaticSingleAssignment<'_>) -> Result<String, PrintError> {
        let (rn, rm) = self.sources(f, ssa)?;
        let m = self.alias.unwrap_or(self.mnemonic);
        Ok(format!("{m} {}, {}, {}", name(f.rd, R31::Zr, self.op)?, name(rn, R31::Zr, self.op)?, name(rm, R31::Zr, self.op)?))
    }
}
