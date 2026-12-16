//! aarch64 各 op 共用的小工具：属性读写、寄存器取用、汇编读写的零件。不是 op。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Interners, NamedAttr, Operation, Str, Ty, Type, ValueId};

use super::reg::{DataKind, DataReg, FpSize, Fpr, Gpr, R31};
use super::symbol::Symbol;
use crate::{AsmCursor, Cursor, ParseError, PrintError, Printer, SsaCfg};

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
    Gpr::try_from(ssa.value(v).ty() as &Type<'_>).map_err(|()| PrintError::new(format!("{op}: 操作数不是通用寄存器")))
}

/// 物理编号；虚拟寄存器报错
pub(super) fn phys(g: Gpr, op: &str) -> Result<u32, PrintError> {
    g.num.map(u32::from).ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
}

/// 汇编名；虚拟寄存器报错
pub(super) fn name(g: Gpr, r31: R31, op: &str) -> Result<String, PrintError> {
    g.asm_name(r31).ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
}

/// 按 `wide` 读值 `v` 的通用寄存器：编号取自值的类型，读的位宽由 op 决定（SPEC 6.7；同 LLVM 操作数上的子寄存器）
pub(super) fn gpr_read(ssa: &SsaCfg<'_>, v: ValueId, wide: bool, op: &str) -> Result<Gpr, PrintError> {
    gpr_of(ssa, v, op).map(|g| Gpr { wide, num: g.num })
}

/// 汇编里读一个通用寄存器名
pub(super) fn asm_gpr(p: &mut AsmCursor<'_>, r31: R31) -> Result<Gpr, ParseError> {
    let w = p.word()?;
    Gpr::from_asm(w, r31).map_or_else(|| p.err(format!("寄存器 `{w}` 无效")), Ok)
}

/// 值 `v` 的浮点 / SIMD 寄存器，按 `size` 读（编号取自值的类型，宽度由 op 决定）
pub(super) fn fpr_read(ssa: &SsaCfg<'_>, v: ValueId, size: FpSize, op: &str) -> Result<Fpr, PrintError> {
    Fpr::try_from(ssa.value(v).ty() as &Type<'_>)
        .map(|r| Fpr { size, num: r.num })
        .map_err(|()| PrintError::new(format!("{op}: 操作数不是浮点 / SIMD 寄存器")))
}

/// 浮点寄存器的物理编号；虚拟寄存器报错
pub(super) fn fphys(r: Fpr, op: &str) -> Result<u32, PrintError> {
    r.num.map(u32::from).ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
}

/// 浮点寄存器的汇编名；虚拟寄存器报错
pub(super) fn fname(r: Fpr, op: &str) -> Result<String, PrintError> {
    r.asm_name().ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
}

/// 汇编里读一个浮点 / SIMD 寄存器名
pub(super) fn asm_fpr(p: &mut AsmCursor<'_>) -> Result<Fpr, ParseError> {
    let w = p.word()?;
    Fpr::from_asm(w).map_or_else(|| p.err(format!("寄存器 `{w}` 无效")), Ok)
}

/// 期待的结果类型：一个浮点 / SIMD 寄存器
pub(super) fn fpr_result(types: &[Ty], itn: &Interners) -> Result<Fpr, ()> {
    match types {
        [rd] => Fpr::try_from(itn.legacy_type(*rd)),
        _ => Err(()),
    }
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

/// 位宽：64 或 32
pub(super) const fn bits(wide: bool) -> u32 {
    if wide { 64 } else { 32 }
}

/// 截到位宽
pub(super) const fn truncate(v: u64, wide: bool) -> u64 {
    if wide { v } else { v & 0xFFFF_FFFF }
}

/// 按位宽解释成有符号数（汇编里 `mov` 别名打印十进制时用）
pub(super) const fn signed(v: u64, wide: bool) -> i64 {
    if wide { v as i64 } else { v as u32 as i32 as i64 }
}

/// `value`（已截到位宽）能否由一条 MOVZ 装入：返回 `(imm16, hw)`
pub(super) fn movz_chunk(value: u64, wide: bool) -> Option<(u16, u8)> {
    let chunks = if wide { 4 } else { 2 };
    if value == 0 {
        return Some((0, 0));
    }
    (0..chunks).find_map(|hw| {
        let shift = 16 * hw;
        (value & !(0xFFFFu64 << shift) == 0).then_some(((value >> shift) as u16, hw as u8))
    })
}

/// `value`（已截到位宽）能否由一条 MOVN 装入：返回 `(imm16, hw)`
pub(super) fn movn_chunk(value: u64, wide: bool) -> Option<(u16, u8)> {
    movz_chunk(truncate(!value, wide), wide)
}

/// 汇编里读 `#imm`，按位宽截取：64 位任意；32 位须在 `-2^31..2^32` 内
pub(super) fn asm_imm_width(p: &mut AsmCursor<'_>, wide: bool) -> Result<u64, ParseError> {
    let v = p.imm_u64()?;
    if !wide && v > 0xFFFF_FFFF && v < 0xFFFF_FFFF_8000_0000 {
        return p.err("立即数超出 32 位");
    }
    Ok(truncate(v, wide))
}

/// IR 文字统一形式：` %a, %b [k = v, ..] : ta, tb -> tr, ..`（没有 operand 时为 ` [..] : -> tr`）
pub(super) fn ir_print(ssa: &SsaCfg<'_>, p: &Printer<'_>, operands: &[ValueId], attrs: &[(&str, i128)], results: &[Type<'_>]) -> String {
    ir_print_sym(ssa, p, operands, None, attrs, results)
}

/// 同 [`ir_print`]，operand 之后可跟一个符号：` %a, @foo+8 [k = v] : ta -> tr`
pub(super) fn ir_print_sym(ssa: &SsaCfg<'_>, p: &Printer<'_>, operands: &[ValueId], sym: Option<&Symbol>, attrs: &[(&str, i128)], results: &[Type<'_>]) -> String {
    let mut out = String::new();
    for (i, v) in operands.iter().enumerate() {
        out.push_str(if i == 0 { " " } else { ", " });
        out.push_str(&p.value(*v));
    }
    if let Some(s) = sym {
        out.push_str(if operands.is_empty() { " " } else { ", " });
        out.push_str(&s.ir());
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
    for (i, v) in operands.iter().enumerate() {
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

/// 统一形式读出的各部分
pub(super) struct IrParts {
    pub(super) operands: Vec<ValueId>,
    pub(super) attrs: Vec<i128>,
    /// 结果类型（读入时即驻留）
    pub(super) results: Vec<Ty>,
}

/// 读统一形式：`operands` 个 operand、按次序的属性 `attrs`
pub(super) fn ir_parse<'a>(ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>, operands: usize, attrs: &[&str]) -> Result<IrParts, ParseError> {
    let mut vs = Vec::with_capacity(operands);
    for i in 0..operands {
        if i > 0 {
            p.expect(",")?;
        }
        vs.push(p.value(ssa)?);
    }
    let mut values = Vec::with_capacity(attrs.len());
    if !attrs.is_empty() {
        p.expect("[")?;
        for (i, k) in attrs.iter().enumerate() {
            if i > 0 {
                p.expect(",")?;
            }
            if !p.eat_kw(k) {
                return p.err(format!("应为属性 `{k}`"));
            }
            p.expect("=")?;
            let neg = p.eat("-");
            let v = p.number::<i128>()?;
            values.push(if neg { -v } else { v });
        }
        p.expect("]")?;
    }
    p.expect(":")?;
    for (i, &v) in vs.iter().enumerate() {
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
        let itn = ssa.interners();
        p.types()?.iter().map(|t| itn.legacy_ty(t)).collect()
    };
    Ok(IrParts { operands: vs, attrs: values, results })
}

/// [`ir_parse_opt`] 读出的各部分：`attrs` 与给定的名字一一对应，没写的为 `None`
pub(super) struct IrOpt {
    pub(super) operands: Vec<ValueId>,
    pub(super) symbol: Option<Symbol>,
    pub(super) attrs: Vec<Option<i128>>,
    /// 结果类型（读入时即驻留）
    pub(super) results: Vec<Ty>,
}

/// 读 [`ir_print_sym`] 的形式：`operands` 个 operand、可选的 `, @sym`、可省略的属性（只认 `names` 里的，次序不限）
pub(super) fn ir_parse_opt<'a>(ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>, operands: usize, names: &[&str]) -> Result<IrOpt, ParseError> {
    let mut vs = Vec::with_capacity(operands);
    for i in 0..operands {
        if i > 0 {
            p.expect(",")?;
        }
        vs.push(p.value(ssa)?);
    }
    let symbol = if (operands == 0 && p.at(b'@')) || (operands > 0 && p.eat(",")) { Some(Symbol::ir_parse(p)?) } else { None };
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
            let v = p.number::<i128>()?;
            attrs[i] = Some(if neg { -v } else { v });
            if !p.eat(",") {
                break;
            }
        }
        p.expect("]")?;
    }
    p.expect(":")?;
    for (i, &v) in vs.iter().enumerate() {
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
        let itn = ssa.interners();
        p.types()?.iter().map(|t| itn.legacy_ty(t)).collect()
    };
    Ok(IrOpt { operands: vs, symbol, attrs, results })
}

/// 值 `v` 的访存数据寄存器，按 `kind` 读（编号取自值的类型，种类须一致，宽度由 op 决定）
pub(super) fn data_read(ssa: &SsaCfg<'_>, v: ValueId, kind: DataKind, op: &str) -> Result<DataReg, PrintError> {
    let r = DataReg::try_from(ssa.value(v).ty() as &Type<'_>).map_err(|()| PrintError::new(format!("{op}: 数据不是寄存器")))?;
    if r.kind().is_fp() != kind.is_fp() {
        return Err(PrintError::new(format!("{op}: 数据寄存器的种类（通用 / 浮点）与 op 不符")));
    }
    Ok(DataReg::with(kind, r.num()))
}

/// 数据寄存器的物理编号；虚拟寄存器报错
pub(super) fn dphys(r: DataReg, op: &str) -> Result<u32, PrintError> {
    r.num().map(u32::from).ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
}

/// 数据寄存器的汇编名；虚拟寄存器报错
pub(super) fn dname(r: DataReg, op: &str) -> Result<String, PrintError> {
    r.asm_name().ok_or_else(|| PrintError::new(format!("{op}: 虚拟寄存器尚未分配")))
}

/// 汇编里读一个数据寄存器名（通用或浮点 / SIMD）
pub(super) fn asm_data(p: &mut AsmCursor<'_>) -> Result<DataReg, ParseError> {
    let w = p.word()?;
    DataReg::from_asm(w).map_or_else(|| p.err(format!("寄存器 `{w}` 无效")), Ok)
}

/// 期待的结果类型：一个通用寄存器（`flags` 时再跟一个 NZCV）
pub(super) fn gpr_result(types: &[Ty], flags: bool, itn: &Interners) -> Result<Gpr, ()> {
    match (types, flags) {
        ([rd], false) => Gpr::try_from(itn.legacy_type(*rd)),
        ([rd, nzcv], true) => {
            super::reg::Nzcv::try_from(itn.legacy_type(*nzcv))?;
            Gpr::try_from(itn.legacy_type(*rd))
        }
        _ => Err(()),
    }
}

/// 浮点舍入方式：助记符末尾的字母（`fcvtzs` 的 `z`、`frintm` 的 `m`）。`fcvt_int` 只用前五种。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Round {
    /// `n`：最近，偶数优先
    #[default]
    N,
    /// `p`：向正无穷
    P,
    /// `m`：向负无穷
    M,
    /// `z`：向零
    Z,
    /// `a`：最近，远离零
    A,
    /// `x`：按 FPCR，不精确时报异常（只有 `frint`）
    X,
    /// `i`：按 FPCR（只有 `frint`）
    I,
}

/// 舍入方式与字母，下标即 IR 属性 `round` 的值
const ROUNDS: [(Round, char); 7] = [(Round::N, 'n'), (Round::P, 'p'), (Round::M, 'm'), (Round::Z, 'z'), (Round::A, 'a'), (Round::X, 'x'), (Round::I, 'i')];

impl Round {
    /// 助记符里的字母
    pub(super) fn letter(self) -> char {
        ROUNDS[self as usize].1
    }

    pub(super) fn from_letter(c: char) -> Option<Self> {
        ROUNDS.iter().find(|r| r.1 == c).map(|r| r.0)
    }

    /// IR 属性 `round` 的值
    pub(super) fn index(self) -> i128 {
        self as i128
    }

    pub(super) fn from_index(i: i128) -> Option<Self> {
        usize::try_from(i).ok().and_then(|i| ROUNDS.get(i)).map(|r| r.0)
    }
}

/// 移位种类名，下标即编码：0 lsl，1 lsr，2 asr，3 ror
pub(super) const SHIFTS: [&str; 4] = ["lsl", "lsr", "asr", "ror"];

/// 汇编里读可选的 `, <移位> #n`（没有为 `lsl #0`）：`kinds` 为允许的种类数（3：无 ror，4：含 ror）；n 小于位宽
pub(super) fn asm_shift(p: &mut AsmCursor<'_>, kinds: usize, wide: bool) -> Result<(u8, u8), ParseError> {
    if !p.eat(",") {
        return Ok((0, 0));
    }
    let w = p.word()?;
    let Some(kind) = SHIFTS[..kinds].iter().position(|s| *s == w) else {
        return p.err(format!("移位 `{w}` 无效"));
    };
    let n = p.imm()?;
    if !(0..i64::from(bits(wide))).contains(&n) {
        return p.err("移位量超出位宽");
    }
    Ok((kind as u8, n as u8))
}

/// 汇编里的移位后缀：`lsl #0` 省略
pub(super) fn asm_shift_suffix(kind: u8, amount: u8) -> String {
    if kind == 0 && amount == 0 {
        String::new()
    } else {
        format!(", {} #{amount}", SHIFTS[usize::from(kind & 3)])
    }
}

/// 条件名，下标即编码（首选写法：`hs`/`lo`，读入也接受 `cs`/`cc`）
pub(super) const CONDS: [&str; 16] = ["eq", "ne", "hs", "lo", "mi", "pl", "vs", "vc", "hi", "ls", "ge", "lt", "gt", "le", "al", "nv"];

/// 汇编里读一个条件名
pub(super) fn asm_cond(p: &mut AsmCursor<'_>) -> Result<u8, ParseError> {
    let w = p.word()?;
    match w {
        "cs" => Ok(2),
        "cc" => Ok(3),
        _ => CONDS.iter().position(|c| *c == w).map_or_else(|| p.err(format!("条件 `{w}` 无效")), |c| Ok(c as u8)),
    }
}

/// 条件码：`eq` `ne` `hs`(`cs`) `lo`(`cc`) … `al` `nv`，编码 0..=15。汇编写名字，IR 与机器码写数。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cond(pub u8);

impl crate::AsmValue for Cond {
    fn asm_print(&self) -> Result<String, PrintError> {
        Ok(String::from(cond_name(self.0)))
    }

    fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        asm_cond(p).map(Self)
    }
}

impl crate::McBits for Cond {
    const SIGNED: bool = false;

    fn to_bits(&self) -> Option<i64> {
        Some(i64::from(self.0))
    }

    fn from_bits(v: i64) -> Option<Self> {
        Some(Self((v & 15) as u8))
    }
}

impl crate::PropValue for Cond {
    fn from_attr(a: Option<&mlircontext::Attribute<'_>>, spec: &mlircontext::Slot) -> Result<Self, ()> {
        <u8 as crate::PropValue>::from_attr(a, spec).and_then(|c| if c < 16 { Ok(Self(c)) } else { Err(()) })
    }

    fn to_attr(&self, spec: &mlircontext::Slot) -> Option<mlircontext::Attribute<'static>> {
        <u8 as crate::PropValue>::to_attr(&self.0, spec)
    }

    fn parse(p: &mut crate::Cursor<'_, '_>, spec: &mlircontext::Slot) -> Result<Self, ParseError> {
        let c = <u8 as crate::PropValue>::parse(p, spec)?;
        if c < 16 { Ok(Self(c)) } else { p.err("条件应在 0..16") }
    }

    fn print(&self, spec: &mlircontext::Slot) -> String {
        <u8 as crate::PropValue>::print(&self.0, spec)
    }

    fn present(&self, _: &mlircontext::Slot) -> bool {
        true
    }

    fn absent(_: &mlircontext::Slot) -> Self {
        Self(0)
    }

    fn ahead(p: &mut crate::Cursor<'_, '_>, spec: &mlircontext::Slot) -> bool {
        <u8 as crate::PropValue>::ahead(p, spec)
    }
}

/// 条件名
pub(super) fn cond_name(c: u8) -> &'static str {
    CONDS[usize::from(c & 15)]
}

/// 读条件标志的当前值（作为 operand）
pub(super) fn read_nzcv<'a>(ssa: &mut SsaCfg<'a>, read: &mut impl FnMut(&mut SsaCfg<'a>, u32, Type<'a>) -> ValueId) -> ValueId {
    read(ssa, super::reg::NZCV_UNIT, super::reg::Nzcv.into())
}
