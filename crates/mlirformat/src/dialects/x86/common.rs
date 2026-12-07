//! x86 各 op 共用的小工具：属性项、寄存器取用、汇编读写的零件、条件码名。不是 op。

use alloc::format;

use mlircontext::{Attribute, NamedAttr, Signedness, Str, Type, ValueId};

use super::reg::{Eflags, Gpr, Size};
use crate::{AsmCursor, ParseError, PrintError, SsaCfg};

/// 整数属性
pub(super) fn int<'a>(name: &'static str, v: i64) -> NamedAttr<'a> {
    NamedAttr {
        name: Str::from(name),
        value: Some(Attribute::Int {
            lit: Str::from(format!("{v}")),
            ty: Some(Type::Integer { signedness: Signedness::Signless, width: 64 }),
        }),
    }
}

/// 开关属性（只在为真时写）
pub(super) fn flag<'a>(name: &'static str) -> NamedAttr<'a> {
    NamedAttr { name: Str::from(name), value: None }
}

/// 值 `v` 的通用寄存器（取自它的类型）
pub(super) fn gpr_of(ssa: &SsaCfg<'_>, v: ValueId, op: &str) -> Result<Gpr, PrintError> {
    Gpr::try_from(ssa.value(v).ty() as &Type<'_>).map_err(|()| PrintError::new(format!("{op}: 操作数不是通用寄存器")))
}

/// 按 `size` 读值 `v` 的通用寄存器：编号取自值的类型，读的位宽由 op 决定
pub(super) fn gpr_read(ssa: &SsaCfg<'_>, v: ValueId, size: Size, op: &str) -> Result<Gpr, PrintError> {
    gpr_of(ssa, v, op).map(|g| g.with(size))
}

/// 值 `v` 须是条件标志
pub(super) fn check_flags(ssa: &SsaCfg<'_>, v: ValueId, op: &str) -> Result<(), PrintError> {
    Eflags::try_from(ssa.value(v).ty() as &Type<'_>).map(|_| ()).map_err(|()| PrintError::new(format!("{op}: 操作数不是 !x86.eflags")))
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
