//! SYS / SYSL / SYSP 的共用部分：14 位操作编号 `sysop`（op1:CRn:CRm:op2）的读写、别名查表。不是 op。
//!
//! 别名（`at`、`dc`、`ic`、`tlbi`、`plbi`、`gic`、`gsb`、`cfp`/`dvp`/`cosp`/`cpp`；SYSL 的 `gicr`；SYSP 的 `tlbip`）的表见 `sysop_table.rs`（取自 LLVM），
//! 按 CRn / CRm 选表的规则同 llvm-mc 的 `printSysAlias`。扩展特性不区分：表里有的都认、都按别名打印。

use alloc::format;
use alloc::string::String;

use super::sysop_table::{AT, DC, GIC, GICR, GSB, IC, PLBI, REG_NONE, REG_OPTIONAL, REG_REQUIRED, TLBI, TLBIP};
use crate::{AsmCursor, ParseError};

/// `cfp`/`dvp`/`cosp`/`cpp rctx`：op1 = 3、CRn = 7、CRm = 3，op2 依次为 4..7
const PRCTX: [(&str, u16); 4] = [("cfp", 4), ("dvp", 5), ("cosp", 6), ("cpp", 7)];
const PRCTX_BASE: u16 = 3 << 11 | 7 << 7 | 3 << 3;

/// 一个 14 位操作编号的四段
pub(super) const fn split(e: u16) -> (u16, u16, u16, u16) {
    (e >> 11 & 7, e >> 7 & 15, e >> 3 & 15, e & 7)
}

/// `#op1, Cn, Cm, #op2`
pub(super) fn parse_generic(p: &mut AsmCursor<'_>) -> Result<u16, ParseError> {
    let op1 = p.imm()?;
    p.expect(",")?;
    let cn = parse_cr(p)?;
    p.expect(",")?;
    let cm = parse_cr(p)?;
    p.expect(",")?;
    let op2 = p.imm()?;
    if !(0..8).contains(&op1) || !(0..8).contains(&op2) {
        return p.err("op1 / op2 须在 0..8");
    }
    Ok((op1 as u16) << 11 | cn << 7 | cm << 3 | op2 as u16)
}

/// `c0`..`c15`
fn parse_cr(p: &mut AsmCursor<'_>) -> Result<u16, ParseError> {
    let w = p.word()?;
    match w.strip_prefix(['c', 'C']).and_then(|n| n.parse::<u16>().ok()) {
        Some(n) if n < 16 => Ok(n),
        _ => p.err(format!("`{w}` 不是 c0..c15")),
    }
}

/// `#op1, cN, cM, #op2`
pub(super) fn print_generic(e: u16) -> String {
    let (op1, cn, cm, op2) = split(e);
    format!("#{op1}, c{cn}, c{cm}, #{op2}")
}

/// SYS 别名助记符对应的表
fn table(m: &str) -> Option<&'static [(&'static str, u16, u8)]> {
    Some(match m {
        "at" => &AT,
        "dc" => &DC,
        "ic" => &IC,
        "tlbi" => &TLBI,
        "plbi" => &PLBI,
        "gic" => &GIC,
        "gsb" => &GSB,
        _ => return None,
    })
}

/// SYS 的别名助记符
pub(super) const SYS_ALIASES: [&str; 11] = ["at", "dc", "ic", "tlbi", "plbi", "gic", "gsb", "cfp", "dvp", "cosp", "cpp"];

/// 读 SYS 别名的操作名（助记符 `m` 已读）：（编号，寄存器用法）
pub(super) fn parse_sys_alias(m: &str, p: &mut AsmCursor<'_>) -> Result<(u16, u8), ParseError> {
    let w = p.word()?;
    if let Some(&(_, op2)) = PRCTX.iter().find(|(n, _)| *n == m) {
        if !w.eq_ignore_ascii_case("rctx") {
            return p.err(format!("{m} 只接受 rctx"));
        }
        return Ok((PRCTX_BASE | op2, REG_REQUIRED));
    }
    let t = table(m).ok_or_else(|| ParseError::new(p.pos(), format!("不是 SYS 别名 `{m}`")))?;
    match t.iter().find(|(n, _, _)| n.eq_ignore_ascii_case(w)) {
        Some(&(_, e, r)) => Ok((e, r)),
        None => p.err(format!("{m} 没有操作 `{w}`")),
    }
}

/// SYS 编号的别名（同 llvm-mc `printSysAlias`）：（助记符，操作名，寄存器用法）
pub(super) fn sys_alias(e: u16) -> Option<(&'static str, &'static str, u8)> {
    let (op1, cn, cm, op2) = split(e);
    let find = |t: &'static [(&'static str, u16, u8)]| t.iter().find(|x| x.1 == e).map(|&(n, _, r)| (n, r));
    let named = |m: &'static str, t| find(t).map(|(n, r)| (m, n, r));
    match cn {
        7 => match cm {
            1 if op1 == 0 => named("ic", &IC),
            1 | 3 if op1 == 3 && cm == 3 && op2 >= 4 => PRCTX.iter().find(|x| x.1 == op2).map(|&(m, _)| (m, "rctx", REG_REQUIRED)),
            5 => named("ic", &IC),
            4 | 6 | 10..=14 => named("dc", &DC),
            8 | 9 => named("at", &AT),
            15 => named("at", &AT).or_else(|| named("dc", &DC)),
            _ => None,
        },
        8 | 9 => named("tlbi", &TLBI),
        12 if cm != 0 => named("gic", &GIC),
        12 => named("gsb", &GSB),
        10 => named("plbi", &PLBI),
        _ => None,
    }
}

/// SYSL 别名 `gicr` 的操作名
pub(super) fn parse_gicr(p: &mut AsmCursor<'_>) -> Result<u16, ParseError> {
    let w = p.word()?;
    match GICR.iter().find(|(n, _, _)| n.eq_ignore_ascii_case(w)) {
        Some(&(_, e, _)) => Ok(e),
        None => p.err(format!("gicr 没有操作 `{w}`")),
    }
}

/// SYSL 编号的别名操作名（`gicr`）
pub(super) fn gicr_name(e: u16) -> Option<&'static str> {
    let (_, cn, cm, _) = split(e);
    if cn != 12 || cm != 3 {
        return None;
    }
    GICR.iter().find(|x| x.1 == e).map(|x| x.0)
}

/// 寄存器用法是否允许带 / 不带寄存器
pub(super) const fn reg_ok(reg_use: u8, has: bool) -> bool {
    match reg_use {
        REG_NONE => !has,
        REG_OPTIONAL => true,
        _ => has,
    }
}

/// SYSP 别名 `tlbip` 的操作名
pub(super) fn parse_tlbip(p: &mut AsmCursor<'_>) -> Result<u16, ParseError> {
    let w = p.word()?;
    match TLBIP.iter().find(|(n, _, _)| n.eq_ignore_ascii_case(w)) {
        Some(&(_, e, _)) => Ok(e),
        None => p.err(format!("tlbip 没有操作 `{w}`")),
    }
}

/// SYSP 编号的别名操作名（`tlbip`，CRn 为 8 / 9）
pub(super) fn tlbip_name(e: u16) -> Option<&'static str> {
    let (_, cn, _, _) = split(e);
    if cn != 8 && cn != 9 {
        return None;
    }
    TLBIP.iter().find(|x| x.1 == e).map(|x| x.0)
}
