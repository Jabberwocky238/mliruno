//! 位域一族的共用实现：`sbfm`、`bfm`、`ubfm`。不是 op。
//!
//! ```text
//! 31 30 29 28    23 22 21    16 15    10 9   5 4   0
//! sf  opc  100110   N   immr     imms     Rn    Rd
//! ```
//!
//! - opc：00 SBFM，01 BFM，10 UBFM；N 必须等于 sf；immr / imms 小于位宽 W。Rn、Rd 编号 31 都是零寄存器。
//! - BFM 只改 Rd 的一段位，所以还读 Rd 的旧值（operand `rd_in`）。
//! - 汇编几乎总用别名，打印取首选（GNU / LLVM 规则），读入时各别名换算回 `immr` / `imms`：
//!   - SBFM：`sxtb`/`sxth`/`sxtw`（r = 0，s = 7/15/31，源写 W 寄存器）> `asr`（s = W-1）> `sbfiz`（s < r）> `sbfx`
//!   - UBFM：`uxtb`/`uxth`（32 位，r = 0，s = 7/15）> `lsr`（s = W-1）> `lsl`（s + 1 = r）> `ubfiz`（s < r）> `ubfx`
//!   - BFM：`bfi`（s < r）> `bfxil`；`bfc Rd, #lsb, #w` 读作 `bfi Rd, Rzr, ..`
//! - IR 文字：` [%old,] %n [immr = 3, imms = 10] : .. -> !aarch64.x<0>`

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Interners, OperationState, Type, ValueId, NamedAttr};

use super::common::{IrParts, asm_gpr, bits, gpr_read, gpr_result, ir_parse, ir_print, name, phys};
use super::reg::{Gpr, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    pub(super) mnemonic: &'static str,
    /// opc：0 SBFM，1 BFM，2 UBFM
    pub(super) opc: u32,
}

/// 各成员共有的字段（`rd_in` 只有 BFM 用）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) rd_in: ValueId,
    pub(super) rn: ValueId,
    pub(super) rd: Gpr,
    pub(super) immr: u8,
    pub(super) imms: u8,
}

const MASK: u32 = 0x7F80_0000;
const SBFM: u32 = 0;
const BFM: u32 = 1;
const UBFM: u32 = 2;

/// 汇编里读 `#n`，要求 `lo <= n <= hi`
fn asm_num(p: &mut AsmCursor<'_>, lo: i64, hi: i64) -> Result<u32, ParseError> {
    let v = p.imm()?;
    if v < lo || v > hi {
        return p.err(format!("立即数超出 {lo}..={hi}"));
    }
    Ok(v as u32)
}

impl Form {
    const fn bits(&self) -> u32 {
        0x1300_0000 | self.opc << 29
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (MASK as u64, self.bits() as u64)
    }

    const fn keeps(&self) -> bool {
        self.opc == BFM
    }

    fn check(&self, f: &Fields) -> Result<(), &'static str> {
        let w = bits(f.rd.wide);
        if u32::from(f.immr) >= w || u32::from(f.imms) >= w {
            Err("immr / imms 超出位宽")
        } else {
            Ok(())
        }
    }

    fn operands(&self, f: &Fields) -> Vec<ValueId> {
        if self.keeps() { vec![f.rd_in, f.rn] } else { vec![f.rn] }
    }

    pub(super) fn state<'a>(&self, f: &Fields, itn: &mlircontext::Interners) -> OperationState<'a> {
        let mut st = OperationState {
            attrs: vec![NamedAttr::int("immr", f.immr.into()), NamedAttr::int("imms", f.imms.into())],
            ..OperationState::default()
        };
        for v in self.operands(f) {
            st = st.operand(v);
        }
        st.result_ty(itn.legacy_ty(&Type::from(f.rd)))
    }

    pub(super) fn from_op(&self, op: &mlircontext::Operation<'_>, itn: &Interners) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let (rd_in, rn) = match (op.operands(), self.keeps()) {
            (&[old, rn], true) => (old, rn),
            (&[rn], false) => (ValueId::default(), rn),
            _ => return Err(()),
        };
        let rd = gpr_result(op.result_types(), false, itn)?;
        let num = |k| op.int_attr(itn, k).ok_or(()).and_then(|v| u8::try_from(v).map_err(|_| ()));
        let f = Fields {
            rd_in,
            rn,
            rd,
            immr: num("immr")?,
            imms: num("imms")?,
        };
        self.check(&f).map_err(|_| ())?;
        Ok(f)
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrParts { operands, attrs, results } = ir_parse(ssa, p, 1 + self.keeps() as usize, &["immr", "imms"])?;
        let Ok(rd) = gpr_result(&results, false, ssa.interners()) else {
            return p.err("结果必须是 !aarch64.x / !aarch64.w");
        };
        let (Ok(immr), Ok(imms)) = (u8::try_from(attrs[0]), u8::try_from(attrs[1])) else {
            return p.err("immr / imms 超出位宽");
        };
        let (rd_in, rn) = if self.keeps() { (operands[0], operands[1]) } else { (ValueId::default(), operands[0]) };
        let f = Fields { rd_in, rn, rd, immr, imms };
        if let Err(e) = self.check(&f) {
            return p.err(e);
        }
        Ok(f)
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &self.operands(f), &[("immr", f.immr.into()), ("imms", f.imms.into())], &[Type::from(f.rd)])
    }

    /// 读入后登记寄存器：读 Rd 旧值（BFM）与 Rn，写 Rd
    fn regs<'a>(&self, ssa: &mut SsaCfg<'a>, rd: Gpr, rn: Gpr, mut read: impl FnMut(&mut SsaCfg<'a>, u32, Type<'a>) -> ValueId) -> (ValueId, ValueId, Option<u32>) {
        let rd_in = if self.keeps() { read(ssa, rd.unit(R31::Zr), rd.into()) } else { ValueId::default() };
        let rn = read(ssa, rn.unit(R31::Zr), rn.into());
        (rd_in, rn, rd.def_unit(R31::Zr))
    }

    /// 读汇编：返回 `(rd, rn, immr, imms)`
    fn asm_operands(&self, p: &mut AsmCursor<'_>, m: &str) -> Result<(Gpr, Gpr, u32, u32), ParseError> {
        let rd = asm_gpr(p, R31::Zr)?;
        let w = bits(rd.wide);
        let wi = i64::from(w);
        p.expect(",")?;
        // 扩展：源写 W 寄存器
        let ext = match (self.opc, m) {
            (SBFM, "sxtb") | (UBFM, "uxtb") => Some(7),
            (SBFM, "sxth") | (UBFM, "uxth") => Some(15),
            (SBFM, "sxtw") if rd.wide => Some(31),
            _ => None,
        };
        if let Some(s) = ext {
            if self.opc == UBFM && rd.wide {
                return p.err(format!("{m} 只有 32 位形式"));
            }
            let src = asm_gpr(p, R31::Zr)?;
            if src.wide {
                return p.err(format!("{m} 的源应为 W 寄存器"));
            }
            return Ok((rd, Gpr { wide: rd.wide, num: src.num }, 0, s));
        }
        let rn = if self.opc == BFM && m == "bfc" {
            Gpr { wide: rd.wide, num: Some(31) }
        } else {
            asm_gpr(p, R31::Zr)?
        };
        if m != "bfc" {
            p.expect(",")?;
        }
        let a = asm_num(p, 0, wi - 1)?;
        let one = matches!(m, "asr" | "lsr" | "lsl");
        let b = if one {
            0
        } else {
            p.expect(",")?;
            asm_num(p, if m == self.mnemonic { 0 } else { 1 }, if m == self.mnemonic { wi - 1 } else { wi - i64::from(a) })?
        };
        let (immr, imms) = match m {
            _ if m == self.mnemonic => (a, b),
            "asr" | "lsr" => (a, w - 1),
            "lsl" => ((w - a) % w, w - 1 - a),
            "sbfiz" | "ubfiz" | "bfi" | "bfc" => ((w - a) % w, b - 1),
            _ => (a, a + b - 1),
        };
        Ok((rd, rn, immr, imms))
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let ok = m == self.mnemonic
            || match self.opc {
                SBFM => matches!(m, "asr" | "sbfiz" | "sbfx" | "sxtb" | "sxth" | "sxtw"),
                UBFM => matches!(m, "lsl" | "lsr" | "ubfiz" | "ubfx" | "uxtb" | "uxth"),
                _ => matches!(m, "bfi" | "bfxil" | "bfc"),
            };
        if !ok {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let (rd, rn, immr, imms) = self.asm_operands(p, m)?;
        if rd.wide != rn.wide {
            return p.err("寄存器位宽不一致");
        }
        p.end_line()?;
        let (rd_in, rn, def) = self.regs(ssa, rd, rn, |ssa, u, t| p.read_reg(ssa, u, t));
        p.def_reg(def);
        Ok(Fields {
            rd_in,
            rn,
            rd,
            immr: immr as u8,
            imms: imms as u8,
        })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let rn = gpr_read(ssa, f.rn, f.rd.wide, self.op)?;
        if self.keeps() {
            gpr_read(ssa, f.rd_in, f.rd.wide, self.op)?;
        }
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let d = name(f.rd, R31::Zr, self.op)?;
        let n = name(rn, R31::Zr, self.op)?;
        let (r, s) = (u32::from(f.immr), u32::from(f.imms));
        let w = bits(f.rd.wide);
        let wn = || name(Gpr { wide: false, num: rn.num }, R31::Zr, self.op);
        let su = if self.opc == SBFM { 's' } else { 'u' };
        Ok(match self.opc {
            SBFM if r == 0 && (s == 7 || s == 15 || (s == 31 && f.rd.wide)) => {
                let k = match s {
                    7 => 'b',
                    15 => 'h',
                    _ => 'w',
                };
                format!("sxt{k} {d}, {}", wn()?)
            }
            UBFM if !f.rd.wide && r == 0 && (s == 7 || s == 15) => format!("uxt{} {d}, {}", if s == 7 { 'b' } else { 'h' }, wn()?),
            SBFM if s == w - 1 => format!("asr {d}, {n}, #{r}"),
            UBFM if s == w - 1 => format!("lsr {d}, {n}, #{r}"),
            UBFM if s + 1 == r => format!("lsl {d}, {n}, #{}", w - 1 - s),
            SBFM | UBFM if s < r => format!("{su}bfiz {d}, {n}, #{}, #{}", w - r, s + 1),
            SBFM | UBFM => format!("{su}bfx {d}, {n}, #{r}, #{}", s - r + 1),
            _ if s < r => format!("bfi {d}, {n}, #{}, #{}", w - r, s + 1),
            _ => format!("bfxil {d}, {n}, #{r}, #{}", s - r + 1),
        })
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        if word & MASK != self.bits() {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        }
        let wide = word >> 31 != 0;
        if (word >> 22) & 1 != wide as u32 {
            return p.err("N 必须等于 sf");
        }
        let reg = |n: u32| Gpr { wide, num: Some((n & 0x1F) as u8) };
        let (rd, rn) = (reg(word), reg(word >> 5));
        let f = Fields {
            rd,
            immr: ((word >> 16) & 0x3F) as u8,
            imms: ((word >> 10) & 0x3F) as u8,
            ..Fields::default()
        };
        if let Err(e) = self.check(&f) {
            return p.err(e);
        }
        p.advance(4);
        let (rd_in, rn, def) = self.regs(ssa, rd, rn, |ssa, u, t| p.read_reg(ssa, u, t));
        p.def_reg(def);
        Ok(Fields { rd_in, rn, ..f })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let rn = gpr_read(ssa, f.rn, f.rd.wide, self.op)?;
        if self.keeps() {
            gpr_read(ssa, f.rd_in, f.rd.wide, self.op)?;
        }
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let sf = f.rd.wide as u32;
        let word = sf << 31 | self.bits() | sf << 22 | u32::from(f.immr) << 16 | u32::from(f.imms) << 10 | phys(rn, self.op)? << 5 | phys(f.rd, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
