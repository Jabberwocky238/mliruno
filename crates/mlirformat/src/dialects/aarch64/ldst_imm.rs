//! 单寄存器访存（立即数寻址）一族的共用实现。不是 op。
//!
//! 每个成员 = 一种数据类型（`ldr`/`ldrb`/`ldrsb`/`ldrh`/`ldrsh`/`ldrsw`/`str`/`strb`/`strh`）× 一种寻址形式：
//!
//! ```text
//! 无符号偏移  size 111 0 01 opc   imm12          Rn Rt   `ldr x0, [x1, #8]`      偏移 = imm12 << size
//! 不缩放      size 111 0 00 opc 0 imm9  00       Rn Rt   `ldur x0, [x1, #-8]`    偏移 = imm9（有符号）
//! 后变址      size 111 0 00 opc 0 imm9  01       Rn Rt   `ldr x0, [x1], #8`      先访存，再 Rn += imm9
//! 前变址      size 111 0 00 opc 0 imm9  11       Rn Rt   `ldr x0, [x1, #8]!`     先 Rn += imm9，再访存
//! ```
//!
//! - 一个数据类型可有几种 `(size, opc)` 变体（`ldr` 的 W / X、`ldrsb` 的目的为 W / X），按数据位宽选。
//! - Rn 编号 31 是 SP，Rt 编号 31 是零寄存器。
//! - 读：存数为 Rt（按本 op 的位宽）与 Rn；取数为 Rn。写：取数写 Rt；变址形式另把新基址写回 Rn（结果 `wb`）。
//! - 存数没有 Rt 结果，数据位宽记在 `wide`（`str`/`stur` 有 W / X 两种时 IR 属性 `sf`）。
//! - 变址形式的 Rt 与 Rn 不能是同一寄存器（结果不可预测，汇编时拒绝，同 llvm-mc）。
//! - 汇编：`ldr x0, [x1, #-8]` 这类无符号偏移放不下的写法读作不缩放形式（同 llvm-mc），打印时总写 `ldur`。
//! - IR 文字：取数 ` %n [offset = 8] : !aarch64.x<1> -> !aarch64.x<0>[, !aarch64.x<1>]`；
//!   存数 ` %t, %n [sf = 1, offset = -16] : !aarch64.x<2>, !aarch64.x<31> ->[ !aarch64.x<31>]`

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{OperationState, Type, ValueId};

use super::common::{IrParts, asm_gpr, gpr_read, int, int_attr, ir_parse, ir_print, name, phys};
use super::reg::{Gpr, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 寻址形式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    /// 无符号偏移（缩放）
    Uimm,
    /// 不缩放的有符号偏移（`ldur` 一类）
    Unscaled,
    /// 前变址
    Pre,
    /// 后变址
    Post,
}

/// 一种编码变体：`size`、`opc` 与数据位宽
#[derive(Debug, Clone, Copy)]
pub(super) struct Variant {
    pub(super) size: u32,
    pub(super) opc: u32,
    pub(super) wide: bool,
}

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    /// 无符号偏移 / 变址形式的助记符
    pub(super) mnemonic: &'static str,
    /// 不缩放形式的助记符（`ldur` 等）
    pub(super) unscaled: &'static str,
    pub(super) store: bool,
    pub(super) variants: &'static [Variant],
    pub(super) mode: Mode,
}

/// 各成员共有的字段：`data`、`wide` 只有存数用，`rt` 只有取数用，`wb` 只有变址形式用
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) data: ValueId,
    pub(super) rt: Gpr,
    pub(super) wide: bool,
    pub(super) rn: ValueId,
    pub(super) wb: Gpr,
    pub(super) offset: i64,
}

/// 地址里读到的寻址形式与偏移
pub(super) enum Addr {
    Plain(i64),
    Pre(i64),
    Post(i64),
}

/// 汇编里读 `[Xn|SP{, #imm}]{!}` 或 `[Xn|SP], #imm`
pub(super) fn asm_addr(p: &mut AsmCursor<'_>) -> Result<(Gpr, Addr), ParseError> {
    p.expect("[")?;
    let rn = asm_gpr(p, R31::Sp)?;
    if !rn.wide {
        return p.err("基址必须是 X 寄存器或 SP");
    }
    if p.eat("]") {
        if p.eat(",") {
            return Ok((rn, Addr::Post(p.imm()?)));
        }
        return Ok((rn, Addr::Plain(0)));
    }
    p.expect(",")?;
    let off = p.imm()?;
    p.expect("]")?;
    Ok((rn, if p.eat("!") { Addr::Pre(off) } else { Addr::Plain(off) }))
}

impl Form {
    const fn writeback(&self) -> bool {
        matches!(self.mode, Mode::Pre | Mode::Post)
    }

    const fn mask(&self) -> u32 {
        match self.mode {
            Mode::Uimm => 0xFFC0_0000,
            _ => 0xFFE0_0C00,
        }
    }

    const fn bits(&self, v: Variant) -> u32 {
        let m = match self.mode {
            Mode::Uimm => return v.size << 30 | 0x3900_0000 | v.opc << 22,
            Mode::Unscaled => 0,
            Mode::Post => 1,
            Mode::Pre => 3,
        };
        v.size << 30 | 0x3800_0000 | v.opc << 22 | m << 10
    }

    /// 第 `i` 个变体的判定表项
    pub(super) const fn pattern(&self, i: usize) -> (u64, u64) {
        (self.mask() as u64, self.bits(self.variants[i]) as u64)
    }

    fn variant(&self, wide: bool) -> Option<Variant> {
        self.variants.iter().copied().find(|v| v.wide == wide)
    }

    /// 数据位宽
    const fn width(&self, f: &Fields) -> bool {
        if self.store { f.wide } else { f.rt.wide }
    }

    /// 偏移能否用本形式编码
    fn fits(&self, v: Variant, off: i64) -> bool {
        match self.mode {
            Mode::Uimm => off >= 0 && off % (1 << v.size) == 0 && off >> v.size <= 0xFFF,
            _ => (-256..=255).contains(&off),
        }
    }

    fn check(&self, f: &Fields) -> Result<Variant, &'static str> {
        let v = self.variant(self.width(f)).ok_or("该数据类型没有这种位宽")?;
        if !self.fits(v, f.offset) {
            return Err(match self.mode {
                Mode::Uimm => "偏移须为非负、按访问大小对齐且不超过 4095 × 大小",
                _ => "偏移超出 -256..=255",
            });
        }
        if self.writeback() && !f.wb.wide {
            return Err("回写的基址必须是 X 寄存器");
        }
        Ok(v)
    }

    /// 是否在 IR 里带 `sf` 属性（存数且有 W / X 两种变体）
    const fn has_sf(&self) -> bool {
        self.store && self.variants.len() > 1
    }

    fn operands(&self, f: &Fields) -> Vec<ValueId> {
        if self.store { vec![f.data, f.rn] } else { vec![f.rn] }
    }

    fn results<'a>(&self, f: &Fields) -> Vec<Type<'a>> {
        let mut r: Vec<Type<'a>> = Vec::new();
        if !self.store {
            r.push(f.rt.into());
        }
        if self.writeback() {
            r.push(f.wb.into());
        }
        r
    }

    fn attrs(&self, f: &Fields) -> Vec<(&'static str, i128)> {
        let mut a = vec![("offset", f.offset.into())];
        if self.has_sf() {
            a.insert(0, ("sf", f.wide.into()));
        }
        a
    }

    pub(super) fn state<'a>(&self, f: &Fields) -> OperationState<'a> {
        let attrs = self.attrs(f).into_iter().map(|(k, v)| int(k, v as i64)).collect();
        let mut st = OperationState { attrs, ..OperationState::default() };
        for v in self.operands(f) {
            st = st.operand(v);
        }
        st.results(self.results(f))
    }

    /// 由 operand、属性、结果类型拼出字段
    fn assemble(&self, operands: &[ValueId], sf: Option<i128>, offset: i128, results: &[Type<'_>]) -> Result<Fields, &'static str> {
        let (data, rn) = match (self.store, operands) {
            (true, &[d, n]) => (d, n),
            (false, &[n]) => (ValueId::default(), n),
            _ => return Err("operand 个数不对"),
        };
        let gpr = |t: &Type<'_>| Gpr::try_from(t).map_err(|()| "结果必须是 !aarch64.x / !aarch64.w");
        let (rt, wb) = match (self.store, self.writeback(), results) {
            (false, false, [t]) => (gpr(t)?, Gpr::default()),
            (false, true, [t, w]) => (gpr(t)?, gpr(w)?),
            (true, false, []) => (Gpr::default(), Gpr::default()),
            (true, true, [w]) => (Gpr::default(), gpr(w)?),
            _ => return Err("结果个数不对"),
        };
        let wide = match sf {
            None => self.store && self.variants[0].wide,
            Some(0) => false,
            Some(1) => true,
            Some(_) => return Err("sf 只能是 0 / 1"),
        };
        let offset = i64::try_from(offset).map_err(|_| "偏移超出范围")?;
        let f = Fields { data, rt, wide, rn, wb, offset };
        self.check(&f)?;
        Ok(f)
    }

    pub(super) fn try_from(&self, op: &mlircontext::Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let sf = if self.has_sf() { Some(i128::from(int_attr(op, "sf")?)) } else { None };
        self.assemble(op.operands(), sf, int_attr(op, "offset")?.into(), op.result_types()).map_err(|_| ())
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let names: &[&str] = if self.has_sf() { &["sf", "offset"] } else { &["offset"] };
        let IrParts { operands, attrs, results } = ir_parse(ssa, p, 1 + self.store as usize, names)?;
        let (sf, offset) = if self.has_sf() { (Some(attrs[0]), attrs[1]) } else { (None, attrs[0]) };
        self.assemble(&operands, sf, offset, &results).or_else(|e| p.err(e))
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &self.operands(f), &self.attrs(f), &self.results(f))
    }

    /// 读入后登记寄存器：读数据（存数）与 Rn，写 Rt（取数）与回写的 Rn
    fn regs<'a>(&self, ssa: &mut SsaCfg<'a>, rt: Gpr, rn: Gpr, mut read: impl FnMut(&mut SsaCfg<'a>, u32, Type<'a>) -> ValueId, mut def: impl FnMut(Option<u32>)) -> Fields {
        let data = if self.store { read(ssa, rt.unit(R31::Zr), rt.into()) } else { ValueId::default() };
        let n = read(ssa, rn.unit(R31::Sp), rn.into());
        if !self.store {
            def(rt.def_unit(R31::Zr));
        }
        if self.writeback() {
            def(rn.def_unit(R31::Sp));
        }
        Fields {
            data,
            rt: if self.store { Gpr::default() } else { rt },
            wide: self.store && rt.wide,
            rn: n,
            wb: if self.writeback() { rn } else { Gpr::default() },
            offset: 0,
        }
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let ok = match self.mode {
            Mode::Unscaled => m == self.unscaled || m == self.mnemonic,
            _ => m == self.mnemonic,
        };
        if !ok {
            return p.err(format!("不是 {}", self.mnemonic));
        }
        let rt = asm_gpr(p, R31::Zr)?;
        let Some(v) = self.variant(rt.wide) else { return p.err("该数据类型没有这种位宽") };
        p.expect(",")?;
        let (rn, addr) = asm_addr(p)?;
        let offset = match (self.mode, addr) {
            (Mode::Uimm | Mode::Unscaled, Addr::Plain(o)) | (Mode::Pre, Addr::Pre(o)) | (Mode::Post, Addr::Post(o)) => o,
            _ => return p.err("寻址形式不符"),
        };
        if !self.fits(v, offset) {
            return p.err("偏移放不下");
        }
        // `ldr` 写的不缩放偏移：只在无符号偏移放不下时归不缩放形式
        if self.mode == Mode::Unscaled && m == self.mnemonic && (Form { mode: Mode::Uimm, ..*self }).fits(v, offset) {
            return p.err("该偏移用无符号偏移形式");
        }
        if self.writeback() && rt.num == rn.num && rn.num != Some(31) {
            return p.err("回写的基址同时是数据寄存器，结果不可预测");
        }
        p.end_line()?;
        let mut defs = Vec::new();
        let f = self.regs(ssa, rt, rn, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(Fields { offset, ..f })
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let wide = self.width(f);
        let rt = if self.store { gpr_read(ssa, f.data, wide, self.op)? } else { f.rt };
        let t = name(rt, R31::Zr, self.op)?;
        let n = name(gpr_read(ssa, f.rn, true, self.op)?, R31::Sp, self.op)?;
        let off = f.offset;
        Ok(match self.mode {
            Mode::Uimm | Mode::Unscaled => {
                let m = if self.mode == Mode::Uimm { self.mnemonic } else { self.unscaled };
                if off == 0 { format!("{m} {t}, [{n}]") } else { format!("{m} {t}, [{n}, #{off}]") }
            }
            Mode::Pre => format!("{} {t}, [{n}, #{off}]!", self.mnemonic),
            Mode::Post => format!("{} {t}, [{n}], #{off}", self.mnemonic),
        })
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        let Some(v) = self.variants.iter().copied().find(|&v| word & self.mask() == self.bits(v)) else {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        };
        p.advance(4);
        let offset = match self.mode {
            Mode::Uimm => i64::from((word >> 10) & 0xFFF) << v.size,
            _ => i64::from(((word >> 12) & 0x1FF) as i32) << 55 >> 55,
        };
        let rt = Gpr {
            wide: v.wide,
            num: Some((word & 0x1F) as u8),
        };
        let rn = Gpr {
            wide: true,
            num: Some(((word >> 5) & 0x1F) as u8),
        };
        let mut defs = Vec::new();
        let f = self.regs(ssa, rt, rn, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(Fields { offset, ..f })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        let v = self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let rt = if self.store { gpr_read(ssa, f.data, v.wide, self.op)? } else { f.rt };
        let rn = gpr_read(ssa, f.rn, true, self.op)?;
        let imm = match self.mode {
            Mode::Uimm => ((f.offset >> v.size) as u32) << 10,
            _ => ((f.offset as u32) & 0x1FF) << 12,
        };
        let word = self.bits(v) | imm | phys(rn, self.op)? << 5 | phys(rt, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
