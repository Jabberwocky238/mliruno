//! 浮点 / SIMD 寄存器单寄存器访存（立即数寻址）一族的共用实现。不是 op。
//!
//! 编码同 `ldst_imm.rs`，只是 V（第 26 位）为 1，数据寄存器是 `b`/`h`/`s`/`d`/`q`：
//!
//! ```text
//! 无符号偏移  size 111 1 01 opc   imm12          Rn Rt   `ldr d0, [x1, #8]`      偏移 = imm12 << scale
//! 不缩放      size 111 1 00 opc 0 imm9  00       Rn Rt   `ldur q0, [x1, #-8]`
//! 后变址      size 111 1 00 opc 0 imm9  01       Rn Rt   `ldr s0, [x1], #8`
//! 前变址      size 111 1 00 opc 0 imm9  11       Rn Rt   `ldr s0, [x1, #8]!`
//! ```
//!
//! - 宽度：`b` size 00，`h` 01，`s` 10，`d` 11，`q` size 00 且 opc 高位为 1；opc 低位 1 为取数。scale 为字节数的 log2（`q` 为 4）。
//! - Rn 编号 31 是 SP。读：存数为 Rt（按本 op 的宽度）与 Rn；取数为 Rn。写：取数写 Rt；变址形式另把新基址写回 Rn（结果 `wb`）。
//! - 存数没有 Rt 结果，数据宽度记在属性 `size`（位数）。
//! - 汇编：`ldr q0, [x1, #-8]` 这类无符号偏移放不下的写法读作不缩放形式（同 llvm-mc），打印时总写 `ldur`。
//! - IR 文字：取数 ` %n [offset = 8] : !aarch64.x<1> -> !aarch64.d<0>[, !aarch64.x<1>]`；
//!   存数 ` %t, %n [size = 64, offset = -16] : !aarch64.d<2>, !aarch64.x<31> ->[ !aarch64.x<31>]`

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{OperationState, Type, ValueId};

use super::common::{IrParts, asm_fpr, fname, fphys, fpr_read, gpr_read, int, int_attr, ir_parse, ir_print, name, phys};
use super::ldst_imm::{Addr, Mode, asm_addr};
use super::reg::{FpSize, Fpr, Gpr, R31};
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// 一族中的一个成员
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    pub(super) op: &'static str,
    /// 无符号偏移 / 变址形式的助记符
    pub(super) mnemonic: &'static str,
    /// 不缩放形式的助记符（`ldur` / `stur`）
    pub(super) unscaled: &'static str,
    pub(super) store: bool,
    pub(super) mode: Mode,
}

/// 各成员共有的字段：`data`、`size` 只有存数用，`rt` 只有取数用，`wb` 只有变址形式用
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) data: ValueId,
    pub(super) rt: Fpr,
    pub(super) size: FpSize,
    pub(super) rn: ValueId,
    pub(super) wb: Gpr,
    pub(super) offset: i64,
}

/// 宽度的 (size 字段, opc 高位, scale)
const fn enc(s: FpSize) -> (u32, u32, u32) {
    match s {
        FpSize::B => (0, 0, 0),
        FpSize::H => (1, 0, 1),
        FpSize::S => (2, 0, 2),
        FpSize::D => (3, 0, 3),
        FpSize::Q => (0, 1, 4),
    }
}

/// 由 size 字段与 opc 高位取回宽度
const fn dec(size: u32, hi: u32) -> Option<FpSize> {
    match (size, hi) {
        (0, 0) => Some(FpSize::B),
        (1, 0) => Some(FpSize::H),
        (2, 0) => Some(FpSize::S),
        (3, 0) => Some(FpSize::D),
        (0, 1) => Some(FpSize::Q),
        _ => None,
    }
}

impl Form {
    const fn writeback(&self) -> bool {
        matches!(self.mode, Mode::Pre | Mode::Post)
    }

    /// 不含 size 与 opc 高位
    const fn mask(&self) -> u32 {
        match self.mode {
            Mode::Uimm => 0x3F40_0000,
            _ => 0x3F60_0C00,
        }
    }

    /// 宽度之外的固定位
    const fn base(&self) -> u32 {
        let m = match self.mode {
            Mode::Uimm => return 0x3D00_0000 | (!self.store as u32) << 22,
            Mode::Unscaled => 0,
            Mode::Post => 1,
            Mode::Pre => 3,
        };
        0x3C00_0000 | (!self.store as u32) << 22 | m << 10
    }

    const fn bits(&self, s: FpSize) -> u32 {
        let (size, hi, _) = enc(s);
        self.base() | size << 30 | hi << 23
    }

    pub(super) const fn pattern(&self) -> (u64, u64) {
        (self.mask() as u64, self.base() as u64)
    }

    /// 数据宽度
    const fn width(&self, f: &Fields) -> FpSize {
        if self.store { f.size } else { f.rt.size }
    }

    /// 偏移能否用本形式编码
    fn fits(&self, s: FpSize, off: i64) -> bool {
        let scale = enc(s).2;
        match self.mode {
            Mode::Uimm => off >= 0 && off % (1 << scale) == 0 && off >> scale <= 0xFFF,
            _ => (-256..=255).contains(&off),
        }
    }

    fn check(&self, f: &Fields) -> Result<(), &'static str> {
        if !self.fits(self.width(f), f.offset) {
            return Err(match self.mode {
                Mode::Uimm => "偏移须为非负、按访问大小对齐且不超过 4095 × 大小",
                _ => "偏移超出 -256..=255",
            });
        }
        if self.writeback() && !f.wb.wide {
            return Err("回写的基址必须是 X 寄存器");
        }
        Ok(())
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
        if self.store {
            a.insert(0, ("size", f.size.bits().into()));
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
    fn assemble(&self, operands: &[ValueId], size: Option<i128>, offset: i128, results: &[Type<'_>]) -> Result<Fields, &'static str> {
        let (data, rn) = match (self.store, operands) {
            (true, &[d, n]) => (d, n),
            (false, &[n]) => (ValueId::default(), n),
            _ => return Err("operand 个数不对"),
        };
        let fpr = |t: &Type<'_>| Fpr::try_from(t).map_err(|()| "结果必须是 !aarch64.b / h / s / d / q");
        let gpr = |t: &Type<'_>| Gpr::try_from(t).map_err(|()| "回写结果必须是 !aarch64.x");
        let (rt, wb) = match (self.store, self.writeback(), results) {
            (false, false, [t]) => (fpr(t)?, Gpr::default()),
            (false, true, [t, w]) => (fpr(t)?, gpr(w)?),
            (true, false, []) => (Fpr::default(), Gpr::default()),
            (true, true, [w]) => (Fpr::default(), gpr(w)?),
            _ => return Err("结果个数不对"),
        };
        let size = match size {
            None => FpSize::default(),
            Some(b) => u32::try_from(b).ok().and_then(FpSize::from_bits).ok_or("size 只能是 8 / 16 / 32 / 64 / 128")?,
        };
        let offset = i64::try_from(offset).map_err(|_| "偏移超出范围")?;
        let f = Fields { data, rt, size, rn, wb, offset };
        self.check(&f)?;
        Ok(f)
    }

    pub(super) fn try_from(&self, op: &mlircontext::Operation<'_>) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let size = if self.store { Some(i128::from(int_attr(op, "size")?)) } else { None };
        self.assemble(op.operands(), size, int_attr(op, "offset")?.into(), op.result_types()).map_err(|_| ())
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let names: &[&str] = if self.store { &["size", "offset"] } else { &["offset"] };
        let IrParts { operands, attrs, results } = ir_parse(ssa, p, 1 + self.store as usize, names)?;
        let (size, offset) = if self.store { (Some(attrs[0]), attrs[1]) } else { (None, attrs[0]) };
        self.assemble(&operands, size, offset, &results).or_else(|e| p.err(e))
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print(ssa, p, &self.operands(f), &self.attrs(f), &self.results(f))
    }

    /// 读入后登记寄存器：读数据（存数）与 Rn，写 Rt（取数）与回写的 Rn
    fn regs<'a>(&self, ssa: &mut SsaCfg<'a>, rt: Fpr, rn: Gpr, mut read: impl FnMut(&mut SsaCfg<'a>, u32, Type<'a>) -> ValueId, mut def: impl FnMut(Option<u32>)) -> Fields {
        let data = if self.store { read(ssa, rt.unit(), rt.into()) } else { ValueId::default() };
        let n = read(ssa, rn.unit(R31::Sp), rn.into());
        if !self.store {
            def(Some(rt.unit()));
        }
        if self.writeback() {
            def(rn.def_unit(R31::Sp));
        }
        Fields {
            data,
            rt: if self.store { Fpr::default() } else { rt },
            size: if self.store { rt.size } else { FpSize::default() },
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
        let rt = asm_fpr(p)?;
        p.expect(",")?;
        let (rn, addr) = asm_addr(p)?;
        let offset = match (self.mode, addr) {
            (Mode::Uimm | Mode::Unscaled, Addr::Plain(o)) | (Mode::Pre, Addr::Pre(o)) | (Mode::Post, Addr::Post(o)) => o,
            _ => return p.err("寻址形式不符"),
        };
        if !self.fits(rt.size, offset) {
            return p.err("偏移放不下");
        }
        // `ldr` 写的不缩放偏移：只在无符号偏移放不下时归不缩放形式
        if self.mode == Mode::Unscaled && m == self.mnemonic && (Form { mode: Mode::Uimm, ..*self }).fits(rt.size, offset) {
            return p.err("该偏移用无符号偏移形式");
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
        let rt = if self.store { fpr_read(ssa, f.data, f.size, self.op)? } else { f.rt };
        let t = fname(rt, self.op)?;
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
        let (true, Some(size)) = (word & self.mask() == self.base(), dec(word >> 30, word >> 23 & 1)) else {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        };
        p.advance(4);
        let offset = match self.mode {
            Mode::Uimm => i64::from((word >> 10) & 0xFFF) << enc(size).2,
            _ => i64::from(((word >> 12) & 0x1FF) as i32) << 55 >> 55,
        };
        let rt = Fpr::new(size, (word & 0x1F) as u8);
        let rn = Gpr { wide: true, num: Some(((word >> 5) & 0x1F) as u8) };
        let mut defs = Vec::new();
        let f = self.regs(ssa, rt, rn, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(Fields { offset, ..f })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<Vec<u8>, PrintError> {
        self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let s = self.width(f);
        let rt = if self.store { fpr_read(ssa, f.data, s, self.op)? } else { f.rt };
        let rn = gpr_read(ssa, f.rn, true, self.op)?;
        let imm = match self.mode {
            Mode::Uimm => ((f.offset >> enc(s).2) as u32) << 10,
            _ => ((f.offset as u32) & 0x1FF) << 12,
        };
        let word = self.bits(s) | imm | phys(rn, self.op)? << 5 | fphys(rt, self.op)?;
        Ok(word.to_le_bytes().to_vec())
    }
}
