//! 内存操作数 `[base + scale*index + disp]`（64 位寻址）：[`Mem`]。不是 op。
//!
//! - 基址、变址是两个可有可无的 operand 分组（各 0 或 1 个值，按 64 位读）；位移是数或符号（[`Disp`]）；
//!   `rip` 相对时没有基址、变址，符号位移经 fixup `rel32`（否则 `abs32s`）。
//! - 只是编码不同的写法（位移用 1 还是 4 字节、多余的 SIB）合在同一个操作数里，用 `disp_len` / `sib` 记下，
//!   机器码逐字节读回；汇编读入总是取最短编码（同 llvm-mc）。
//! - 汇编（Intel）：`[rcx + 4*rdx + 8]`、`[rip + foo+8]`、`[rsp]`、`[16]`；宽度关键字（`qword ptr`）由 op 打印。
//! - IR 文字：`[%b + %i * 4 + 8]`、`[rip + @foo+8]`、`[16]`；强制编码写在末尾：`[%b + 8, disp_len 4, sib]`。
//! - 属性：`scale`（有变址时）、`disp`（非 0 时）或 `symbol`/`addend`、`rip`、`disp_len`、`sib`。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, NamedAttr, Operation, Str, ValueId};

use super::common::{asm_gpr, asm_int, flag, flag_attr, gpr_of, int, opt_int_attr, phys};
use super::enc::MemPhys;
use super::reg::{Gpr, Size};
use super::symbol::Symbol;
use crate::{AsmCursor, Cursor, McCursor, ParseError, PrintError, PropSpec, PropValue, Printer, SsaCfg};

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
}

impl Default for Mem {
    fn default() -> Self {
        Self { base: None, index: None, scale: 1, disp: Disp::Imm(0), rip: false, disp_len: 0, sib: false }
    }
}

fn valid_scale(s: i64) -> Option<u8> {
    matches!(s, 1 | 2 | 4 | 8).then_some(s as u8)
}

impl Mem {
    /// 用到的值：基址、变址（依次，没有的跳过）
    pub(super) fn values(&self) -> Vec<ValueId> {
        self.base.into_iter().chain(self.index).collect()
    }

    /// 作为两个 operand 分组：基址、变址
    pub(super) fn groups(&self) -> [Option<ValueId>; 2] {
        [self.base, self.index]
    }

    pub(super) fn attrs<'a>(&self) -> Vec<NamedAttr<'a>> {
        let mut a = Vec::new();
        if self.index.is_some() {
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
        a
    }

    /// 从 op 取回：第 `group`、`group + 1` 个 operand 分组是基址、变址
    pub(super) fn from_op(op: &Operation<'_>, group: usize) -> Result<Self, ()> {
        let one = |g: usize| match op.operand_group(g) {
            [] => Ok(None),
            [v] => Ok(Some(*v)),
            _ => Err(()),
        };
        let (base, index) = (one(group)?, one(group + 1)?);
        let scale = if index.is_some() { valid_scale(super::common::int_attr(op, "scale")?).ok_or(())? } else { 1 };
        let disp = match Symbol::from_attrs(op)? {
            Some(s) => Disp::Symbol(s),
            None => Disp::Imm(opt_int_attr(op, "disp")?),
        };
        let disp_len = u8::try_from(opt_int_attr(op, "disp_len")?).map_err(|_| ())?;
        let m = Self { base, index, scale, disp, rip: flag_attr(op, "rip")?, disp_len, sib: flag_attr(op, "sib")? };
        m.check().map_err(|_| ())?;
        Ok(m)
    }

    /// 字段之间是否自洽
    fn check(&self) -> Result<(), &'static str> {
        if self.rip && (self.base.is_some() || self.index.is_some()) {
            return Err("rip 相对时不能有基址、变址");
        }
        if let Disp::Imm(v) = self.disp
            && i32::try_from(v).is_err()
        {
            return Err("位移超出 32 位");
        }
        if !matches!(self.disp_len, 0 | 1 | 4) {
            return Err("disp_len 只能是 0 / 1 / 4");
        }
        Ok(())
    }

    /// 汇编里读 `[..]`（宽度关键字由 op 读）
    pub(super) fn asm_parse<'a>(ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.expect("[")?;
        let mut m = Self::default();
        let (mut base, mut index): (Option<Gpr>, Option<Gpr>) = (None, None);
        let mut disp: i64 = 0;
        let mut first = true;
        loop {
            let neg = if first || p.eat("+") {
                false
            } else if p.eat("-") {
                true
            } else {
                break;
            };
            first = false;
            p.ws();
            let save = p.pos();
            let w = p.word()?;
            if w == "rip" && !neg {
                m.rip = true;
            } else if let Some(r) = Gpr::from_asm(w) {
                if neg || r.size != Size::Q {
                    return p.err("基址 / 变址须是 64 位寄存器");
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
                } else if index.is_none() {
                    index = Some(r);
                } else {
                    return p.err("寄存器太多");
                }
            } else if w.starts_with(|c: char| c.is_ascii_digit()) {
                p.reset(save);
                let v = asm_int(p)?;
                if !neg && p.eat("*") {
                    let r = asm_gpr(p)?;
                    if index.is_some() || r.size != Size::Q {
                        return p.err("变址重复或不是 64 位寄存器");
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
        if let Some(b) = base {
            m.base = Some(p.read_reg(ssa, b.unit(), b.into()));
        }
        if let Some(i) = index {
            if i.num == Some(super::reg::RSP) {
                return p.err("rsp 不能作变址");
            }
            m.index = Some(p.read_reg(ssa, i.unit(), i.into()));
        }
        Ok(m)
    }

    /// 汇编：`[rcx + 4*rdx + 8]`
    pub(super) fn asm_print(&self, ssa: &SsaCfg<'_>, op: &str) -> Result<String, PrintError> {
        let mut parts: Vec<String> = Vec::new();
        if self.rip {
            parts.push(String::from("rip"));
        }
        if let Some(b) = self.base {
            parts.push(String::from(super::common::name(gpr_of(ssa, b, op)?.with(Size::Q), op)?));
        }
        if let Some(i) = self.index {
            let r = super::common::name(gpr_of(ssa, i, op)?.with(Size::Q), op)?;
            parts.push(if self.scale == 1 { String::from(r) } else { format!("{}*{r}", self.scale) });
        }
        let mut out = format!("[{}", parts.join(" + "));
        match &self.disp {
            Disp::Symbol(s) => out.push_str(&format!("{}{}", if parts.is_empty() { "" } else { " + " }, s.asm())),
            Disp::Imm(0) if !parts.is_empty() => {}
            Disp::Imm(v) if parts.is_empty() => out.push_str(&format!("{v}")),
            Disp::Imm(v) if *v < 0 => out.push_str(&format!(" - {}", v.unsigned_abs())),
            Disp::Imm(v) => out.push_str(&format!(" + {v}")),
        }
        out.push(']');
        Ok(out)
    }

    /// IR 文字：`[%b + %i * 4 + 8]`
    pub(super) fn ir(&self, p: &Printer<'_>) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.rip {
            parts.push(String::from("rip"));
        }
        if let Some(b) = self.base {
            parts.push(p.value(b));
        }
        if let Some(i) = self.index {
            parts.push(format!("{} * {}", p.value(i), self.scale));
        }
        let mut out = format!("[{}", parts.join(" + "));
        match &self.disp {
            Disp::Symbol(s) => out.push_str(&format!("{}{}", if parts.is_empty() { "" } else { " + " }, s.ir())),
            Disp::Imm(0) if !parts.is_empty() => {}
            Disp::Imm(v) if parts.is_empty() => out.push_str(&format!("{v}")),
            Disp::Imm(v) if *v < 0 => out.push_str(&format!(" - {}", v.unsigned_abs())),
            Disp::Imm(v) => out.push_str(&format!(" + {v}")),
        }
        if self.disp_len != 0 {
            out.push_str(&format!(", disp_len {}", self.disp_len));
        }
        if self.sib {
            out.push_str(", sib");
        }
        out.push(']');
        out
    }

    /// 读 IR 文字 `[..]`
    pub(super) fn ir_parse<'a>(ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        p.expect("[")?;
        let mut m = Self::default();
        let mut first = true;
        loop {
            let neg = if first || p.eat("+") {
                false
            } else if p.eat("-") {
                true
            } else {
                break;
            };
            first = false;
            if !neg && p.eat_kw("rip") {
                m.rip = true;
            } else if !neg && p.at(b'%') {
                let v = p.value(ssa)?;
                if p.eat("*") {
                    let s = p.number::<i64>()?;
                    let Some(s) = valid_scale(s) else { return p.err("倍数只能是 1 / 2 / 4 / 8") };
                    if m.index.is_some() {
                        return p.err("变址重复");
                    }
                    (m.index, m.scale) = (Some(v), s);
                } else if m.base.is_none() {
                    m.base = Some(v);
                } else {
                    return p.err("基址重复（变址要写 `* 倍数`）");
                }
            } else if !neg && p.at(b'@') {
                m.disp = Disp::Symbol(Symbol::ir_parse(p)?);
            } else {
                let v = p.number::<i64>()?;
                m.disp = Disp::Imm(if neg { -v } else { v });
            }
        }
        while p.eat(",") {
            if p.eat_kw("disp_len") {
                m.disp_len = p.number::<u8>()?;
            } else if p.eat_kw("sib") {
                m.sib = true;
            } else {
                return p.err("应为 disp_len / sib");
            }
        }
        p.expect("]")?;
        if let Err(e) = m.check() {
            return p.err(e);
        }
        Ok(m)
    }

    /// 编码用：基址、变址换成物理编号
    pub(super) fn phys(&self, ssa: &SsaCfg<'_>, op: &str) -> Result<MemPhys, PrintError> {
        let reg = |v: Option<ValueId>| -> Result<Option<u8>, PrintError> { v.map(|v| gpr_of(ssa, v, op).and_then(|g| phys(g, op))).transpose() };
        let index = reg(self.index)?;
        if index == Some(super::reg::RSP) {
            return Err(PrintError::new(format!("{op}: rsp 不能作变址")));
        }
        Ok(MemPhys {
            base: reg(self.base)?,
            index,
            scale: self.scale,
            disp: self.disp.clone(),
            rip: self.rip,
            disp_len: self.disp_len,
            sib: self.sib,
        })
    }

    /// 机器码读回：按物理编号读出基址、变址的当前值
    pub(super) fn read<'a>(ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>, m: MemPhys) -> Self {
        let mut reg = |n: Option<u8>| {
            n.map(|n| {
                let g = Gpr::q(n);
                p.read_reg(ssa, g.unit(), g.into())
            })
        };
        let base = reg(m.base);
        let index = reg(m.index);
        Self { base, index, scale: m.scale, disp: m.disp, rip: m.rip, disp_len: m.disp_len, sib: m.sib }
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
}

impl Default for Addr {
    fn default() -> Self {
        Self { scale: 1, disp: Disp::Imm(0), rip: false, disp_len: 0, sib: false }
    }
}

impl Mem {
    /// 由基址、变址的值与 [`Addr`] 拼成
    pub(super) fn of(base: Option<ValueId>, index: Option<ValueId>, a: &Addr) -> Self {
        Self { base, index, scale: a.scale, disp: a.disp.clone(), rip: a.rip, disp_len: a.disp_len, sib: a.sib }
    }

    /// 除基址、变址以外的部分
    pub(super) fn addr(&self) -> Addr {
        Addr { scale: self.scale, disp: self.disp.clone(), rip: self.rip, disp_len: self.disp_len, sib: self.sib }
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
        a
    }

    fn from_entries(es: &[NamedAttr<'_>]) -> Result<Self, ()> {
        let mut a = Self::default();
        let num = |v: &Option<Attribute<'_>>| match v {
            Some(Attribute::Int { lit, .. }) => lit.trim().parse::<i64>().map_err(|_| ()),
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
                "rip" => a.rip = matches!(e.value, None | Some(Attribute::Unit | Attribute::Bool(true))),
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
    fn from_attr(a: Option<&Attribute<'_>>, _: &PropSpec) -> Result<Self, ()> {
        match a {
            None => Ok(Self::default()),
            Some(Attribute::Dict(es)) => Self::from_entries(es),
            Some(_) => Err(()),
        }
    }

    fn to_attr(&self, _: &PropSpec) -> Option<Attribute<'static>> {
        let es = self.entries();
        (!es.is_empty()).then_some(Attribute::Dict(es))
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &PropSpec) -> Result<Self, ParseError> {
        let at = p.pos();
        match p.attr()? {
            Attribute::Dict(es) => Self::from_entries(&es).or_else(|()| Err(ParseError::new(at, "x86 内存操作数属性不合法"))),
            _ => Err(ParseError::new(at, "应为字典")),
        }
    }

    fn print(&self, spec: &PropSpec) -> String {
        self.to_attr(spec).map_or_else(|| String::from("{}"), |a| format!("{a}"))
    }

    fn present(&self, _: &PropSpec) -> bool {
        *self != Self::default()
    }

    fn absent(_: &PropSpec) -> Self {
        Self::default()
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &PropSpec) -> bool {
        p.ws();
        p.peek() == Some(b'{')
    }
}

#[cfg(test)]
mod addr_tests {
    use super::*;

    #[test]
    fn dict_round_trip() {
        let spec = PropSpec { name: "addr", dialect: None, default: None, default_body: None, int: None, symbol: false, bare: false, dense: None };
        for a in [
            Addr::default(),
            Addr { scale: 4, disp: Disp::Imm(-8), ..Addr::default() },
            Addr { rip: true, disp: Disp::Symbol(super::super::symbol::Symbol { name: alloc::string::String::from("foo"), addend: 8 }), ..Addr::default() },
            Addr { disp_len: 4, sib: true, ..Addr::default() },
        ] {
            let attr = a.to_attr(&spec);
            assert_eq!(Addr::from_attr(attr.as_ref(), &spec), Ok(a));
        }
    }
}
