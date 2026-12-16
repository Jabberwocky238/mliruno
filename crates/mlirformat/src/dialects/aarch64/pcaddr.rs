//! PC 相对地址一族的共用实现：`adr`、`adrp`。不是 op。
//!
//! ```text
//! op immlo:2 10000 immhi:19 Rd     op：0 adr（字节偏移），1 adrp（4KB 页偏移）
//! ```
//!
//! - 目标是符号时字段先填 0，登记 fixup（`adr_lo21` / `adrp_page21`），由 mlirtarget 成为重定位；
//!   反汇编得到已知偏移，直接编码（`adrp` 的偏移是 4096 的倍数）。局部块地址暂不支持（SPEC 6.9）。
//! - Rd 只能是 x 寄存器，编号 31 为零寄存器。
//! - IR 文字：` @foo+16 : -> !aarch64.x<0>` / ` +4096 : -> !aarch64.x<0>`

use alloc::format;
use alloc::string::String;

use mlircontext::{Interners, Operation, OperationState, Type};

use super::branch::{ADR_LO21, ADRP_PAGE21};
use super::common::{asm_gpr, name, phys};
use super::reg::{Gpr, R31};
use super::symbol::PcRel;
use crate::{AsmCursor, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg, Target};

/// 一族中的成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// `adrp`
    pub(super) page: bool,
}

/// 各成员共有的字段
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rd: Gpr,
    pub(super) target: PcRel,
}

const MASK: u32 = 0x9F00_0000;

impl Form {
    const fn bits(&self) -> u32 {
        0x1000_0000 | (self.page as u32) << 31
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    /// 字节偏移 → imm21；放不下或 `adrp` 不是整页时报错
    fn imm21(&self, off: i64) -> Result<u32, String> {
        let v = if self.page {
            if off & 0xFFF != 0 {
                return Err(format!("adrp 偏移 {off} 不是 4096 的倍数"));
            }
            off >> 12
        } else {
            off
        };
        if !(-(1 << 20)..1 << 20).contains(&v) {
            return Err(format!("偏移 {off} 超出范围"));
        }
        Ok((v as u32) & 0x1F_FFFF)
    }

    fn check(&self, f: &Fields) -> Result<(), String> {
        if !f.rd.wide {
            return Err(String::from("目的必须是 x 寄存器"));
        }
        if let PcRel::Offset(o) = f.target {
            self.imm21(o)?;
        }
        Ok(())
    }

    pub(super) fn state<'a>(&self, f: &Fields, itn: &mlircontext::Interners) -> OperationState<'a> {
        OperationState { attrs: f.target.attrs(), ..OperationState::default() }.result_ty(itn.legacy_ty(&Type::from(f.rd)))
    }

    pub(super) fn from_op(&self, op: &Operation<'_>, itn: &Interners) -> Result<Fields, ()> {
        if &**op.name() != self.op || !op.operands().is_empty() || !op.successors().is_empty() {
            return Err(());
        }
        let [t] = op.result_types() else { return Err(()) };
        let f = Fields { rd: Gpr::try_from(itn.legacy_type(*t))?, target: PcRel::from_attrs(op, itn)? };
        self.check(&f).map_err(|_| ())?;
        Ok(f)
    }

    pub(super) fn ir_parse<'a>(&self, _ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let target = PcRel::ir_parse(p)?;
        p.expect(":")?;
        p.expect("->")?;
        let Ok(rd) = Gpr::try_from(&p.ty()?) else { return p.err("结果必须是 !aarch64.x") };
        let f = Fields { rd, target };
        self.check(&f).or_else(|e| p.err(e))?;
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, _ssa: &SsaCfg<'_>, _p: &Printer<'_>) -> String {
        format!(" {} : -> {}", f.target.ir(), Type::from(f.rd))
    }

    pub(super) fn asm_parse<'a>(&self, _ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        if p.word()? != self.mnemonic {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rd = asm_gpr(p, R31::Zr)?;
        p.expect(",")?;
        let f = Fields { rd, target: PcRel::asm_parse(p)? };
        self.check(&f).or_else(|e| p.err(e))?;
        p.end_line()?;
        p.def_reg(rd.def_unit(R31::Zr));
        Ok(f)
    }

    pub(super) fn asm_print(&self, f: &Fields) -> Result<String, PrintError> {
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        Ok(format!("{} {}, {}", self.mnemonic, name(f.rd, R31::Zr, self.op)?, f.target.asm()))
    }

    pub(super) fn mc_parse<'a>(&self, _ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & MASK != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        p.advance(4);
        let imm = (word >> 5 & 0x7_FFFF) << 2 | (word >> 29 & 3);
        let v = i64::from(((imm << 11) as i32) >> 11);
        let rd = Gpr { wide: true, num: Some((word & 31) as u8) };
        p.def_reg(rd.def_unit(R31::Zr));
        Ok(Fields { rd, target: PcRel::Offset(if self.page { v << 12 } else { v }) })
    }

    pub(super) fn mc_print(&self, f: &Fields, out: &mut McOut) -> Result<(), PrintError> {
        let err = |e: String| PrintError::new(format!("{}: {e}", self.op));
        self.check(f).map_err(err)?;
        let rd = phys(f.rd, self.op)?;
        match &f.target {
            PcRel::Symbol(s) => {
                out.u32_le(self.bits() | rd);
                out.fixup(0, if self.page { ADRP_PAGE21 } else { ADR_LO21 }, Target::Symbol(s.name.clone()), s.addend);
            }
            PcRel::Offset(o) => {
                let imm = self.imm21(*o).map_err(err)?;
                out.u32_le(self.bits() | (imm & 3) << 29 | (imm >> 2) << 5 | rd);
            }
        }
        Ok(())
    }
}

