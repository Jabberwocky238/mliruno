//! 单寄存器访存（立即数寻址）一族的共用实现。不是 op。
//!
//! 每个成员 = 一种数据类型（`ldr`/`ldrb`/`ldrsb`/`ldrh`/`ldrsh`/`ldrsw`/`str`/`strb`/`strh`）× 一种寻址形式：
//!
//! ```text
//! 偏移（缩放）  size 111 V 01 opc   imm12          Rn Rt   `ldr x0, [x1, #8]`      偏移 = imm12 << scale
//! 偏移（不缩放）size 111 V 00 opc 0 imm9  00       Rn Rt   `ldur x0, [x1, #-8]`    偏移 = imm9（有符号）
//! 后变址        size 111 V 00 opc 0 imm9  01       Rn Rt   `ldr x0, [x1], #8`      先访存，再 Rn += imm9
//! 前变址        size 111 V 00 opc 0 imm9  11       Rn Rt   `ldr x0, [x1, #8]!`     先 Rn += imm9，再访存
//! ```
//!
//! - 一个数据类型可有几种编码变体（[`Access`]）：`ldr` / `str` 的 W、X 与浮点 / SIMD 的 B、H、S、D、Q（V = 1），
//!   `ldrsb` 的目的为 W / X 等，按数据寄存器的种类与宽度（[`DataKind`]）选。scale 为访问字节数的 log2（Q 为 4）。
//! - **偏移形式是一个 op**（SPEC 6.9 op 的划分）：缩放与不缩放只是编码不同，按偏移自动选——能缩放就缩放，否则不缩放。
//!   字段 `unscaled` 只在偏移也能缩放、却用了不缩放编码时为真（汇编写了 `ldur`，或机器码就是这样），保证逐字节读回。
//! - 偏移形式的偏移可以是 `:lo12:` 符号（[`Lo12`]）：用缩放编码，imm12 填 0，登记 fixup `ldst<8|16|32|64|128>_lo12`。
//! - Rn 编号 31 是 SP；Rt 为通用寄存器时编号 31 是零寄存器。
//! - 读：存数为 Rt（按本 op 的种类与宽度）与 Rn；取数为 Rn。写：取数写 Rt；变址形式另把新基址写回 Rn（结果 `wb`）。
//! - 存数没有 Rt 结果；有多种变体时数据的种类与宽度记在属性 `size`（位数）与 `fp`（浮点 / SIMD 为 1，否则省略）。
//! - 变址形式的 Rt 与 Rn 不能是同一通用寄存器（结果不可预测，汇编时拒绝，同 llvm-mc）。
//! - IR 文字：取数 ` %n [offset = 8] : !aarch64.x<1> -> !aarch64.x<0>[, !aarch64.x<1>]`，符号 ` %n, @foo+8 : ..`；
//!   存数 ` %t, %n [size = 64, offset = -16] : !aarch64.x<2>, !aarch64.x<31> ->[ !aarch64.x<31>]`；
//!   强制不缩放再加 `unscaled = 1`。

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Interners, NamedAttr, OperationState, Ty, Type, ValueId};

use super::branch::ldst_lo12;
use super::common::{IrOpt, asm_data, asm_gpr, data_read, dname, dphys, gpr_read, ir_parse_opt, ir_print_sym, name, phys};
use super::reg::{DataKind, DataReg, Gpr, R31};
use super::symbol::{Lo12, Symbol};
use crate::{AsmCursor, Cursor, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg, Target};

/// 寻址形式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    /// 偏移（缩放 / 不缩放按偏移自动选）
    Offset,
    /// 前变址
    Pre,
    /// 后变址
    Post,
}

/// 单寄存器访存的一种编码变体：`size`、`opc`（含 V 位由种类决定）与数据寄存器的种类、宽度
#[derive(Debug, Clone, Copy)]
pub(super) struct Access {
    pub(super) size: u32,
    pub(super) opc: u32,
    pub(super) kind: DataKind,
}

impl Access {
    /// 访问字节数的 log2
    const fn scale(self) -> u32 {
        if self.kind.is_fp() && self.opc & 2 != 0 { 4 } else { self.size }
    }

    /// size、V、opc 三个字段
    const fn head(self) -> u32 {
        self.size << 30 | (self.kind.is_fp() as u32) << 26 | self.opc << 22
    }
}

/// 成对访存与寄存器偏移族用的旧变体（只有通用寄存器）：`size`、`opc` 与数据位宽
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
    /// 缩放偏移 / 变址形式的助记符
    pub(super) mnemonic: &'static str,
    /// 不缩放偏移的助记符（`ldur` 等）
    pub(super) unscaled: &'static str,
    pub(super) store: bool,
    pub(super) variants: &'static [Access],
    pub(super) mode: Mode,
}

/// 各成员共有的字段：`data`、`kind` 只有存数用，`rt` 只有取数用，`wb` 只有变址形式用，
/// 符号偏移与 `unscaled` 只有偏移形式用
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fields {
    pub(super) data: ValueId,
    pub(super) rt: DataReg,
    pub(super) kind: DataKind,
    pub(super) rn: ValueId,
    pub(super) wb: Gpr,
    pub(super) offset: Lo12,
    pub(super) unscaled: bool,
}

/// 地址里读到的寻址形式与偏移
pub(super) enum Addr {
    Plain(i64),
    Pre(i64),
    Post(i64),
}

/// 汇编里读 `[Xn|SP{, #imm}]{!}` 或 `[Xn|SP], #imm`
pub(super) fn asm_addr(p: &mut AsmCursor<'_>) -> Result<(Gpr, Addr), ParseError> {
    let (rn, a) = asm_addr_lo12(p)?;
    match a {
        AddrLo12::Plain(Lo12::Imm(o)) => Ok((rn, Addr::Plain(o))),
        AddrLo12::Plain(Lo12::Symbol(_)) => p.err("这里不能写 :lo12: 符号"),
        AddrLo12::Pre(o) => Ok((rn, Addr::Pre(o))),
        AddrLo12::Post(o) => Ok((rn, Addr::Post(o))),
    }
}

/// 地址里读到的寻址形式与偏移（偏移形式可为 `:lo12:` 符号）
pub(super) enum AddrLo12 {
    Plain(Lo12),
    Pre(i64),
    Post(i64),
}

/// 汇编里读 `[Xn|SP{, #imm | , :lo12:sym}]{!}` 或 `[Xn|SP], #imm`
pub(super) fn asm_addr_lo12(p: &mut AsmCursor<'_>) -> Result<(Gpr, AddrLo12), ParseError> {
    p.expect("[")?;
    let rn = asm_gpr(p, R31::Sp)?;
    if !rn.wide {
        return p.err("基址必须是 X 寄存器或 SP");
    }
    if p.eat("]") {
        if p.eat(",") {
            return Ok((rn, AddrLo12::Post(p.imm()?)));
        }
        return Ok((rn, AddrLo12::Plain(Lo12::Imm(0))));
    }
    p.expect(",")?;
    if let Some(s) = Lo12::asm_parse_symbol(p)? {
        p.expect("]")?;
        return Ok((rn, AddrLo12::Plain(Lo12::Symbol(s))));
    }
    let off = p.imm()?;
    p.expect("]")?;
    Ok((rn, if p.eat("!") { AddrLo12::Pre(off) } else { AddrLo12::Plain(Lo12::Imm(off)) }))
}

const UIMM_MASK: u32 = 0xFFC0_0000;
const IMM9_MASK: u32 = 0xFFE0_0C00;

/// 偏移能否用缩放编码
const fn fits_uimm(a: Access, off: i64) -> bool {
    let s = a.scale();
    off >= 0 && off % (1 << s) == 0 && off >> s <= 0xFFF
}

const fn fits_imm9(off: i64) -> bool {
    off >= -256 && off <= 255
}

const fn uimm_bits(a: Access) -> u32 {
    a.head() | 0x3900_0000
}

const fn imm9_bits(a: Access, m: u32) -> u32 {
    a.head() | 0x3800_0000 | m << 10
}

/// 编码用的形式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Enc {
    /// 缩放的 imm12
    Uimm,
    /// imm9 + 低两位 `m`（00 不缩放、01 后变址、11 前变址）
    Imm9(u32),
}

impl Form {
    const fn writeback(&self) -> bool {
        matches!(self.mode, Mode::Pre | Mode::Post)
    }

    /// 判定表项个数：偏移形式每个变体两项（缩放、不缩放），变址形式一项
    pub(super) const fn patterns(&self) -> usize {
        match self.mode {
            Mode::Offset => self.variants.len() * 2,
            _ => self.variants.len(),
        }
    }

    /// 第 `i` 个判定表项
    pub(super) const fn pattern(&self, i: usize) -> (u64, u64) {
        let (mask, bits) = match self.mode {
            Mode::Offset if i % 2 == 0 => (UIMM_MASK, uimm_bits(self.variants[i / 2])),
            Mode::Offset => (IMM9_MASK, imm9_bits(self.variants[i / 2], 0)),
            Mode::Post => (IMM9_MASK, imm9_bits(self.variants[i], 1)),
            Mode::Pre => (IMM9_MASK, imm9_bits(self.variants[i], 3)),
        };
        (mask as u64, bits as u64)
    }

    /// 访存事实：基址 rn；偏移与前变址的地址是 rn + 偏移，后变址的是 rn；宽度按数据寄存器的种类；`:lo12:` 符号偏移
    /// 不是常量，算作基址所指的整个对象
    pub(super) fn mem_access(&self, f: &Fields) -> alloc::vec::Vec<crate::Access> {
        let bytes = self.variant(self.width(f)).map(|v| 1u64 << v.scale());
        let (size, offset) = match (&f.offset, self.mode, bytes) {
            (_, Mode::Post, Some(b)) => (crate::AccessSize::Fixed(Some(b)), 0),
            (Lo12::Imm(i), _, Some(b)) => (crate::AccessSize::Fixed(Some(b)), *i),
            _ => (crate::AccessSize::Whole, 0),
        };
        let a = if self.store { crate::Access::write(f.rn, size) } else { crate::Access::read(f.rn, size) };
        alloc::vec![crate::Access { offset, ..a }]
    }

    fn variant(&self, kind: DataKind) -> Option<Access> {
        self.variants.iter().copied().find(|v| v.kind == kind)
    }

    /// 数据的种类与宽度
    fn width(&self, f: &Fields) -> DataKind {
        if self.store { f.kind } else { f.rt.kind() }
    }

    /// 存数且有多种变体时 IR 记数据的种类与宽度
    const fn has_kind(&self) -> bool {
        self.store && self.variants.len() > 1
    }

    /// 检查并选出（变体，编码形式）
    fn check(&self, f: &Fields) -> Result<(Access, Enc), &'static str> {
        let v = self.variant(self.width(f)).ok_or("该数据类型没有这种寄存器")?;
        if self.writeback() && !f.wb.wide {
            return Err("回写的基址必须是 X 寄存器");
        }
        let enc = match (self.mode, &f.offset) {
            (Mode::Offset, Lo12::Symbol(_)) if f.unscaled => return Err(":lo12: 符号只能用缩放编码"),
            (Mode::Offset, Lo12::Symbol(_)) => Enc::Uimm,
            (Mode::Offset, &Lo12::Imm(o)) => match (fits_uimm(v, o), f.unscaled) {
                (true, false) => Enc::Uimm,
                (true, true) => Enc::Imm9(0),
                (false, true) => return Err("unscaled 只在偏移也能缩放时写"),
                (false, false) if fits_imm9(o) => Enc::Imm9(0),
                (false, false) => return Err("偏移须为 -256..=255，或非负、按访问大小对齐且不超过 4095 × 大小"),
            },
            (_, Lo12::Symbol(_)) => return Err("变址形式不能写 :lo12: 符号"),
            (_, _) if f.unscaled => return Err("变址形式没有 unscaled"),
            (_, &Lo12::Imm(o)) if fits_imm9(o) => Enc::Imm9(if self.mode == Mode::Pre { 3 } else { 1 }),
            (_, Lo12::Imm(_)) => return Err("偏移超出 -256..=255"),
        };
        Ok((v, enc))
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

    /// 整数属性（符号另记）
    fn attrs(&self, f: &Fields) -> Vec<(&'static str, i128)> {
        let mut a = Vec::new();
        if self.has_kind() {
            a.push(("size", self.width(f).bits().into()));
            if self.width(f).is_fp() {
                a.push(("fp", 1));
            }
        }
        if let Lo12::Imm(o) = f.offset {
            a.push(("offset", o.into()));
        }
        if f.unscaled {
            a.push(("unscaled", 1));
        }
        a
    }

    pub(super) fn state<'a>(&self, f: &Fields, itn: &mlircontext::Interners) -> OperationState<'a> {
        let mut attrs: Vec<NamedAttr<'a>> = self.attrs(f).into_iter().map(|(k, v)| NamedAttr::int(k, v as i64)).collect();
        if let Lo12::Symbol(s) = &f.offset {
            attrs.extend(s.attrs());
        }
        let mut st = OperationState { attrs, ..OperationState::default() };
        for v in self.operands(f) {
            st = st.operand(v);
        }
        st.results_ty((self.results(f)).into_iter().map(|t| itn.legacy_ty(&t)))
    }

    /// 由 operand、符号、属性（`size`、`fp`、`offset`、`unscaled`，没写为 `None`）、结果类型拼出字段
    fn assemble(&self, operands: &[ValueId], symbol: Option<Symbol>, attrs: [Option<i128>; 4], results: &[Ty], itn: &Interners) -> Result<Fields, &'static str> {
        let (data, rn) = match (self.store, operands) {
            (true, &[d, n]) => (d, n),
            (false, &[n]) => (ValueId::default(), n),
            _ => return Err("operand 个数不对"),
        };
        let data_reg = |t: &Ty| DataReg::try_from(itn.legacy_type(*t)).map_err(|()| "结果必须是寄存器");
        let gpr = |t: &Ty| Gpr::try_from(itn.legacy_type(*t)).map_err(|()| "回写结果必须是 !aarch64.x");
        let (rt, wb) = match (self.store, self.writeback(), results) {
            (false, false, [t]) => (data_reg(t)?, Gpr::default()),
            (false, true, [t, w]) => (data_reg(t)?, gpr(w)?),
            (true, false, []) => (DataReg::default(), Gpr::default()),
            (true, true, [w]) => (DataReg::default(), gpr(w)?),
            _ => return Err("结果个数不对"),
        };
        let [size, fp, offset, unscaled] = attrs;
        let kind = match (self.store, self.has_kind(), size, fp) {
            (false, _, None, None) => DataKind::default(),
            (true, false, None, None) => self.variants[0].kind,
            (true, true, Some(b), fp) => {
                let fp = match fp {
                    None => false,
                    Some(1) => true,
                    Some(_) => return Err("fp 只能是 1（或省略）"),
                };
                u32::try_from(b).ok().and_then(|b| DataKind::from_bits(fp, b)).ok_or("size / fp 不是合法的数据寄存器")?
            }
            _ => return Err("size / fp 属性不对"),
        };
        let offset = match (symbol, offset) {
            (Some(s), None) => Lo12::Symbol(s),
            (None, Some(o)) => Lo12::Imm(i64::try_from(o).map_err(|_| "偏移超出范围")?),
            (None, None) => return Err("缺少 offset"),
            (Some(_), Some(_)) => return Err("符号与 offset 只能有一个"),
        };
        let unscaled = match unscaled {
            None => false,
            Some(1) => true,
            Some(_) => return Err("unscaled 只能是 1（或省略）"),
        };
        let f = Fields { data, rt, kind, rn, wb, offset, unscaled };
        self.check(&f)?;
        Ok(f)
    }

    const NAMES: [&'static str; 4] = ["size", "fp", "offset", "unscaled"];

    pub(super) fn from_op(&self, op: &mlircontext::Operation<'_>, itn: &Interners) -> Result<Fields, ()> {
        if &**op.name() != self.op {
            return Err(());
        }
        let mut attrs = [None; 4];
        for (i, n) in Self::NAMES.iter().enumerate() {
            if op.attr(itn, n).is_some() {
                attrs[i] = Some(i128::from(op.int_attr(itn, n).ok_or(())?));
            }
        }
        let symbol = Symbol::from_attrs(op, itn)?;
        self.assemble(op.operands(), symbol, attrs, op.result_types(), itn).map_err(|_| ())
    }

    pub(super) fn ir_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Fields, ParseError> {
        let IrOpt { operands, symbol, attrs, results } = ir_parse_opt(ssa, p, 1 + self.store as usize, &Self::NAMES)?;
        let attrs = [attrs[0], attrs[1], attrs[2], attrs[3]];
        self.assemble(&operands, symbol, attrs, &results, ssa.interners()).or_else(|e| p.err(e))
    }

    pub(super) fn ir_print(&self, f: &Fields, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        ir_print_sym(ssa, p, &self.operands(f), f.offset.symbol(), &self.attrs(f), &self.results(f))
    }

    /// 读入后登记寄存器：读数据（存数）与 Rn，写 Rt（取数）与回写的 Rn
    fn regs<'a>(&self, ssa: &mut SsaCfg<'a>, rt: DataReg, rn: Gpr, mut read: impl FnMut(&mut SsaCfg<'a>, u32, Type<'a>) -> ValueId, mut def: impl FnMut(Option<u32>)) -> Fields {
        let data = if self.store { read(ssa, rt.unit(), rt.into()) } else { ValueId::default() };
        let n = read(ssa, rn.unit(R31::Sp), rn.into());
        if !self.store {
            def(rt.def_unit());
        }
        if self.writeback() {
            def(rn.def_unit(R31::Sp));
        }
        Fields {
            data,
            rt: if self.store { DataReg::default() } else { rt },
            kind: if self.store { rt.kind() } else { DataKind::default() },
            rn: n,
            wb: if self.writeback() { rn } else { Gpr::default() },
            ..Fields::default()
        }
    }

    pub(super) fn asm_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Fields, ParseError> {
        let m = p.word()?;
        let ur = match self.mode {
            Mode::Offset if m == self.unscaled => true,
            _ if m == self.mnemonic => false,
            _ => return p.err(format!("不是 {}", self.mnemonic)),
        };
        let rt = asm_data(p)?;
        let Some(v) = self.variant(rt.kind()) else { return p.err("该数据类型没有这种寄存器") };
        p.expect(",")?;
        let (rn, addr) = asm_addr_lo12(p)?;
        let (offset, unscaled) = match (self.mode, addr) {
            (Mode::Offset, AddrLo12::Plain(Lo12::Symbol(_))) if ur => return p.err(":lo12: 符号要写 ldr / str"),
            (Mode::Offset, AddrLo12::Plain(Lo12::Imm(o))) if ur => {
                if !fits_imm9(o) {
                    return p.err("偏移超出 -256..=255");
                }
                (Lo12::Imm(o), fits_uimm(v, o))
            }
            (Mode::Offset, AddrLo12::Plain(off)) => (off, false),
            (Mode::Pre, AddrLo12::Pre(o)) | (Mode::Post, AddrLo12::Post(o)) => (Lo12::Imm(o), false),
            _ => return p.err("寻址形式不符"),
        };
        if self.writeback() && matches!(rt, DataReg::Gpr(g) if g.num == rn.num) && rn.num != Some(31) {
            return p.err("回写的基址同时是数据寄存器，结果不可预测");
        }
        p.end_line()?;
        let mut defs = Vec::new();
        let f = self.regs(ssa, rt, rn, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        let f = Fields { offset, unscaled, ..f };
        self.check(&f).or_else(|e| p.err(e))?;
        Ok(f)
    }

    /// （数据寄存器，基址寄存器，变体，编码形式）
    fn regs_of(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<(DataReg, Gpr, Access, Enc), PrintError> {
        let (v, enc) = self.check(f).map_err(|e| PrintError::new(format!("{}: {e}", self.op)))?;
        let rt = if self.store { data_read(ssa, f.data, f.kind, self.op)? } else { f.rt };
        Ok((rt, gpr_read(ssa, f.rn, true, self.op)?, v, enc))
    }

    pub(super) fn asm_print(&self, f: &Fields, ssa: &SsaCfg<'_>) -> Result<String, PrintError> {
        let (rt, rn, _, enc) = self.regs_of(f, ssa)?;
        let t = dname(rt, self.op)?;
        let n = name(rn, R31::Sp, self.op)?;
        Ok(match (self.mode, &f.offset) {
            (_, Lo12::Symbol(s)) => format!("{} {t}, [{n}, {}]", self.mnemonic, Lo12::asm_symbol(s)),
            (Mode::Offset, &Lo12::Imm(off)) => {
                let m = if enc == Enc::Uimm { self.mnemonic } else { self.unscaled };
                if off == 0 { format!("{m} {t}, [{n}]") } else { format!("{m} {t}, [{n}, #{off}]") }
            }
            (Mode::Pre, &Lo12::Imm(off)) => format!("{} {t}, [{n}, #{off}]!", self.mnemonic),
            (Mode::Post, &Lo12::Imm(off)) => format!("{} {t}, [{n}], #{off}", self.mnemonic),
        })
    }

    pub(super) fn mc_parse<'a>(&self, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Fields, ParseError> {
        let Some(word) = p.peek_u32_le() else { return p.err("不足 4 字节") };
        let Some((v, enc)) = (0..self.patterns()).find_map(|i| {
            let (mask, bits) = self.pattern(i);
            let v = self.variants[if self.mode == Mode::Offset { i / 2 } else { i }];
            let enc = if self.mode == Mode::Offset && i % 2 == 0 { Enc::Uimm } else { Enc::Imm9(word >> 10 & 3) };
            (u64::from(word) & mask == bits).then_some((v, enc))
        }) else {
            return p.err(format!("不是 {} 的编码", self.mnemonic));
        };
        p.advance(4);
        let offset = match enc {
            Enc::Uimm => i64::from((word >> 10) & 0xFFF) << v.scale(),
            Enc::Imm9(_) => i64::from(((word >> 12) & 0x1FF) as i32) << 55 >> 55,
        };
        let unscaled = self.mode == Mode::Offset && enc != Enc::Uimm && fits_uimm(v, offset);
        let rt = DataReg::with(v.kind, Some((word & 0x1F) as u8));
        let rn = Gpr { wide: true, num: Some(((word >> 5) & 0x1F) as u8) };
        let mut defs = Vec::new();
        let f = self.regs(ssa, rt, rn, |ssa, u, t| p.read_reg(ssa, u, t), |u| defs.push(u));
        for u in defs {
            p.def_reg(u);
        }
        Ok(Fields { offset: Lo12::Imm(offset), unscaled, ..f })
    }

    pub(super) fn mc_print(&self, f: &Fields, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let (rt, rn, v, enc) = self.regs_of(f, ssa)?;
        let off = f.offset.imm().unwrap_or(0);
        let word = match enc {
            Enc::Uimm => uimm_bits(v) | ((off >> v.scale()) as u32) << 10,
            Enc::Imm9(m) => imm9_bits(v, m) | ((off as u32) & 0x1FF) << 12,
        };
        out.u32_le(word | phys(rn, self.op)? << 5 | dphys(rt, self.op)?);
        if let Lo12::Symbol(s) = &f.offset {
            out.fixup(0, ldst_lo12(v.scale()), Target::Symbol(s.name.clone()), s.addend);
        }
        Ok(())
    }
}
