//! 内存操作数 `[base + scale*index + disp]`（64 位寻址）：[`Mem`]。不是 op。
//!
//! - 基址、变址是两个可有可无的 operand 分组（各 0 或 1 个值，按 64 位读）；位移是数或符号（[`Disp`]）；
//!   `rip` 相对时没有基址、变址，符号位移经 fixup `rel32`（否则 `abs32s`）。
//! - 只是编码不同的写法（位移用 1 还是 4 字节、多余的 SIB）合在同一个操作数里，用 `disp_len` / `sib` 记下，
//!   机器码逐字节读回；汇编读入总是取最短编码（同 llvm-mc）。
//! - 汇编（Intel）：`[rcx + 4*rdx + 8]`、`[rip + foo+8]`、`[rsp]`、`[16]`；宽度关键字（`qword ptr`）由 op 打印。
//! - 在 op 里：基址、变址是两个可选 operand（`base`、`index`），其余是一个属性 [`Addr`]
//!   （`addr = {scale = 4 : i64, disp = 8 : i64}`；项：`scale`、`disp` 或 `symbol`/`addend`、`rip`、`disp_len`、`sib`，缺省的不写）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, NamedAttr, ValueId};

use super::common::{asm_gpr, asm_int, flag, gpr_of, int, phys};
use super::enc::MemPhys;
use super::reg::{Gpr, Size};
use super::symbol::Symbol;
use super::sdm::Track;
use super::vreg::{VecWidth, Vreg};
use crate::{AsmCursor, Cursor, ParseError, PrintError, PropValue, Reg, SsaCfg};
use mlircontext::Slot;

/// 位移：32 位有符号数，或符号（写符号时字段填 0，登记 fixup）
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Disp {
    Imm(i64),
    Symbol(Symbol),
}

impl Default for Disp {
    fn default() -> Self {
        Self::Imm(0)
    }
}

/// 内存操作数
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mem {
    /// 基址寄存器的值
    pub base: Option<ValueId>,
    /// 变址寄存器的值
    pub index: Option<ValueId>,
    /// 变址的倍数：1 / 2 / 4 / 8
    pub scale: u8,
    pub disp: Disp,
    /// 相对 rip
    pub rip: bool,
    /// 位移的编码长度：0 按值自动；1 / 4 强制
    pub disp_len: u8,
    /// 强制带 SIB 字节
    pub sib: bool,
    /// 段超越前缀（`gs:[rax]`；0..5 依次 `es` `cs` `ss` `ds` `fs` `gs`）
    pub seg: Option<u8>,
    /// 32 位寻址（基址、变址按 32 位读）。基址、变址的值都是 32 位寄存器时不写也是
    pub a32: bool,
    /// 16 位寻址（`[bx + si]`，基址、变址按 16 位读）。基址、变址的值都是 16 位寄存器时不写也是
    pub a16: bool,
    /// 64 位寻址：基址、变址的值是别的位宽写的（`mov ecx, 1` 之后的 `[rcx]`）时记下
    pub a64: bool,
}

impl Default for Mem {
    fn default() -> Self {
        Self { base: None, index: None, scale: 1, disp: Disp::Imm(0), rip: false, disp_len: 0, sib: false, seg: None, a32: false, a16: false, a64: false }
    }
}

/// 段寄存器名，下标即编号
pub(super) const SEGS: [&str; 6] = ["es", "cs", "ss", "ds", "fs", "gs"];

fn valid_scale(s: i64) -> Option<u8> {
    matches!(s, 1 | 2 | 4 | 8).then_some(s as u8)
}

impl Mem {
    /// 字段之间是否自洽
    fn check(&self) -> Result<(), &'static str> {
        if self.rip && (self.base.is_some() || self.index.is_some()) {
            return Err("rip 相对时不能有基址、变址");
        }
        // 32 位寻址（与不带寄存器的绝对地址）的位移可写成无符号（`[ebx + 3735928559]`），编码取低 32 位
        // 不带寄存器的绝对地址可以是 64 位（`movabs` 的 moffs64）
        if let Disp::Imm(v) = self.disp
            && (self.base.is_some() || self.index.is_some() || self.rip)
            && !(i64::from(i32::MIN)..=i64::from(u32::MAX)).contains(&v)
        {
            return Err("位移超出 32 位");
        }
        if !matches!(self.disp_len, 0 | 1 | 4) {
            return Err("disp_len 只能是 0 / 1 / 4");
        }
        if self.seg.is_some_and(|s| s > 5) {
            return Err("seg 只能是 0..5");
        }
        Ok(())
    }

    /// 汇编里读 `[..]`（宽度关键字由 op 读）；`disp`：指令前的 `{disp8}` / `{disp32}`（见 [`asm_disp_hint`]）
    pub(super) fn asm_parse<'a>(ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>, disp: u8) -> Result<Self, ParseError> {
        let mut m = Self::asm_phys(p)?;
        m.force_disp(disp);
        Ok(Self::read(ssa, p, m))
    }

    /// 汇编里读 `[..]`，基址、变址取物理编号（还没读寄存器的值）
    pub(super) fn asm_phys(p: &mut AsmCursor<'_>) -> Result<MemPhys, ParseError> {
        let mut m = Self::default();
        // 段超越：`gs:[rax]`
        p.ws();
        let save = p.pos();
        if let Ok(w) = p.word() {
            match SEGS.iter().position(|s| *s == w) {
                Some(n) if p.eat(":") => m.seg = Some(n as u8),
                _ => p.reset(save),
            }
        } else {
            p.reset(save);
        }
        p.expect("[")?;
        let (mut base, mut index): (Option<Gpr>, Option<Gpr>) = (None, None);
        // VSIB（gather / scatter）的向量变址
        let mut vidx: Option<Vreg> = None;
        // `[eip]`：rip 相对的 32 位寻址
        let mut eip = false;
        let mut disp: i64 = 0;
        let mut first = true;
        // 写了 riz / eiz（是否 eiz）
        let mut iz: Option<bool> = None;
        loop {
            p.ws();
            let neg = if p.eat("-") {
                true
            } else if first || p.eat("+") {
                false
            } else {
                break;
            };
            first = false;
            p.ws();
            let save = p.pos();
            // 带引号的符号（`["al"]`：与寄存器同名的符号）
            if p.quoted().is_some() {
                if neg || matches!(m.disp, Disp::Symbol(_)) {
                    return p.err("符号位移只能有一个，且不能取负");
                }
                p.reset(save);
                m.disp = Disp::Symbol(Symbol::asm_parse(p)?);
                continue;
            }
            let w = p.word()?;
            if (w == "rip" || w == "eip") && !neg {
                m.rip = true;
                eip = w == "eip";
            } else if (w == "riz" || w == "eiz") && !neg {
                // 不带变址的 SIB（变址字段 100）；`riz*4` 记倍数
                if iz.is_some() {
                    return p.err("riz / eiz 只能写一次");
                }
                m.sib = true;
                iz = Some(w == "eiz");
                if p.eat("*") {
                    let s = asm_int(p)?;
                    m.scale = valid_scale(s).map_or_else(|| p.err("倍数只能是 1 / 2 / 4 / 8"), Ok)?;
                }
            } else if let Some(v) = Vreg::from_asm(w) {
                if neg || vidx.is_some() || index.is_some() {
                    return p.err("向量变址只能有一个，且不能取负");
                }
                if p.eat("*") {
                    let s = asm_int(p)?;
                    m.scale = valid_scale(s).map_or_else(|| p.err("倍数只能是 1 / 2 / 4 / 8"), Ok)?;
                }
                vidx = Some(v);
            } else if let Some(r) = Gpr::from_asm(w) {
                if neg || r.size == Size::B {
                    return p.err("基址 / 变址须是 64 / 32 / 16 位寄存器");
                }
                if p.eat("*") {
                    let s = asm_int(p)?;
                    if index.is_some() {
                        return p.err("变址重复");
                    }
                    m.scale = valid_scale(s).map_or_else(|| p.err("倍数只能是 1 / 2 / 4 / 8"), Ok)?;
                    index = Some(r);
                } else if base.is_none() {
                    base = Some(r);
                } else if index.is_none() && vidx.is_none() {
                    index = Some(r);
                } else {
                    return p.err("寄存器太多");
                }
            } else if w.starts_with(|c: char| c.is_ascii_digit()) {
                p.reset(save);
                let v = asm_int(p)?;
                if !neg && p.eat("*") {
                    p.ws();
                    let at = p.pos();
                    let w2 = p.word().ok();
                    // `4*eiz`：不带变址的 SIB（倍数照样编进 SIB）
                    if let Some(z @ ("riz" | "eiz")) = w2 {
                        if iz.is_some() {
                            return p.err("riz / eiz 只能写一次");
                        }
                        m.scale = valid_scale(v).map_or_else(|| p.err("倍数只能是 1 / 2 / 4 / 8"), Ok)?;
                        m.sib = true;
                        iz = Some(z == "eiz");
                        continue;
                    }
                    if let Some(vr) = w2.and_then(Vreg::from_asm) {
                        if vidx.is_some() || index.is_some() {
                            return p.err("变址重复");
                        }
                        m.scale = valid_scale(v).map_or_else(|| p.err("倍数只能是 1 / 2 / 4 / 8"), Ok)?;
                        vidx = Some(vr);
                        continue;
                    }
                    p.reset(at);
                    let r = asm_gpr(p)?;
                    if index.is_some() || vidx.is_some() || !matches!(r.size, Size::Q | Size::D) {
                        return p.err("变址重复或不是 64 / 32 位寄存器");
                    }
                    m.scale = valid_scale(v).map_or_else(|| p.err("倍数只能是 1 / 2 / 4 / 8"), Ok)?;
                    index = Some(r);
                } else {
                    disp = if neg { disp.wrapping_sub(v) } else { disp.wrapping_add(v) };
                }
            } else {
                if neg || matches!(m.disp, Disp::Symbol(_)) {
                    return p.err("符号位移只能有一个，且不能取负");
                }
                p.reset(save);
                m.disp = Disp::Symbol(Symbol::asm_parse(p)?);
            }
        }
        p.expect("]")?;
        m.disp = match m.disp {
            Disp::Symbol(mut s) => {
                s.addend += disp;
                Disp::Symbol(s)
            }
            Disp::Imm(_) => Disp::Imm(disp),
        };
        if let Err(e) = m.check() {
            return p.err(e);
        }
        // 16 位寻址：bx / bp 与 si / di
        let a16 = base.is_some_and(|b| b.size == Size::W) || index.is_some_and(|i| i.size == Size::W);
        if a16 {
            let ok = |r: Option<Gpr>, set: &[u8]| r.is_none_or(|r| r.size == Size::W && r.num.is_some_and(|n| set.contains(&n)));
            let pair = match (base, index) {
                (Some(b), Some(i)) if matches!(b.num, Some(6 | 7)) => (Some(i), Some(b)),
                other => other,
            };
            let single = pair.1.is_none() && ok(pair.0, &[3, 5, 6, 7]);
            if !(single || (ok(pair.0, &[3, 5]) && ok(pair.1, &[6, 7]))) || m.scale != 1 || m.rip || m.sib || vidx.is_some() || matches!(m.disp, Disp::Symbol(_)) {
                return p.err("16 位寻址只能是 bx / bp 加 si / di 的组合（无倍数、无符号位移）");
            }
            if let Disp::Imm(v) = m.disp
                && !(-32768..=65535).contains(&v)
            {
                return p.err("16 位寻址的位移超出 16 位");
            }
            return Ok(MemPhys { base: base.and_then(|b| b.num), index: index.and_then(|i| i.num), scale: 1, disp: m.disp, rip: false, disp_len: m.disp_len, sib: false, a32: false, seg: m.seg, vsib: 0, a16 });
        }
        if index.is_some_and(|i| i.num == Some(super::reg::RSP)) {
            return p.err("rsp 不能作变址");
        }
        let (a32, mixed) = match (base, index) {
            (Some(b), Some(i)) => (b.size == Size::D, b.size != i.size),
            (Some(r), None) | (None, Some(r)) => (r.size == Size::D, false),
            (None, None) => (iz == Some(true), false),
        };
        if vidx.is_some() && (m.rip || iz.is_some()) {
            return p.err("向量变址不能与 rip / riz 同用");
        }
        let mixed = mixed || (index.is_some() && iz.is_some()) || iz.is_some_and(|e| base.is_some_and(|b| (b.size == Size::D) != e));
        let a32 = a32 || eip;
        if mixed || (a32 && m.rip && !eip) {
            return p.err("基址、变址须同为 64 位或同为 32 位寄存器（32 位时不能 rip 相对）");
        }
        if let Disp::Imm(v) = m.disp
            && (base.is_some() || index.is_some() || vidx.is_some() || m.rip)
            && if a32 { !(i64::from(i32::MIN)..=i64::from(u32::MAX)).contains(&v) } else { i32::try_from(v).is_err() }
        {
            return p.err("位移超出 32 位（64 位寻址须在 i32 范围内）");
        }
        Ok(MemPhys {
            base: base.and_then(|b| b.num),
            index: index.and_then(|i| i.num).or(vidx.and_then(|v| v.num)),
            scale: m.scale,
            disp: m.disp,
            rip: m.rip,
            disp_len: m.disp_len,
            sib: m.sib,
            a32,
            seg: m.seg,
            vsib: vidx.map_or(0, |v| vsib_of(v.width)),
            a16: false,
        })
    }

    /// 汇编：`[rcx + 4*rdx + 8]`
    pub(super) fn asm_print(&self, ssa: &SsaCfg<'_>, op: &str) -> Result<String, PrintError> {
        self.phys(ssa, op).map(|m| m.asm())
    }

    /// 编码用：基址、变址换成物理编号
    pub(super) fn phys(&self, ssa: &SsaCfg<'_>, op: &str) -> Result<MemPhys, PrintError> {
        let reg = |v: Option<ValueId>| -> Result<Option<u8>, PrintError> { v.map(|v| gpr_of(ssa, v, op).and_then(|g| phys(g, op))).transpose() };
        // VSIB：变址是向量寄存器
        let vidx = self.index.and_then(|v| Vreg::from_type(ssa.value(v).ty()).ok());
        let index = match vidx {
            Some(v) => Some(v.num.ok_or_else(|| PrintError::new(format!("{op}: 向量变址还是虚拟寄存器")))?),
            None => reg(self.index)?,
        };
        if vidx.is_none() && index == Some(super::reg::RSP) {
            return Err(PrintError::new(format!("{op}: rsp 不能作变址")));
        }
        // 基址、变址都是 32 位寄存器时为 32 位寻址，否则按 64 位（只看物理编号）
        let mut sizes = Vec::new();
        for v in [self.base, if vidx.is_some() { None } else { self.index }].into_iter().flatten() {
            sizes.push(gpr_of(ssa, v, op)?.size);
        }
        Ok(MemPhys {
            // 没有寄存器时只有 `[eiz]`（带 SIB）算 32 位寻址
            // 写明的位宽优先（值可能是同一寄存器别的位宽写的），没写才按值的类型
            a32: if sizes.is_empty() { self.a32 && (self.sib || self.rip) } else { !self.a64 && !self.a16 && (self.a32 || sizes.iter().all(|s| *s == Size::D)) },
            a16: !sizes.is_empty() && !self.a64 && !self.a32 && (self.a16 || sizes.iter().all(|s| *s == Size::W)),
            base: reg(self.base)?,
            index,
            scale: self.scale,
            disp: self.disp.clone(),
            rip: self.rip,
            disp_len: self.disp_len,
            sib: self.sib,
            seg: self.seg,
            vsib: vidx.map_or(0, |v| vsib_of(v.width)),
        })
    }

    /// 按物理编号读出基址、变址的当前值（机器码读回；汇编读入也经这里）
    pub(super) fn read<'a>(ssa: &mut SsaCfg<'a>, p: &mut impl Track, m: MemPhys) -> Self {
        let mut reg = |n: Option<u8>| {
            n.map(|n| {
                let g = if m.a16 { Gpr::new(Size::W, n) } else if m.a32 { Gpr::new(Size::D, n) } else { Gpr::q(n) };
                Track::read_reg(p, ssa, g.unit(), g.into())
            })
        };
        let base = reg(m.base);
        let index = match vsib_width(m.vsib) {
            Some(w) => m.index.map(|n| {
                let v = Vreg::new(w, n);
                Track::read_reg(p, ssa, v.unit(), v.to_type())
            }),
            None => reg(m.index),
        };
        // 寄存器的当前值可能是别的位宽写的：32 位寻址记下来
        let gpr = base.is_some() || (index.is_some() && m.vsib == 0) || m.sib || m.rip;
        // 64 位寻址只在按值的类型会推成 32 / 16 位（值全是 32 位或全是 16 位寄存器）时记
        let sizes: Vec<Size> = [base, if m.vsib == 0 { index } else { None }].into_iter().flatten().filter_map(|v| Gpr::from_type(ssa.value(v).ty()).ok().map(|g| g.size)).collect();
        let narrow = |z: Size| !sizes.is_empty() && sizes.iter().all(|s| *s == z);
        let a64 = !m.a32 && !m.a16 && (narrow(Size::D) || narrow(Size::W));
        Self { base, index, scale: m.scale, disp: m.disp, rip: m.rip, disp_len: m.disp_len, sib: m.sib, seg: m.seg, a32: m.a32 && gpr, a16: m.a16 && gpr, a64 }
    }
}

/// 内存操作数里除基址、变址寄存器以外的部分：op 的属性 `addr`（通用格式里是字典，缺省的项不写，
/// 全是缺省时整个不写）：`addr = {scale = 4, disp = 8}`、`addr = {rip, symbol = @foo, addend = 8}`、`addr = {disp_len = 4, sib}`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Addr {
    pub scale: u8,
    pub disp: Disp,
    pub rip: bool,
    pub disp_len: u8,
    pub sib: bool,
    /// 段超越前缀（0..5 依次 `es` `cs` `ss` `ds` `fs` `gs`）
    pub seg: Option<u8>,
    /// 32 位寻址
    pub a32: bool,
    /// 16 位寻址
    pub a16: bool,
    /// 64 位寻址（基址、变址的值不全是 64 位寄存器时才写）
    pub a64: bool,
}

impl Addr {
    /// 访存事实（读 `read`、写 `write`，宽 `bytes` 字节）：基址加常量位移、没有变址时是定长访问，偏移为位移；
    /// 有变址或位移是符号时算基址所指的整个对象；没有基址（绝对地址、rip 相对）或带段超越（`fs` / `gs` 的线程局部）时是内存里不特定的位置
    pub(super) fn accesses(&self, base: Option<ValueId>, index: Option<ValueId>, bytes: usize, read: bool, write: bool) -> Vec<crate::Access> {
        let one = |kind_write: bool| match base {
            Some(b) if self.seg.is_none() && !self.rip => {
                let (size, offset) = match (&self.disp, index) {
                    (Disp::Imm(d), None) => (crate::AccessSize::Fixed(Some(bytes as u64)), *d),
                    _ => (crate::AccessSize::Whole, 0),
                };
                let a = if kind_write { crate::Access::write(b, size) } else { crate::Access::read(b, size) };
                crate::Access { offset, ..a }
            }
            _ if kind_write => crate::Access::write_any(crate::AccessResource::Memory),
            _ => crate::Access::read_any(crate::AccessResource::Memory),
        };
        let mut v = Vec::new();
        if read {
            v.push(one(false));
        }
        if write {
            v.push(one(true));
        }
        v
    }
}

impl Default for Addr {
    fn default() -> Self {
        Self { scale: 1, disp: Disp::Imm(0), rip: false, disp_len: 0, sib: false, seg: None, a32: false, a16: false, a64: false }
    }
}

impl Mem {
    /// 由基址、变址的值与 [`Addr`] 拼成
    pub(super) fn of(base: Option<ValueId>, index: Option<ValueId>, a: &Addr) -> Self {
        Self { base, index, scale: a.scale, disp: a.disp.clone(), rip: a.rip, disp_len: a.disp_len, sib: a.sib, seg: a.seg, a32: a.a32, a16: a.a16, a64: a.a64 }
    }

    /// 除基址、变址以外的部分
    pub(super) fn addr(&self) -> Addr {
        Addr { scale: self.scale, disp: self.disp.clone(), rip: self.rip, disp_len: self.disp_len, sib: self.sib, seg: self.seg, a32: self.a32, a16: self.a16, a64: self.a64 }
    }
}

impl Addr {
    fn entries(&self) -> Vec<NamedAttr<'static>> {
        let mut a = Vec::new();
        if self.scale != 1 {
            a.push(int("scale", self.scale.into()));
        }
        match &self.disp {
            Disp::Imm(0) => {}
            Disp::Imm(v) => a.push(int("disp", *v)),
            Disp::Symbol(s) => a.extend(s.attrs()),
        }
        if self.rip {
            a.push(flag("rip"));
        }
        if self.disp_len != 0 {
            a.push(int("disp_len", self.disp_len.into()));
        }
        if self.sib {
            a.push(flag("sib"));
        }
        if let Some(s) = self.seg {
            a.push(int("seg", s.into()));
        }
        if self.a16 {
            a.push(flag("a16"));
        }
        if self.a32 {
            a.push(flag("a32"));
        }
        if self.a64 {
            a.push(flag("a64"));
        }
        a
    }

    fn from_entries(es: &[NamedAttr<'_>]) -> Result<Self, ()> {
        let mut a = Self::default();
        let num = |v: &Option<Attribute<'_>>| match v {
            Some(a @ Attribute::Int { .. }) => a.as_i64().ok_or(()),
            _ => Err(()),
        };
        let mut symbol: Option<super::symbol::Symbol> = None;
        let mut addend = 0;
        for e in es {
            match &*e.name {
                "scale" => a.scale = valid_scale(num(&e.value)?).ok_or(())?,
                "disp" => a.disp = Disp::Imm(num(&e.value)?),
                "addend" => addend = num(&e.value)?,
                "disp_len" => a.disp_len = u8::try_from(num(&e.value)?).map_err(|_| ())?,
                "seg" => a.seg = Some(u8::try_from(num(&e.value)?).map_err(|_| ())?),
                "rip" => a.rip = matches!(e.value, None | Some(Attribute::Unit | Attribute::Bool(true))),
                "a32" => a.a32 = matches!(e.value, None | Some(Attribute::Unit | Attribute::Bool(true))),
                "a16" => a.a16 = matches!(e.value, None | Some(Attribute::Unit | Attribute::Bool(true))),
                "a64" => a.a64 = matches!(e.value, None | Some(Attribute::Unit | Attribute::Bool(true))),
                "sib" => a.sib = matches!(e.value, None | Some(Attribute::Unit | Attribute::Bool(true))),
                "symbol" => match &e.value {
                    Some(Attribute::SymbolRef(s)) if s.len() == 1 => symbol = Some(super::symbol::Symbol { name: alloc::string::ToString::to_string(&*s[0]), addend: 0 }),
                    _ => return Err(()),
                },
                _ => return Err(()),
            }
        }
        if let Some(mut s) = symbol {
            s.addend = addend;
            a.disp = Disp::Symbol(s);
        } else if addend != 0 {
            return Err(());
        }
        Mem::of(None, None, &a).check().map_err(|_| ())?;
        Ok(a)
    }
}

impl PropValue for Addr {
    fn from_attr(_: &mlircontext::Interners, a: Option<&Attribute<'_>>, _: &Slot) -> Result<Self, ()> {
        match a {
            None => Ok(Self::default()),
            Some(Attribute::Dict(es)) => Self::from_entries(es),
            Some(_) => Err(()),
        }
    }

    fn to_attr(&self, _: &mlircontext::Interners, _: &Slot) -> Option<Attribute<'static>> {
        let es = self.entries();
        (!es.is_empty()).then_some(Attribute::Dict(es))
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        let at = p.pos();
        match p.attr()? {
            Attribute::Dict(es) => Self::from_entries(&es).or_else(|()| Err(ParseError::new(at, "x86 内存操作数属性不合法"))),
            _ => Err(ParseError::new(at, "应为字典")),
        }
    }

    fn print(&self, itn: &mlircontext::Interners, spec: &Slot) -> String {
        self.to_attr(itn, spec).map_or_else(|| String::from("{}"), |a| format!("{a}"))
    }

    fn present(&self, _: &mlircontext::Interners, _: &Slot) -> bool {
        *self != Self::default()
    }

    fn absent(_: &mlircontext::Interners, _: &Slot) -> Self {
        Self::default()
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        p.ws();
        p.peek() == Some(b'{')
    }
}

#[cfg(test)]
mod addr_tests {
    use super::*;

    #[test]
    fn dict_round_trip() {
        let spec = mlircontext::Slot::prop("addr");
        for a in [
            Addr::default(),
            Addr { scale: 4, disp: Disp::Imm(-8), ..Addr::default() },
            Addr { rip: true, disp: Disp::Symbol(crate::dialects::x86::symbol::Symbol { name: alloc::string::String::from("foo"), addend: 8 }), ..Addr::default() },
            Addr { disp_len: 4, sib: true, ..Addr::default() },
        ] {
            let itn = mlircontext::Interners::default();
            let attr = a.to_attr(&itn, &spec);
            assert_eq!(Addr::from_attr(&itn, attr.as_ref(), &spec), Ok(a));
        }
    }
}

impl MemPhys {
    /// 汇编：`[rcx + 4*rdx + 8]`、`[rip + foo+8]`、`[16]`
    pub(super) fn asm(&self) -> String {
        let reg = |n: u8| if self.a16 { Gpr::new(Size::W, n) } else if self.a32 { Gpr::new(Size::D, n) } else { Gpr::q(n) }.asm_name().unwrap_or("?");
        let mut parts: Vec<String> = Vec::new();
        if self.rip {
            parts.push(String::from(if self.a32 { "eip" } else { "rip" }));
        }
        if let Some(b) = self.base {
            parts.push(String::from(reg(b)));
        }
        if let Some(i) = self.index {
            let name = match vsib_width(self.vsib) {
                Some(w) => format!("{}{i}", w.prefix()),
                None => String::from(reg(i)),
            };
            parts.push(if self.scale == 1 { name } else { format!("{}*{name}", self.scale) });
        } else if self.sib && self.base.is_some_and(|b| b & 7 != 4 || self.scale != 1) {
            // 不需要 SIB 却带了（或带了倍数）：写成 riz / eiz
            let z = if self.a32 { "eiz" } else { "riz" };
            parts.push(if self.scale == 1 { String::from(z) } else { format!("{}*{z}", self.scale) });
        } else if self.sib && self.base.is_none() {
            // 没有寄存器却带 SIB：32 位模式的另一种写法，或 64 位模式的 32 位寻址（`67`）
            parts.push(format!("{}*eiz", self.scale));
        }
        let seg = self.seg.and_then(|s| SEGS.get(usize::from(s))).map_or(String::new(), |s| format!("{s}:"));
        let mut out = format!("{seg}[{}", parts.join(" + "));
        match &self.disp {
            Disp::Symbol(s) => out.push_str(&format!("{}{}", if parts.is_empty() { "" } else { " + " }, s.asm())),
            Disp::Imm(0) if !parts.is_empty() => {}
            Disp::Imm(v) if parts.is_empty() => out.push_str(&format!("{v}")),
            Disp::Imm(v) if *v < 0 => out.push_str(&format!(" - {}", v.unsigned_abs())),
            Disp::Imm(v) => out.push_str(&format!(" + {v}")),
        }
        out.push(']');
        out
    }
}

/// 指令前的伪前缀 `{disp8}` / `{disp32}`：位移的长度（1 / 4；没写为 0），交给 [`MemPhys::force_disp`]
pub(super) fn asm_disp_hint(p: &mut AsmCursor<'_>) -> u8 {
    if p.eat("{disp8}") {
        1
    } else if p.eat("{disp32}") {
        4
    } else {
        0
    }
}

/// VSIB 变址宽度的编码（[`MemPhys::vsib`]）
fn vsib_of(w: VecWidth) -> u8 {
    match w {
        VecWidth::X => 1,
        VecWidth::Y => 2,
        VecWidth::Z => 3,
    }
}

/// [`MemPhys::vsib`] 对应的变址宽度（0：不是 VSIB）
fn vsib_width(v: u8) -> Option<VecWidth> {
    match v {
        1 => Some(VecWidth::X),
        2 => Some(VecWidth::Y),
        3 => Some(VecWidth::Z),
        _ => None,
    }
}
