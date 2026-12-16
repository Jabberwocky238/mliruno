//! 宽立即数装入一族的共用实现：`movn`、`movz`、`movk`。不是 op。
//!
//! ```text
//! 31 30 29 28    23 22 21 20          5 4   0
//! sf  opc  100101   hw     imm16         Rd
//! ```
//!
//! - opc：00 MOVN，10 MOVZ，11 MOVK。32 位时 hw 只能是 0 / 1。Rd 编号 31 是零寄存器。
//! - MOVK 只改 Rd 的一个 16 位段，所以还读 Rd 的旧值（operand `rd_in`）。
//! - 别名：MOVZ / MOVN 能表示成 `mov Rd, #值` 时首选 `mov`（GNU / LLVM 规则：`imm16 == 0 && hw != 0` 不用别名；
//!   32 位 MOVN 的 `imm16 == 0xffff` 不用别名）。读 `mov Rd, #值` 时，能用 MOVZ 的归 MOVZ，否则能用 MOVN 的归 MOVN。
//! - IR 文字：MOVZ / MOVN ` [imm16 = 4660, hw = 1] : -> !aarch64.w<5>`；MOVK ` %old [..] : !aarch64.x<7> -> !aarch64.x<7>`

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Interners, OperationState, Type, ValueId, NamedAttr};

use super::common::{IrParts, asm_gpr, asm_imm_width, gpr_read, gpr_result, ir_parse, ir_print, movn_chunk, movz_chunk, name, phys, signed, truncate};
use super::reg::{Gpr, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// opc：0 MOVN，2 MOVZ，3 MOVK
    pub(super) opc: u32,
}

/// 各成员共有的字段（`rd_in` 只有 MOVK 用）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rd_in: ValueId,
    pub(super) rd: Gpr,
    pub(super) imm16: u16,
    pub(super) hw: u8,
}

const MASK: u32 = 0x7F80_0000;
const MOVN: u32 = 0;
const MOVZ: u32 = 2;
const MOVK: u32 = 3;

impl Form {
    const fn bits(&self) -> u32 {
        0x1280_0000 | self.opc << 29
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    const fn keeps(&self) -> bool {
        self.opc == MOVK
    }

    /// 本成员装入的值（MOVK 为写入的段）
    fn value(&self, f: &Fields) -> u64 {
        let v = (f.imm16 as u64) << (16 * f.hw as u32);
        if self.opc == MOVN { truncate(!v, f.rd.wide) } else { v }
    }

    /// 打印时是否用 `mov` 别名
    fn alias(&self, f: &Fields) -> bool {
        match self.opc {
            MOVZ => !(f.imm16 == 0 && f.hw != 0),
            MOVN => !(f.imm16 == 0 && f.hw != 0) && !(!f.rd.wide && f.imm16 == 0xFFFF),
            _ => false,
        }
    }

    fn check(&self, f: &Fields) -> Result<(), &'static str> {
        if f.hw > 3 || (!f.rd.wide && f.hw > 1) { Err("hw 超出位宽") } else { Ok(()) }
    }

    pub(super) fn state<'a>(&self, f: &Fields, itn: &mlircontext::Interners) -> OperationState<'a> {
        let st = OperationState {
            attrs: vec![NamedAttr::int("imm16", f.imm16.into()), NamedAttr::int("hw", f.hw.into())],
            ..OperationState::default()
        };
        let st = if self.keeps() { st.operand(f.rd_in) } else { st };
        st.result_ty(itn.legacy_ty(&Type::from(f.rd)))
    }

    pub(super) fn from_op(&self, op: &mlircontext::Operation<'_>, itn: &Interners) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let rd_in = match (op.operands(), self.keeps()) {
            (&[v], true) => v,
            (&[], false) => ValueId::default(),
            _ => return Err(()),
        };
        let rd = gpr_result(op.result_types(), false, itn)?;
        let f = Fields {
            rd_in,
            rd,
            imm16: u16::try_from(op.int_attr(itn, "imm16").ok_or(())?).map_err(|_| ())?,
            hw: u8::try_from(op.int_attr(itn, "hw").ok_or(())?).map_err(|_| ())?,
        };
        self.check(&f).map_err(|_| ())?;
        Ok(f)
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands: vs, attrs, results } = ir_parse(ssa, p, self.keeps() as usize, &["imm16", "hw"])?;
        let Ok(rd) = gpr_result(&results, false, ssa.interners()) else {
            return p.err("结果必须是 !aarch64.x / !aarch64.w");
        };
        let (Ok(imm16), Ok(hw)) = (u16::try_from(attrs[0]), u8::try_from(attrs[1])) else {
            return p.err("imm16 / hw 超出范围");
        };
        let f = Fields {
            rd_in: vs.first().copied().unwrap_or_default(),
            rd,
            imm16,
            hw,
        };
        if let Err(e) = self.check(&f) {
            return p.err(e);
        }
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let operands: &[ValueId] = if self.keeps() { core::slice::from_ref(&f.rd_in) } else { &[] };
        ir_print(ssa, p, operands, &[("imm16", f.imm16.into()), ("hw", f.hw.into())], &[Type::from(f.rd)])
    }

    /// 读入后登记寄存器
    fn regs<'a>(&self, ssa: &mut SsaCfg<'a>, rd: Gpr, read: impl FnOnce(&mut SsaCfg<'a>, u32, Type<'a>) -> ValueId) -> (ValueId, Option<u32>) {
        let rd_in = if self.keeps() { read(ssa, rd.unit(R31::Zr), rd.into()) } else { ValueId::default() };
        (rd_in, rd.def_unit(R31::Zr))
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let rd = asm_gpr(p, R31::Zr)?;
        p.expect(",")?;
        let (imm16, hw) = if m == "mov" && self.opc != MOVK {
            let v = asm_imm_width(p, rd.wide)?;
            match (self.opc, movz_chunk(v, rd.wide), movn_chunk(v, rd.wide)) {
                (MOVZ, Some(c), _) | (MOVN, None, Some(c)) => c,
                _ => return p.err(format!("该值不由 {} 装入", self.mnemonic)),
            }
        } else if m == self.mnemonic {
            let imm = p.imm_u64()?;
            let Ok(imm16) = u16::try_from(imm) else { return p.err("imm16 超出 0..=65535") };
            let hw = if p.eat(",") {
                p.expect("lsl")?;
                match p.imm()? {
                    s @ (0 | 16 | 32 | 48) => (s / 16) as u8,
                    _ => return p.err("移位只能是 lsl #0/16/32/48"),
                }
            } else {
                0
            };
            (imm16, hw)
        } else {
            return p.err(format!("不是 {}", self.mnemonic));
        };
        let f = Fields {
            rd_in: ValueId::default(),
            rd,
            imm16,
            hw,
        };
        if let Err(e) = self.check(&f) {
            return p.err(e);
        }
        p.end_line()?;
        let (rd_in, def) = self.regs(ssa, rd, |ssa, u, t| p.read_reg(ssa, u, t));
        p.def_reg(def);
        Ok(Fields { rd_in, ..f })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        if self.keeps() {
            gpr_read(ssa, f.rd_in, f.rd.wide, self.op)?;
        }
        let d = name(f.rd, R31::Zr, self.op)?;
        if self.alias(f) {
            return Ok(format!("mov {d}, #{}", signed(self.value(f), f.rd.wide)));
        }
        let shift = if f.hw == 0 { String::new() } else { format!(", lsl #{}", 16 * f.hw as u32) };
        Ok(format!("{} {d}, #{}{shift}", self.mnemonic, f.imm16))
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & MASK != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        let rd = Gpr {
            wide: word >> 31 != 0,
            num: Some((word & 0x1F) as u8),
        };
        let f = Fields {
            rd_in: ValueId::default(),
            rd,
            imm16: (word >> 5) as u16,
            hw: ((word >> 21) & 3) as u8,
        };
        if let Err(e) = self.check(&f) {
            return p.err(e);
        }
        p.advance(4);
        let (rd_in, def) = self.regs(ssa, rd, |ssa, u, t| p.read_reg(ssa, u, t));
        p.def_reg(def);
        Ok(Fields { rd_in, ..f })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        if self.keeps() {
            gpr_read(ssa, f.rd_in, f.rd.wide, self.op)?;
        }
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let word = (f.rd.wide as u32) << 31 | self.bits() | (f.hw as u32) << 21 | (f.imm16 as u32) << 5 | phys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
