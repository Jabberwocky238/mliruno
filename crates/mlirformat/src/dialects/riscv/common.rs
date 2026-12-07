//! riscv 各 op 共用的小工具：属性读写、寄存器取用、汇编读写的零件、统一 IR 文字形式。不是 op。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, NamedAttr, Operation, Str, Type, ValueId};

use super::reg::{Gpr, Reg};
use super::symbol::Symbol;
use crate::{AsmCursor, Cursor, ParseError, PrintError, Printer, SsaCfg};

/// 整数属性 `name`
pub(super) fn int_attr(op: &Operation<'_>, name: &str) -> Result<i64, ()> {
    match op.attr(name).and_then(|a| a.value.as_ref()) {
        Some(Attribute::Int { lit, .. }) => lit.parse().map_err(|_| ()),
        _ => Err(()),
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

/// 值 `v` 的通用寄存器（取自它的类型）
pub(super) fn gpr_of(ssa: &SsaCfg<'_>, v: ValueId, op: &str) -> Result<Gpr, PrintError> {
    Gpr::try_from(ssa.value(v).ty() as &Type<'_>).map_err(|()| PrintError::new(format!("{op}: 操作数不是 !riscv.x")))
}

/// 物理编号；虚拟寄存器报错
pub(super) fn phys(g: Gpr, op: &str) -> Result<u32, PrintError> {
    g.num.map(u32::from).ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
}

/// 汇编名；虚拟寄存器报错
pub(super) fn name(g: Gpr, op: &str) -> Result<&'static str, PrintError> {
    g.asm_name().ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
}

/// 值 `v` 的 `R` 类寄存器（取自它的类型）
pub(super) fn reg_of<R: Reg>(ssa: &SsaCfg<'_>, v: ValueId, op: &str) -> Result<R, PrintError> {
    R::from_ty(ssa.value(v).ty()).map_err(|()| PrintError::new(format!("{op}: 操作数不是 !{}", R::TYPE)))
}

/// `R` 类寄存器的物理编号；虚拟寄存器报错
pub(super) fn reg_phys<R: Reg>(r: R, op: &str) -> Result<u32, PrintError> {
    r.num().map(u32::from).ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
}

/// `R` 类寄存器的汇编名；虚拟寄存器报错
pub(super) fn reg_name<R: Reg>(r: R, op: &str) -> Result<&'static str, PrintError> {
    r.asm_name().ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
}

/// 汇编里读一个 `R` 类寄存器名
pub(super) fn asm_reg<R: Reg>(p: &mut AsmCursor<'_>) -> Result<R, ParseError> {
    let w = p.word()?;
    R::from_asm(w).map_or_else(|| p.err(format!("寄存器 `{w}` 无效")), Ok)
}

/// 期待的结果类型：一个 `R` 类寄存器
pub(super) fn reg_result<R: Reg>(types: &[Type<'_>]) -> Result<R, ()> {
    match types {
        [rd] => R::from_ty(rd),
        _ => Err(()),
    }
}

/// 汇编里读一个通用寄存器名
pub(super) fn asm_gpr(p: &mut AsmCursor<'_>) -> Result<Gpr, ParseError> {
    let w = p.word()?;
    Gpr::from_asm(w).map_or_else(|| p.err(format!("寄存器 `{w}` 无效")), Ok)
}

/// 期待的结果类型：一个通用寄存器
pub(super) fn gpr_result(types: &[Type<'_>]) -> Result<Gpr, ()> {
    match types {
        [rd] => Gpr::try_from(rd),
        _ => Err(()),
    }
}

/// 汇编里的整数（riscv 不带 `#`）：十进制或 `0x` 十六进制，可带负号
pub(super) fn asm_int(p: &mut AsmCursor<'_>) -> Result<i64, ParseError> {
    // 同 llvm-mc，可带正号：`+4`
    let neg = p.eat("-");
    if !neg {
        p.eat("+");
    }
    let w = p.word()?;
    let v = match w.strip_prefix("0x").or_else(|| w.strip_prefix("0X")) {
        Some(h) => i64::from_str_radix(h, 16),
        None => w.parse(),
    };
    let v = v.or_else(|_| p.err(format!("整数 `{w}` 无效")))?;
    Ok(if neg { -v } else { v })
}

/// 字 `w` 从 `lsb` 起 `bits` 位按有符号数取出
pub(super) const fn sext(w: u32, lsb: u32, bits: u32) -> i64 {
    let v = (w >> lsb) & ((1u32 << bits) - 1);
    let shift = 32 - bits;
    ((v << shift) as i32 >> shift) as i64
}

/// I 型立即数（位 31:20）
pub(super) const fn imm_i(w: u32) -> i64 {
    sext(w, 20, 12)
}

/// S 型立即数（位 31:25、11:7）
pub(super) const fn imm_s(w: u32) -> i64 {
    (sext(w, 25, 7) << 5) | ((w >> 7) & 31) as i64
}

/// I 型立即数编进位 31:20
pub(super) const fn enc_i(v: i64) -> u32 {
    ((v as u32) & 0xFFF) << 20
}

/// S 型立即数编进位 31:25、11:7
pub(super) const fn enc_s(v: i64) -> u32 {
    let v = v as u32;
    ((v >> 5) & 0x7F) << 25 | (v & 31) << 7
}

/// rd（位 11:7）
pub(super) const fn rd_of(w: u32) -> Gpr {
    Gpr::x(((w >> 7) & 31) as u8)
}

/// rs1（位 19:15）
pub(super) const fn rs1_of(w: u32) -> Gpr {
    Gpr::x(((w >> 15) & 31) as u8)
}

/// rs2（位 24:20）
pub(super) const fn rs2_of(w: u32) -> Gpr {
    Gpr::x(((w >> 20) & 31) as u8)
}

/// IR 文字统一形式：` %a, %b, @foo+8 [k = v, ..] : ta, tb -> tr, ..`（没有 operand 时为 ` [..] : -> tr`）
pub(super) fn ir_print(ssa: &SsaCfg<'_>, p: &Printer<'_>, operands: &[ValueId], sym: Option<&Symbol>, attrs: &[(&str, i64)], results: &[Type<'_>]) -> String {
    ir_print_lo(ssa, p, operands, sym.map_or(IrRef::None, IrRef::Symbol), &[], attrs, results)
}

/// operand 之后的引用：无、符号 `@foo`、`pcrel_lo(%v)`（配对 `auipc` 的结果，类型列在 operand 类型之后）
#[derive(Debug, Clone, Copy)]
pub(super) enum IrRef<'s> {
    None,
    Symbol(&'s Symbol),
    PcrelLo(ValueId),
}

/// 同 [`ir_print`]，引用可以是 `pcrel_lo(%v)`；`implicit` 为隐式读的值（` implicit(%a, %b)`，类型列在最后）
pub(super) fn ir_print_lo(ssa: &SsaCfg<'_>, p: &Printer<'_>, operands: &[ValueId], r: IrRef<'_>, implicit: &[ValueId], attrs: &[(&str, i64)], results: &[Type<'_>]) -> String {
    let mut out = String::new();
    for (i, v) in operands.iter().enumerate() {
        out.push_str(if i == 0 { " " } else { ", " });
        out.push_str(&p.value(*v));
    }
    let sep = if operands.is_empty() { " " } else { ", " };
    let pair = match r {
        IrRef::None => None,
        IrRef::Symbol(s) => {
            out.push_str(sep);
            out.push_str(&s.ir());
            None
        }
        IrRef::PcrelLo(v) => {
            out.push_str(&format!("{sep}pcrel_lo({})", p.value(v)));
            Some(v)
        }
    };
    if !implicit.is_empty() {
        let vs: Vec<String> = implicit.iter().map(|&v| p.value(v)).collect();
        out.push_str(&format!(" implicit({})", vs.join(", ")));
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
    for (i, v) in operands.iter().chain(&pair).chain(implicit).enumerate() {
        out.push_str(if i == 0 { " " } else { ", " });
        out.push_str(&format!("{}", ssa.value(*v).ty()));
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

/// [`ir_parse`] 读出的各部分：`attrs` 与给定的名字一一对应，没写的为 `None`
pub(super) struct IrParts<'a> {
    pub(super) operands: Vec<ValueId>,
    pub(super) symbol: Option<Symbol>,
    /// `pcrel_lo(%v)` 的 `%v`
    pub(super) pcrel: Option<ValueId>,
    /// `implicit(..)` 隐式读的值
    pub(super) implicit: Vec<ValueId>,
    pub(super) attrs: Vec<Option<i64>>,
    pub(super) results: Vec<Type<'a>>,
}

/// 读 [`ir_print`] / [`ir_print_lo`] 的形式：`operands` 个 operand、可选的 `, @sym` 或 `, pcrel_lo(%v)`、
/// 可省略的属性（只认 `names` 里的，次序不限）
pub(super) fn ir_parse<'a>(ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>, operands: usize, names: &[&str]) -> Result<IrParts<'a>, ParseError> {
    let mut vs = Vec::with_capacity(operands);
    for i in 0..operands {
        if i > 0 {
            p.expect(",")?;
        }
        vs.push(p.value(ssa)?);
    }
    let (mut symbol, mut pcrel) = (None, None);
    if (operands == 0 && (p.at(b'@') || p.at(b'p'))) || (operands > 0 && p.eat(",")) {
        if p.eat("pcrel_lo") {
            p.expect("(")?;
            pcrel = Some(p.value(ssa)?);
            p.expect(")")?;
        } else {
            symbol = Some(Symbol::ir_parse(p)?);
        }
    }
    let mut implicit = Vec::new();
    if p.eat("implicit") {
        p.expect("(")?;
        if !p.eat(")") {
            loop {
                implicit.push(p.value(ssa)?);
                if !p.eat(",") {
                    break;
                }
            }
            p.expect(")")?;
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
    for (i, &v) in vs.iter().chain(&pcrel).chain(&implicit).enumerate() {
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
    Ok(IrParts { operands: vs, symbol, pcrel, implicit, attrs, results })
}
