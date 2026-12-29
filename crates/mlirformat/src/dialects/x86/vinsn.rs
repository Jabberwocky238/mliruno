//! 行带 SDM Instruction 列的 op（VEX / EVEX / SSE 等向量指令）共用的字段转换。不是 op。
//!
//! 这类 op 的汇编、机器码读写由宏按 `asmfmt` / `mcfmt` 里的字段名生成（宏的 `varlen.rs`）：
//! 把字段收拢成 [`Vals`] 交给 [`args`]，读入时由 [`bind`] 给出 [`Vals`] 再拆回字段。
//!
//! - Op/En 的每个位置有一个角色（[`Role`]）：结果寄存器、读的寄存器、又读又写的寄存器（FMA 与 SSE 的目的）、内存、立即数。
//! - 字段：结果寄存器（`#[dtype]`，类型即寄存器）、读的寄存器（值）、内存（`base` / `index` / `addr`）、立即数 `imm`、
//!   写掩码 `mask`（`!x86.k`）、合并掩码时目的寄存器的旧值 `merge`，属性 `zero`（`{z}`）、`bcst`（广播）、
//!   `rc`（嵌入舍入 / `{sae}`）、`msize`（内存或广播的总宽度，只在由寄存器定不下来时记）、`enc`（编码变体）。
//! - 合并掩码（带 `mask`、不带 `zero`）时目的寄存器没被选中的元素保持原值：旧值作为 operand `merge` 读入。
//! - 隐式读写的寄存器（[`Flags`]）：显式操作数之后依次是隐式读的寄存器（字段按寄存器名，如 `eax`）、
//!   隐式写的（`eax_out`）；条件标志在最后：读的 `!x86.eflags`（字段 `flags`），写的（`eflags`）。
//! - 汇编里写死的操作数（`shl eax, cl` 的 `cl`）是 Op/En 的 `F` 位置（[`Role::Fixed`]），值由隐式读写记。
//! - 8 / 16 位通用寄存器结果只写低位：生成器把它记成 `Tied`（旧值读入合并）。
//! - gather / scatter（VSIB 内存，变址是向量寄存器）的写掩码必带，执行后被改写：[`Flags::kwb`]，新值在结果最后。

use alloc::format;
use alloc::vec::Vec;

use mlircontext::{Type, ValueId};

use super::enc::MemPhys;
use super::mem::{Disp, Mem};
use super::reg::{EFLAGS_UNIT, Eflags, Gpr, Size, X87};
use super::sdm::{Arg, Args, Decoded, EncVariant, Ext, Opnd, Rc, Row, Track, choose};
use super::vreg::{Kreg, Mmx, Tmm, VecWidth, Vreg};
use crate::{ParseError, PrintError, Reg, SsaCfg};

/// Op/En 一个位置上的操作数的角色
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Role {
    /// 只写的寄存器：结果
    Def,
    /// 只读的寄存器
    Use,
    /// 一对掩码寄存器结果（vp2intersect：汇编与编码写偶数号 `k2n`，结果依次是 `k2n`、`k2n+1`）
    KPair,
    /// 又读又写的寄存器：读入的值与结果
    Tied,
    /// 内存
    Mem,
    /// 立即数
    Imm,
    /// 第二个立即数（字段 `imm2`）
    Imm2,
    /// 汇编里写死、不编码的操作数（读写记在 [`Flags`] 里）
    Fixed,
    /// x87 栈里的下标 `st(i)`（字段 `st`）
    St,
    /// 系统寄存器（[`Opnd::Sys`] 的种类；编号是字段 `sreg`，不跟踪读写）
    Sys(u8),
    /// 串指令的内存操作数（0 源 `[rsi]`、1 目的 `es:[rdi]`）：rsi / rdi 记在隐式读写里，
    /// 地址宽度是字段 `asize`（0：64 位；32；16），源的段超越是字段 `seg`（0：不写；1..6 依次 `es` .. `gs`）
    Str(u8),
}

/// 隐式读写的寄存器
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Flags {
    /// 读条件标志
    pub(super) read: bool,
    /// 写条件标志
    pub(super) write: bool,
    /// 隐式读的寄存器（种类，编号），按字段顺序
    pub(super) uses: &'static [(Opnd, u8)],
    /// 隐式写的寄存器
    pub(super) defs: &'static [(Opnd, u8)],
    /// 写掩码必带、且被改写（gather / scatter 完成的元素清零）：新值是最后一个结果（字段 `mask_out`）
    pub(super) kwb: bool,
}

/// 按宽度合并的 op（`x86.div_r` 一 op 管 8 / 16 / 32 / 64 位）的操作宽度属性 `width`：通用寄存器 / 内存操作数的位宽。
/// 各宽度的角色、隐式读写不同（8 / 16 位结果是部分写、`div` 8 位读写 `ax` 而 32 位是 `edx:eax`），按它选；
/// 读入时由匹配上的行定
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum OpWidth {
    #[default]
    W8,
    W16,
    W32,
    W64,
}

impl OpWidth {
    /// 位数
    pub fn bits(self) -> u8 {
        match self {
            Self::W8 => 8,
            Self::W16 => 16,
            Self::W32 => 32,
            Self::W64 => 64,
        }
    }

    /// 位数为 `b` 的宽度
    pub fn of_bits(b: u8) -> Option<Self> {
        match b {
            8 => Some(Self::W8),
            16 => Some(Self::W16),
            32 => Some(Self::W32),
            64 => Some(Self::W64),
            _ => None,
        }
    }
}

impl crate::PropValue for OpWidth {
    fn from_attr(itn: &mlircontext::Interners, a: Option<&mlircontext::Attribute<'_>>, spec: &mlircontext::Slot) -> Result<Self, ()> {
        u8::from_attr(itn, a, spec).ok().and_then(Self::of_bits).ok_or(())
    }

    fn to_attr(&self, itn: &mlircontext::Interners, spec: &mlircontext::Slot) -> Option<mlircontext::Attribute<'static>> {
        self.bits().to_attr(itn, spec)
    }

    fn parse(p: &mut crate::Cursor<'_, '_>, spec: &mlircontext::Slot) -> Result<Self, ParseError> {
        let at = p.pos();
        let b = u8::parse(p, spec)?;
        Self::of_bits(b).ok_or_else(|| ParseError::new(at, format!("宽度只能是 8 / 16 / 32 / 64，不是 {b}")))
    }

    fn print(&self, itn: &mlircontext::Interners, spec: &mlircontext::Slot) -> alloc::string::String {
        self.bits().print(itn, spec)
    }

    fn present(&self, _: &mlircontext::Interners, _: &mlircontext::Slot) -> bool {
        true
    }

    fn absent(_: &mlircontext::Interners, _: &mlircontext::Slot) -> Self {
        Self::W8
    }

    fn ahead(p: &mut crate::Cursor<'_, '_>, spec: &mlircontext::Slot) -> bool {
        u8::ahead(p, spec)
    }
}

/// `Option<OpWidth>` 作属性（比较 / 测试的 `width`）：有值时同 [`OpWidth`]（位数），没有这个属性为 `None`
impl crate::PropValue for Option<OpWidth> {
    fn from_attr(itn: &mlircontext::Interners, a: Option<&mlircontext::Attribute<'_>>, spec: &mlircontext::Slot) -> Result<Self, ()> {
        match a {
            None => Ok(None),
            Some(_) => OpWidth::from_attr(itn, a, spec).map(Some),
        }
    }

    fn to_attr(&self, itn: &mlircontext::Interners, spec: &mlircontext::Slot) -> Option<mlircontext::Attribute<'static>> {
        self.and_then(|w| w.to_attr(itn, spec))
    }

    fn parse(p: &mut crate::Cursor<'_, '_>, spec: &mlircontext::Slot) -> Result<Self, ParseError> {
        OpWidth::parse(p, spec).map(Some)
    }

    fn print(&self, itn: &mlircontext::Interners, spec: &mlircontext::Slot) -> alloc::string::String {
        self.map_or_else(alloc::string::String::new, |w| w.print(itn, spec))
    }

    fn present(&self, _: &mlircontext::Interners, _: &mlircontext::Slot) -> bool {
        self.is_some()
    }

    fn absent(_: &mlircontext::Interners, _: &mlircontext::Slot) -> Self {
        None
    }

    fn ahead(p: &mut crate::Cursor<'_, '_>, spec: &mlircontext::Slot) -> bool {
        OpWidth::ahead(p, spec)
    }
}

/// op 字段收拢后的样子（不用的为缺省）
#[derive(Debug, Clone, Default)]
pub(super) struct Vals {
    /// 结果寄存器（`Def` 与 `Tied` 的位置，按顺序）
    pub(super) defs: Vec<Type<'static>>,
    /// 读的寄存器（`Use` 与 `Tied` 的位置，按顺序）
    pub(super) uses: Vec<ValueId>,
    pub(super) mem: Mem,
    pub(super) imm: i64,
    /// 第二个立即数（`enter`、`extrq`）
    pub(super) imm2: i64,
    /// x87 的 `st(i)`
    pub(super) st: u8,
    /// 系统寄存器的编号
    pub(super) sreg: u8,
    /// 串指令：源的段超越（0：不写；1..6 依次 `es` .. `gs`）
    pub(super) seg: u8,
    /// 串指令：地址宽度（0：64 位；32）
    pub(super) asize: u8,
    pub(super) mask: Option<ValueId>,
    pub(super) merge: Option<ValueId>,
    pub(super) zero: bool,
    pub(super) bcst: bool,
    pub(super) rc: Rc,
    /// APX `ccmp` / `ctest` 的 `{dfv=..}`（`None`：不是这种指令）
    pub(super) dfv: Option<u8>,
    /// 内存宽度（字节；0：由寄存器定）
    pub(super) msize: u16,
    pub(super) enc: EncVariant,
    /// 宽度组（[`Args::group`]）：按宽度合并的 op 给自己的宽度
    pub(super) group: u8,
    /// 操作宽度：读的通用寄存器按这个宽度取（`None`：按操作数值的类型）。比较 / 测试这种没有结果寄存器定宽度的用
    pub(super) width: Option<OpWidth>,
}

/// 寄存器类型的种类与物理编号
fn class_of(t: &Type<'_>, op: &str) -> Result<(Opnd, u8), PrintError> {
    let phys = |n: Option<u8>| n.ok_or_else(|| PrintError::new(format!("{op}: 还是虚拟寄存器")));
    if let Ok(v) = Vreg::from_type(t) {
        let l = match v.width {
            VecWidth::X => 0,
            VecWidth::Y => 1,
            VecWidth::Z => 2,
        };
        return Ok((Opnd::V(l), phys(v.num)?));
    }
    if let Ok(k) = Kreg::from_type(t) {
        return Ok((Opnd::K, phys(k.num)?));
    }
    if let Ok(m) = Mmx::from_type(t) {
        return Ok((Opnd::MM, phys(m.num)?));
    }
    if let Ok(m) = Tmm::from_type(t) {
        return Ok((Opnd::T, phys(m.num)?));
    }
    if X87::from_type(t).is_ok() {
        return Ok((Opnd::X87, 0));
    }
    if let Ok(g) = Gpr::from_type(t) {
        return Ok((Opnd::R(g.size.bits() as u8), phys(g.num)?));
    }
    Err(PrintError::new(format!("{op}: 类型 {t} 不是寄存器")))
}

/// 种类、编号对应的寄存器类型与单元
fn reg_of(c: Opnd, n: u8) -> Option<(Type<'static>, u32)> {
    match c {
        Opnd::V(l) => {
            let w = match l {
                0 => VecWidth::X,
                1 => VecWidth::Y,
                2 => VecWidth::Z,
                _ => return None,
            };
            let v = Vreg::new(w, n);
            Some((v.to_type(), v.unit()))
        }
        Opnd::K => {
            let k = Kreg { num: Some(n) };
            Some((k.to_type(), k.unit()))
        }
        Opnd::MM => {
            let m = Mmx { num: Some(n) };
            Some((m.to_type(), m.unit()))
        }
        Opnd::T => {
            let m = Tmm::new(n, None);
            Some((m.to_type(), m.unit()))
        }
        Opnd::X87 => Some((X87.to_type(), X87.unit())),
        Opnd::R(b) => {
            let g = Gpr::new(Size::from_bits(i64::from(b))?, n);
            Some((g.to_type(), g.unit()))
        }
        _ => None,
    }
}

/// 同一个寄存器（通用寄存器不论位宽：读的位宽由 op 定，值可能是别的位宽写的）
fn same_reg(a: (Opnd, u8), b: (Opnd, u8)) -> bool {
    match (a, b) {
        ((Opnd::R(_), x), (Opnd::R(_), y)) | ((Opnd::V(_), x), (Opnd::V(_), y)) => x == y,
        _ => a == b,
    }
}

/// 字段换成按 Op/En 排的物理操作数
pub(super) fn args(roles: &[Role], flags: Flags, v: &Vals, ssa: &SsaCfg<'_>, op: &str) -> Result<Args, PrintError> {
    if flags.read {
        match v.uses.last() {
            Some(f) if Eflags::from_type(ssa.value(*f).ty()).is_ok() => {}
            _ => return Err(PrintError::new(format!("{op}: 最后一个读的寄存器应为 !x86.eflags"))),
        }
    }
    let (mut defs, mut uses) = (v.defs.iter(), v.uses.iter());
    let missing = || PrintError::new(format!("{op}: 操作数个数不对"));
    let mut ops = Vec::with_capacity(roles.len());
    let mut cls = Vec::with_capacity(roles.len());
    // 读的寄存器、VSIB 变址：值可能是同一寄存器另一位宽的（同一条指令里先以别的位宽读过）
    let mut loose = 0u32;
    for (i, role) in roles.iter().enumerate() {
        if matches!(role, Role::Use | Role::Mem) && i < 32 {
            loose |= 1 << i;
        }
        let (c, x) = match role {
            Role::Def => {
                let (c, n) = class_of(defs.next().ok_or_else(missing)?, op)?;
                (c, Arg::Reg(n))
            }
            Role::Use => {
                let (c, n) = class_of(ssa.value(*uses.next().ok_or_else(missing)?).ty(), op)?;
                // 指定了宽度：通用寄存器按这个宽度读（读 Q 型值的低位）
                let c = match (c, v.width) {
                    (Opnd::R(_), Some(w)) => Opnd::R(w.bits()),
                    _ => c,
                };
                (c, Arg::Reg(n))
            }
            Role::KPair => {
                let (a, b) = (class_of(defs.next().ok_or_else(missing)?, op)?, class_of(defs.next().ok_or_else(missing)?, op)?);
                match (a, b) {
                    ((Opnd::K, n), (Opnd::K, m)) if n % 2 == 0 && m == n + 1 => (Opnd::K, Arg::Reg(n)),
                    _ => return Err(PrintError::new(format!("{op}: 结果须是一对掩码寄存器 k2n、k2n+1"))),
                }
            }
            Role::Tied => {
                let (c, n) = class_of(defs.next().ok_or_else(missing)?, op)?;
                if !same_reg(class_of(ssa.value(*uses.next().ok_or_else(missing)?).ty(), op)?, (c, n)) {
                    return Err(PrintError::new(format!("{op}: 又读又写的操作数，读写须是同一寄存器")));
                }
                (c, Arg::Reg(n))
            }
            Role::Mem => (if v.bcst { Opnd::B(v.msize, 0) } else { Opnd::M(v.msize) }, Arg::Mem(v.mem.phys(ssa, op)?)),
            Role::Imm => (Opnd::Ib, Arg::Imm(v.imm)),
            Role::Imm2 => (Opnd::Ib, Arg::Imm(v.imm2)),
            Role::Fixed => (Opnd::Lit(""), Arg::Imm(0)),
            Role::St => (Opnd::ST, Arg::Reg(v.st)),
            Role::Sys(k) => (Opnd::Sys(*k), Arg::Reg(v.sreg)),
            Role::Str(d) => {
                let dst = *d == 1;
                let seg = if dst { Some(0) } else { v.seg.checked_sub(1) };
                let m = MemPhys { base: Some(6 + d), index: None, scale: 1, disp: Disp::Imm(0), rip: false, disp_len: 0, sib: false, a32: v.asize == 32, seg, vsib: 0, a16: v.asize == 16 };
                (Opnd::Str(0, dst), Arg::Mem(m))
            }
        };
        cls.push(c);
        ops.push(x);
    }
    for f in flags.uses {
        if !same_reg(class_of(ssa.value(*uses.next().ok_or_else(missing)?).ty(), op)?, *f) {
            return Err(PrintError::new(format!("{op}: 隐式读的寄存器不对")));
        }
    }
    for f in flags.defs {
        if class_of(defs.next().ok_or_else(missing)?, op)? != *f {
            return Err(PrintError::new(format!("{op}: 隐式写的寄存器不对")));
        }
    }
    let mask = match v.mask {
        Some(k) => match class_of(ssa.value(k).ty(), op)? {
            (Opnd::K, n) if n != 0 => n,
            _ => return Err(PrintError::new(format!("{op}: 写掩码须是 k1..k7"))),
        },
        None => 0,
    };
    if flags.kwb && (mask == 0 || v.defs.last().map(|t| class_of(t, op)).transpose()? != Some((Opnd::K, mask))) {
        return Err(PrintError::new(format!("{op}: 须带写掩码，改写后的掩码（最后一个结果）须是同一寄存器")));
    }
    if let Some(m) = v.merge {
        // 旧值可能是同一寄存器另一位宽的
        let same = roles.first() == Some(&Role::Def) && v.defs.first().is_some_and(|d| matches!((class_of(d, op), class_of(ssa.value(m).ty(), op)), (Ok(a), Ok(b)) if same_reg(a, b)));
        if !same || mask == 0 || v.zero {
            return Err(PrintError::new(format!("{op}: merge 只用于合并掩码，且须是目的寄存器")));
        }
    }
    Ok(Args { ops, row: v.enc.row(), group: v.group, ext: Ext { cls, mask, zero: v.zero, rc: v.rc, vex3: v.enc.vex3(), dfv: v.dfv, loose }, ..Args::default() })
}

/// 读到的操作数建成字段：读寄存器（合并掩码时另读目的寄存器的旧值）、登记写入
pub(super) fn bind<'a>(rows: &[Row], roles: &[Role], flags: Flags, d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track, op: &str) -> Result<Vals, ParseError> {
    // 内存没写宽度：隐式读的栈指针须是模式的栈宽
    if d.stack != 0 && flags.uses.iter().any(|(c, n)| *n == 4 && matches!(c, Opnd::R(w) if *w != d.stack)) {
        return p.fail(format!("{op}: 内存没写宽度，按模式取 {} 位的", d.stack));
    }
    let mut v = Vals { zero: d.ext.zero, rc: d.ext.rc, dfv: d.ext.dfv, enc: EncVariant::of(&d), ..Vals::default() };
    let mut written = Vec::new();
    for (i, role) in roles.iter().enumerate() {
        let (c, x) = (d.ext.cls.get(i).copied(), d.ops.get(i));
        match (role, x, c) {
            (Role::Def | Role::Use | Role::Tied, Some(Arg::Reg(n)), Some(c)) => {
                let Some((ty, unit)) = reg_of(c, *n) else { return p.fail(format!("{op}: 第 {} 个操作数不是寄存器", i + 1)) };
                if *role != Role::Def {
                    v.uses.push(p.read_reg(ssa, unit, ty.clone()));
                }
                if *role != Role::Use {
                    v.defs.push(ty);
                    written.push(unit);
                }
            }
            (Role::KPair, Some(Arg::Reg(n)), Some(Opnd::K)) => {
                if n % 2 != 0 {
                    return p.fail(format!("{op}: 掩码寄存器对须写偶数号"));
                }
                for k in [*n, n + 1] {
                    let k = Kreg { num: Some(k) };
                    v.defs.push(k.to_type());
                    written.push(k.unit());
                }
            }
            (Role::Mem, Some(Arg::Mem(m)), Some(c)) => {
                v.mem = Mem::read(ssa, p, m.clone());
                v.bcst = matches!(c, Opnd::B(..));
                if let Opnd::M(n) | Opnd::B(n, _) = c {
                    v.msize = n;
                }
            }
            (Role::Imm, Some(Arg::Imm(x)), _) => v.imm = *x,
            (Role::Imm2, Some(Arg::Imm(x)), _) => v.imm2 = *x,
            (Role::Fixed, ..) => {}
            (Role::St, Some(Arg::Reg(n)), _) => v.st = *n,
            (Role::Sys(_), Some(Arg::Reg(n)), _) => v.sreg = *n,
            (Role::Str(d), Some(Arg::Mem(m)), _) => {
                v.asize = if m.a32 { 32 } else if m.a16 { 16 } else { 0 };
                if *d == 0 {
                    v.seg = m.seg.map_or(0, |s| s + 1);
                }
            }
            _ => return p.fail(format!("{op}: 第 {} 个操作数不合", i + 1)),
        }
    }
    if d.ext.mask != 0 {
        let k = Kreg { num: Some(d.ext.mask) };
        v.mask = Some(p.read_reg(ssa, k.unit(), k.to_type()));
        if !d.ext.zero && roles.first() == Some(&Role::Def)
            && let (Some(Arg::Reg(n)), Some(c)) = (d.ops.first(), d.ext.cls.first())
            && let Some((ty, unit)) = reg_of(*c, *n)
        {
            v.merge = Some(p.read_reg(ssa, unit, ty));
        }
    }
    for (c, n) in flags.uses {
        let Some((ty, unit)) = reg_of(*c, *n) else { return p.fail(format!("{op}: 隐式读的寄存器不对")) };
        v.uses.push(p.read_reg(ssa, unit, ty));
    }
    for (c, n) in flags.defs {
        let Some((ty, unit)) = reg_of(*c, *n) else { return p.fail(format!("{op}: 隐式写的寄存器不对")) };
        v.defs.push(ty);
        written.push(unit);
    }
    if flags.read {
        v.uses.push(p.read_reg(ssa, EFLAGS_UNIT, Eflags.to_type()));
    }
    if flags.write {
        v.defs.push(Eflags.to_type());
        written.push(EFLAGS_UNIT);
    }
    if flags.kwb {
        if d.ext.mask == 0 {
            return p.fail(format!("{op}: 须带写掩码"));
        }
        let k = Kreg { num: Some(d.ext.mask) };
        v.defs.push(k.to_type());
        written.push(k.unit());
    }
    // 内存宽度能由寄存器定（不写宽度时编码取同一行）就不记。比照编码时 [`args`] 给的类：立即数一律是 `Ib`
    // （行里的 `imm16` / `imm32` 不算数，否则 `sub word ptr [m], 1` 会以为只有 16 位的行合用，丢掉 msize 后编码 / 打印取了 32 位的行）
    if v.msize != 0 {
        let mut cls = d.ext.cls.clone();
        for c in &mut cls {
            match c {
                Opnd::M(_) => *c = Opnd::M(0),
                Opnd::B(..) => *c = Opnd::B(0, 0),
                Opnd::I(_) => *c = Opnd::Ib,
                _ => {}
            }
        }
        let a = Args { size: d.size, ops: d.ops.clone(), ext: Ext { cls, ..d.ext.clone() }, ..Args::default() };
        if choose(rows, &a, op).is_ok_and(|j| rows[j].ops == rows[d.row].ops) {
            v.msize = 0;
        }
    }
    for u in written {
        p.def_reg(Some(u));
    }
    Ok(v)
}
