//! aarch64 各 op 共用的小工具：属性读写、寄存器取用、汇编读写的零件。不是 op。

use alloc::format;
use alloc::string::String;

use mlircontext::{Attribute, NamedAttr, Operation, Str, Type, ValueId};

use super::reg::{Gpr, R31};
use crate::{AsmCursor, ParseError, PrintError, SsaCfg};

/// 整数属性 `name`
pub(super) fn int_attr(op: &Operation<'_>, name: &str) -> Result<i64, ()> {
    match op.attr(name).and_then(|a| a.value.as_ref()) {
        Some(Attribute::Int { lit, .. }) => lit.parse().map_err(|_| ()),
        _ => Err(()),
    }
}

/// 开关属性 `name`：有（单元值或 `true`）为真，没有为假
pub(super) fn flag_attr(op: &Operation<'_>, name: &str) -> Result<bool, ()> {
    match op.attr(name).map(|a| a.value.as_ref()) {
        None | Some(Some(Attribute::Bool(false))) => Ok(false),
        Some(None | Some(Attribute::Unit | Attribute::Bool(true))) => Ok(true),
        Some(Some(_)) => Err(()),
    }
}

/// 整数属性
pub(super) fn int<'a>(name: &'static str, v: i64) -> NamedAttr<'a> {
    NamedAttr { name: Str::from(name), value: Some(Attribute::Int { lit: Str::from(format!("{v}")), ty: None }) }
}

/// 开关属性（只在为真时写）
pub(super) fn flag<'a>(name: &'static str) -> NamedAttr<'a> {
    NamedAttr { name: Str::from(name), value: None }
}

/// 值 `v` 的通用寄存器（取自它的类型）
pub(super) fn gpr_of(ssa: &SsaCfg<'_>, v: ValueId, op: &str) -> Result<Gpr, PrintError> {
    Gpr::try_from(ssa.value_type(v) as &Type<'_>).map_err(|()| PrintError::new(format!("{op}: 操作数不是通用寄存器")))
}

/// 物理编号；虚拟寄存器报错
pub(super) fn phys(g: Gpr, op: &str) -> Result<u32, PrintError> {
    g.num.map(u32::from).ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
}

/// 汇编名；虚拟寄存器报错
pub(super) fn name(g: Gpr, r31: R31, op: &str) -> Result<String, PrintError> {
    g.asm_name(r31).ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
}

/// 位宽须一致
pub(super) fn same_width(a: Gpr, b: Gpr, op: &str) -> Result<(), PrintError> {
    if a.wide == b.wide { Ok(()) } else { Err(PrintError::new(format!("{op}: 寄存器位宽不一致"))) }
}

/// 汇编里读一个通用寄存器名
pub(super) fn asm_gpr(p: &mut AsmCursor<'_>, r31: R31) -> Result<Gpr, ParseError> {
    let w = p.word()?;
    Gpr::from_asm(w, r31).map_or_else(|| p.err(format!("寄存器 `{w}` 无效")), Ok)
}

/// 汇编里读 `, lsl #0|12`（没有则为不移位）
pub(super) fn asm_lsl12(p: &mut AsmCursor<'_>) -> Result<bool, ParseError> {
    if !p.eat(",") {
        return Ok(false);
    }
    p.expect("lsl")?;
    match p.imm()? {
        0 => Ok(false),
        12 => Ok(true),
        _ => p.err("移位只能是 lsl #0 或 lsl #12"),
    }
}
