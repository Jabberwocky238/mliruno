//! x86 各 op 共用的小工具：属性读写、寄存器取用、汇编读写的零件、统一 IR 文字形式。不是 op。
//!
//! IR 文字统一形式：` %a, [%b + %i * 4 + 8], %c [k = v, ..] : ta, tb, ti, tc -> tr, ..`——
//! operand 之间可夹一个内存操作数（方括号里的值也计入类型表），属性在方括号 `[k = v]` 里。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, NamedAttr, Operation, Str, Type, ValueId};

use super::mem::Mem;
use super::reg::{Eflags, Gpr, Size};
use crate::{AsmCursor, Cursor, ParseError, PrintError, Printer, SsaCfg};

/// 整数属性 `name`
pub(super) fn int_attr(op: &Operation<'_>, name: &str) -> Result<i64, ()> {
    match op.attr(name).and_then(|a| a.value.as_ref()) {
        Some(Attribute::Int { lit, .. }) => lit.parse().map_err(|_| ()),
        _ => Err(()),
    }
}

/// 可省略的整数属性（没有为 0）
pub(super) fn opt_int_attr(op: &Operation<'_>, name: &str) -> Result<i64, ()> {
    if op.attr(name).is_some() { int_attr(op, name) } else { Ok(0) }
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
    NamedAttr {
        name: Str::from(name),
        value: Some(Attribute::Int {
            lit: Str::from(format!("{v}")),
            ty: None,
        }),
    }
}

/// 开关属性（只在为真时写）
pub(super) fn flag<'a>(name: &'static str) -> NamedAttr<'a> {
    NamedAttr { name: Str::from(name), value: None }
}

/// 值 `v` 的通用寄存器（取自它的类型）
pub(super) fn gpr_of(ssa: &SsaCfg<'_>, v: ValueId, op: &str) -> Result<Gpr, PrintError> {
    Gpr::try_from(ssa.value_type(v) as &Type<'_>).map_err(|()| PrintError::new(format!("{op}: 操作数不是通用寄存器")))
}

/// 按 `size` 读值 `v` 的通用寄存器：编号取自值的类型，读的位宽由 op 决定
pub(super) fn gpr_read(ssa: &SsaCfg<'_>, v: ValueId, size: Size, op: &str) -> Result<Gpr, PrintError> {
    gpr_of(ssa, v, op).map(|g| g.with(size))
}

/// 值 `v` 须是条件标志
pub(super) fn check_flags(ssa: &SsaCfg<'_>, v: ValueId, op: &str) -> Result<(), PrintError> {
    Eflags::try_from(ssa.value_type(v) as &Type<'_>).map(|_| ()).map_err(|()| PrintError::new(format!("{op}: 操作数不是 !x86.eflags")))
}

/// 物理编号；虚拟寄存器报错
pub(super) fn phys(g: Gpr, op: &str) -> Result<u8, PrintError> {
    g.num.ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
}

/// 汇编名；虚拟寄存器报错
pub(super) fn name(g: Gpr, op: &str) -> Result<&'static str, PrintError> {
    g.asm_name().ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
}

/// 汇编里读一个通用寄存器名
pub(super) fn asm_gpr(p: &mut AsmCursor<'_>) -> Result<Gpr, ParseError> {
    let w = p.word()?;
    Gpr::from_asm(w).map_or_else(|| p.err(format!("寄存器 `{w}` 无效")), Ok)
}

/// 汇编里下一个是不是寄存器名（不前进）
pub(super) fn at_gpr(p: &mut AsmCursor<'_>) -> bool {
    let save = p.pos();
    let yes = p.word().is_ok_and(|w| Gpr::from_asm(w).is_some());
    p.reset(save);
    yes
}

/// 汇编里的整数（Intel 语法不带 `#`）：十进制或 `0x` 十六进制，可带负号
pub(super) fn asm_int(p: &mut AsmCursor<'_>) -> Result<i64, ParseError> {
    let neg = p.eat("-");
    let w = p.word()?;
    let v = match w.strip_prefix("0x").or_else(|| w.strip_prefix("0X")) {
        Some(h) => u64::from_str_radix(h, 16).map(|v| v as i64),
        None => w.parse::<u64>().map(|v| v as i64),
    };
    let v = v.or_else(|_| p.err(format!("整数 `{w}` 无效")))?;
    Ok(if neg { v.wrapping_neg() } else { v })
}

/// 汇编里读一个 `size` 位宽的立即数：有符号或无符号写法都接受，返回按位宽符号扩展的值
pub(super) fn asm_imm(p: &mut AsmCursor<'_>, size: Size) -> Result<i64, ParseError> {
    let v = asm_int(p)?;
    let ok = match size {
        Size::Q => true,
        s => {
            let half = 1i64 << (s.bits() - 1);
            (-half..half << 1).contains(&v)
        }
    };
    if !ok {
        return p.err(format!("立即数超出 {} 位", size.bits()));
    }
    Ok(size.signed(v))
}

/// 汇编里读内存宽度关键字 `qword ptr` …
pub(super) fn asm_ptr(p: &mut AsmCursor<'_>) -> Result<Size, ParseError> {
    let w = p.word()?;
    let size = match w {
        "byte" => Size::B,
        "word" => Size::W,
        "dword" => Size::D,
        "qword" => Size::Q,
        _ => return p.err(format!("应为 byte / word / dword / qword ptr，得到 `{w}`")),
    };
    p.expect("ptr")?;
    Ok(size)
}

/// IR 文字里的一项 operand
#[derive(Debug, Clone, Copy)]
pub(super) enum Item<'m> {
    Value(ValueId),
    Mem(&'m Mem),
}

/// 统一形式打印（见模块文档）
pub(super) fn ir_print(ssa: &SsaCfg<'_>, p: &Printer<'_>, items: &[Item<'_>], attrs: &[(&str, i64)], results: &[Type<'_>]) -> String {
    let mut out = String::new();
    let mut values = Vec::new();
    for (i, it) in items.iter().enumerate() {
        out.push_str(if i == 0 { " " } else { ", " });
        match it {
            Item::Value(v) => {
                out.push_str(&p.value(*v));
                values.push(*v);
            }
            Item::Mem(m) => {
                out.push_str(&m.ir(p));
                values.extend(m.values());
            }
        }
    }
    if !attrs.is_empty() {
        out.push_str(" [");
        for (i, (k, v)) in attrs.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(&format!("{k} = {v}"));
        }
        out.push(']');
    }
    out.push_str(" :");
    for (i, v) in values.iter().enumerate() {
        out.push_str(if i == 0 { " " } else { ", " });
        out.push_str(&format!("{}", ssa.value_type(*v)));
    }
    out.push_str(" ->");
    if results.is_empty() {
        out.push_str(" ()");
    }
    for (i, t) in results.iter().enumerate() {
        out.push_str(if i == 0 { " " } else { ", " });
        out.push_str(&format!("{t}"));
    }
    out
}

/// IR 文字里期待的一项
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Slot {
    Value,
    Mem,
    /// 可有可无的值（如 8 / 16 位写的旧值）：在第一项时看有没有值，否则看有没有逗号
    OptValue,
}

/// [`ir_parse`] 读出的各部分：`values` 依次是各 `Value` / `OptValue` 项，`attrs` 与给定的名字一一对应
pub(super) struct IrParts<'a> {
    pub(super) values: Vec<Option<ValueId>>,
    pub(super) mem: Option<Mem>,
    pub(super) attrs: Vec<Option<i64>>,
    pub(super) results: Vec<Type<'a>>,
}

/// 读统一形式：按 `slots` 读 operand（至多一个内存操作数），可省略的属性（只认 `names` 里的，次序不限）
pub(super) fn ir_parse<'a>(ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>, slots: &[Slot], names: &[&str]) -> Result<IrParts<'a>, ParseError> {
    let mut values = Vec::new();
    let mut mem = None;
    let mut typed = Vec::new();
    for (i, s) in slots.iter().enumerate() {
        if *s == Slot::OptValue {
            // 第一项：有值就读；其余：有逗号就读
            if (i == 0 && p.at(b'%')) || (i > 0 && p.eat(",")) {
                let v = p.value(ssa)?;
                values.push(Some(v));
                typed.push(v);
            } else {
                values.push(None);
            }
            continue;
        }
        if i > 0 {
            p.expect(",")?;
        }
        match s {
            Slot::Value => {
                let v = p.value(ssa)?;
                values.push(Some(v));
                typed.push(v);
            }
            Slot::Mem => {
                let m = Mem::ir_parse(ssa, p)?;
                typed.extend(m.values());
                mem = Some(m);
            }
            Slot::OptValue => unreachable!(),
        }
    }
    let mut attrs = alloc::vec![None; names.len()];
    if p.eat("[") {
        loop {
            let k = p.ident()?;
            let Some(i) = names.iter().position(|n| *n == k) else { return p.err(format!("未知属性 `{k}`")) };
            if attrs[i].is_some() {
                return p.err(format!("属性 `{k}` 重复"));
            }
            p.expect("=")?;
            let neg = p.eat("-");
            let v = p.number::<i64>()?;
            attrs[i] = Some(if neg { -v } else { v });
            if !p.eat(",") {
                break;
            }
        }
        p.expect("]")?;
    }
    p.expect(":")?;
    for (i, &v) in typed.iter().enumerate() {
        if i > 0 {
            p.expect(",")?;
        }
        let t = p.ty()?;
        p.typed(ssa, v, t);
    }
    p.expect("->")?;
    let results = if p.eat("(") {
        p.expect(")")?;
        Vec::new()
    } else {
        p.types()?
    };
    Ok(IrParts { values, mem, attrs, results })
}

/// 期待的结果类型：一个通用寄存器，`flags` 时再跟一个条件标志
pub(super) fn gpr_result(types: &[Type<'_>], flags: bool) -> Result<Gpr, ()> {
    match (types, flags) {
        ([rd], false) => Gpr::try_from(rd),
        ([rd, f], true) => {
            Eflags::try_from(f)?;
            Gpr::try_from(rd)
        }
        _ => Err(()),
    }
}

/// 期待的结果类型：只有一个条件标志
pub(super) fn flags_result(types: &[Type<'_>]) -> Result<(), ()> {
    match types {
        [f] => Eflags::try_from(f).map(|_| ()),
        _ => Err(()),
    }
}

/// 条件码名（`j<cc>` / `set<cc>` / `cmov<cc>`），下标即编码（首选写法同 llvm-mc）
pub(super) const CONDS: [&str; 16] = ["o", "no", "b", "ae", "e", "ne", "be", "a", "s", "ns", "p", "np", "l", "ge", "le", "g"];

/// 条件码的别名
const COND_ALIASES: [(&str, u8); 14] = [
    ("c", 2), ("nae", 2), ("nb", 3), ("nc", 3), ("z", 4), ("nz", 5), ("na", 6), ("nbe", 7), ("pe", 10), ("po", 11), ("nge", 12),
    ("nl", 13), ("ng", 14), ("nle", 15),
];

/// 条件码后缀 → 编码
pub(super) fn cond_from(s: &str) -> Option<u8> {
    CONDS.iter().position(|c| *c == s).map(|c| c as u8).or_else(|| COND_ALIASES.iter().find(|a| a.0 == s).map(|a| a.1))
}
