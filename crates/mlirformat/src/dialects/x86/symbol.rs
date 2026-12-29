//! 符号引用（SPEC 6.9）：[`Symbol`]（名字 + addend）与调用目标 [`PcRel`]（符号或已知偏移），
//! 以及它们在汇编、属性里的读写。不是 op。
//!
//! - 汇编：`foo`、`foo+16`、`foo-8`；已知偏移就是数。
//! - 属性项：`symbol = @foo`、`addend = 16`（为 0 时省略）；调用目标是字典 `{symbol = @foo}` / `{offset = 16}`。

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlircontext::{Attribute, NamedAttr, Str};

use super::common::{asm_int, int};
use crate::{AsmCursor, Cursor, ParseError, PropValue};
use mlircontext::Slot;

/// 符号 + addend
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Symbol {
    /// 符号名（不带 `@`）
    pub name: String,
    pub addend: i64,
}

impl Symbol {
    /// 汇编写法：`foo`、`foo+16`、`foo-8`
    pub(super) fn asm(&self) -> String {
        match self.addend {
            0 => self.asm_name(),
            a => format!("{}{a:+}", self.asm_name()),
        }
    }

    pub(super) fn attrs<'a>(&self) -> Vec<NamedAttr<'a>> {
        let mut a = alloc::vec![NamedAttr { name: Str::from("symbol"), value: Some(Attribute::SymbolRef(alloc::vec![Str::from(self.name.clone())])) }];
        if self.addend != 0 {
            a.push(int("addend", self.addend));
        }
        a
    }

    /// 汇编里的名字：与寄存器同名、或不是普通标识符时加引号（`"al"`）
    fn asm_name(&self) -> String {
        let plain = self.name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.') && !self.name.is_empty();
        let reg = super::reg::Gpr::from_asm(&self.name.to_ascii_lowercase()).is_some();
        if plain && !reg { self.name.clone() } else { format!("\"{}\"", self.name) }
    }

    /// 读汇编 `foo`、`foo+16`、`foo-8`；名字可加引号（`"al"`）
    pub(super) fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let name = match p.quoted() {
            Some(q) => q.to_string(),
            None => p.ident()?.to_string(),
        };
        if name.starts_with(|c: char| c.is_ascii_digit()) {
            return p.err("符号名不能以数字开头");
        }
        let addend = if p.eat("+") {
            asm_int(p)?
        } else if p.eat("-") {
            -asm_int(p)?
        } else {
            0
        };
        Ok(Self { name, addend })
    }

}

/// PC 相对的目标（`call`）：符号（经 fixup 由 mlirtarget 回填），或已知的字节偏移（反汇编得到，直接编码）
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PcRel {
    Symbol(Symbol),
    Offset(i64),
}

impl Default for PcRel {
    fn default() -> Self {
        Self::Offset(0)
    }
}

impl PcRel {
    pub(super) fn attrs<'a>(&self) -> Vec<NamedAttr<'a>> {
        match self {
            Self::Symbol(s) => s.attrs(),
            Self::Offset(o) => alloc::vec![int("offset", *o)],
        }
    }

    /// 汇编：`foo+16` 或数
    pub(super) fn asm(&self) -> String {
        match self {
            Self::Symbol(s) => s.asm(),
            Self::Offset(o) => format!("{o}"),
        }
    }

    pub(super) fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        p.ws();
        let save = p.pos();
        if p.eat("-") || p.word().is_ok_and(|w| w.starts_with(|c: char| c.is_ascii_digit())) {
            p.reset(save);
            Ok(Self::Offset(asm_int(p)?))
        } else {
            p.reset(save);
            Symbol::asm_parse(p).map(Self::Symbol)
        }
    }
}

/// 调用目标作属性 `target`（通用格式里是字典）：`target = {symbol = @foo, addend = 8}` 或 `target = {offset = 16}`
impl PropValue for PcRel {
    fn from_attr(_: &mlircontext::Interners, a: Option<&Attribute<'_>>, _: &Slot) -> Result<Self, ()> {
        let Some(Attribute::Dict(es)) = a else { return Err(()) };
        let get = |n: &str| es.iter().find(|e| &*e.name == n).and_then(|e| e.value.as_ref());
        let num = |a: Option<&Attribute<'_>>| match a {
            None => Ok(0),
            Some(a @ Attribute::Int { .. }) => a.as_i64().ok_or(()),
            Some(_) => Err(()),
        };
        if es.iter().any(|e| !matches!(&*e.name, "symbol" | "addend" | "offset")) {
            return Err(());
        }
        match (get("symbol"), get("offset")) {
            (Some(Attribute::SymbolRef(s)), None) if s.len() == 1 => Ok(Self::Symbol(Symbol { name: s[0].to_string(), addend: num(get("addend"))? })),
            (None, Some(o)) if get("addend").is_none() => Ok(Self::Offset(num(Some(o))?)),
            _ => Err(()),
        }
    }

    fn to_attr(&self, _: &mlircontext::Interners, _: &Slot) -> Option<Attribute<'static>> {
        Some(Attribute::Dict(self.attrs()))
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError> {
        let at = p.pos();
        let a = p.attr()?;
        Self::from_attr(p.interners(), Some(&a), spec).or_else(|()| Err(ParseError::new(at, "调用目标应为 {symbol = @f[, addend = n]} 或 {offset = n}")))
    }

    fn print(&self, itn: &mlircontext::Interners, spec: &Slot) -> String {
        self.to_attr(itn, spec).map(|a| format!("{a}")).unwrap_or_default()
    }

    fn present(&self, _: &mlircontext::Interners, _: &Slot) -> bool {
        true
    }

    fn absent(_: &mlircontext::Interners, _: &Slot) -> Self {
        Self::default()
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        p.ws();
        p.peek() == Some(b'{')
    }
}
