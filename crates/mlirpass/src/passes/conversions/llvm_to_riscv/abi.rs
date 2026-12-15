//! RISC-V 调用约定（psABI 的标量部分）：实参、返回值放在哪。不是 pass。
//!
//! - 整数依次放 `a0`–`a7`，用完放栈上（每个占 XLEN/8 字节）。两倍 XLEN 宽的整数占两个位置（低半在前）：只剩
//!   `a7` 时低半在 `a7`、高半在栈上；整个在栈上时按两倍 XLEN 对齐。变参里的这种整数放在对齐的一对寄存器里
//!   （从偶数号开始，跳过一个）。
//! - 浮点（不比 FLEN 宽、不是变参）依次放 `fa0`–`fa7`；浮点寄存器用完、比 FLEN 宽（ilp32 / ilp32f 的 `f64`…）
//!   或是变参的，按同样大小的整数传：RV64 一个整数寄存器（[`ArgLoc::FInX`]），RV32 的 `f64` 同两倍 XLEN 宽的
//!   整数（两个位置，[`f64_to_pair`] / [`pair_to_f64`] 经栈上的临时槽搬）。
//! - 返回值同第一个实参的分法，只用 `a0`/`a1`、`fa0`/`fa1`，不上栈。聚合的返回值按叶子（标量字段）分；放不下的
//!   降级（同 LLVM 的 sret demotion）：调用方在帧里备好地址，作隐藏的第一个参数（`a0`）传进去，被调方把各叶子存到
//!   那里，不返回值。
//! - 变参函数：进入时把没被固定参数用掉的 `a<k>`–`a7` 存到紧挨着传进来的栈上实参的下面（帧的最顶上），
//!   `va_start` 得到第一个变参的地址（[`va_start_offset`]）。

use crate::passes::RvXlen;
use alloc::vec::Vec;

use mlircontext::ValueId;
use mlirformat::SsaCfg;
use mlirformat::dialects::riscv::{self, Lo12};

use super::super::llvm_lower::Ty;
use super::emit::{Class, Emit, fits12};

/// 浮点调用约定：浮点实参 / 返回值放浮点寄存器的最大宽度（FLEN）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FloatAbi {
    /// 不用浮点寄存器传参（ilp32 / lp64）
    Soft,
    /// `f32` 放浮点寄存器（ilp32f / lp64f）
    Single,
    /// `f32`、`f64` 放浮点寄存器（ilp32d / lp64d）
    #[default]
    Double,
}

/// 调用约定：寄存器宽（`X`）+ 浮点约定
pub(in super::super) struct Conv<X> {
    pub(in super::super) _x: core::marker::PhantomData<fn() -> X>,
    pub(in super::super) float: FloatAbi,
}

impl<X> Clone for Conv<X> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<X> Copy for Conv<X> {}

impl<X: RvXlen> Conv<X> {
    /// 浮点约定 `float`（寄存器宽是 `X`）
    pub(in super::super) const fn new(float: FloatAbi) -> Self {
        Self { _x: core::marker::PhantomData, float }
    }

    /// 浮点类 `c` 能不能放浮点寄存器
    const fn in_fpr(self, c: Class) -> bool {
        match (c, self.float) {
            (Class::F32, FloatAbi::Single | FloatAbi::Double) => true,
            (Class::F64, FloatAbi::Double) => true,
            _ => false,
        }
    }
}

/// 一个实参（的一部分）放在哪
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in super::super) enum ArgLoc {
    /// 整数寄存器 `x<n>`
    X(u8),
    /// 浮点寄存器 `f<n>`
    F(u8),
    /// 浮点数按位放进整数寄存器 `x<n>`
    FInX(u8),
    /// 栈上：调用时 `sp` 起的字节偏移
    Stack(i64),
}

/// 参数寄存器的个数（`a0`–`a7`、`fa0`–`fa7`）
pub(in super::super) const ARG_REGS: u8 = 8;

/// 返回值寄存器的个数（`a0`/`a1`、`fa0`/`fa1`）
pub(in super::super) const RET_REGS: u8 = 2;

/// 各值（`vals[i]` 是第 i 个值的各部分，见 [`Class::parts`]）的位置：每个值一组，同它的部分一一对应；RV32 按整数
/// 传的 `f64` 一个部分占两个位置。`regs` 是整数、浮点寄存器各有几个；下标 ≥ `fixed` 的是变参。要上栈而
/// `stack` 为假（返回值）时为 `None`
pub(in super::super) fn assign<X: RvXlen>(cc: Conv<X>, vals: &[Vec<Class>], regs: u8, fixed: usize, stack: bool) -> Option<Vec<Vec<ArgLoc>>> {
    assign_used(cc, vals, regs, fixed, stack).map(|(locs, _, _)| locs)
}

/// 同 [`assign`]，另返回用掉的整数寄存器个数与栈上的字节数
fn assign_used<X: RvXlen>(cc: Conv<X>, vals: &[Vec<Class>], regs: u8, fixed: usize, stack: bool) -> Option<(Vec<Vec<ArgLoc>>, u8, i64)> {
    let slot = i64::from(X::BITS / 8);
    let (mut xi, mut fi, mut sp) = (0u8, 0u8, 0i64);
    let mut on_stack = |size: i64, align: i64| -> Option<i64> {
        if !stack {
            return None;
        }
        sp = (sp + align - 1) / align * align;
        sp += size;
        Some(sp - size)
    };
    let mut out = Vec::with_capacity(vals.len());
    for (i, parts) in vals.iter().enumerate() {
        let variadic = i >= fixed;
        let locs = match parts[..] {
            [c @ (Class::F32 | Class::F64)] if !variadic && cc.in_fpr(c) && fi < regs => {
                fi += 1;
                alloc::vec![ArgLoc::F(9 + fi)]
            }
            // 按整数传的浮点：放得进一个通用寄存器的（RV64 的 f32 / f64，RV32 的 f32）
            [c @ (Class::F32 | Class::F64)] if c == Class::F32 || 64 <= X::BITS => {
                if xi < regs {
                    xi += 1;
                    alloc::vec![ArgLoc::FInX(9 + xi)]
                } else {
                    alloc::vec![ArgLoc::Stack(on_stack(slot, slot)?)]
                }
            }
            // 半精度：硬浮点约定放浮点寄存器（NaN-boxing），否则同整数
            [Class::H] if !variadic && cc.float != FloatAbi::Soft && fi < regs => {
                fi += 1;
                alloc::vec![ArgLoc::F(9 + fi)]
            }
            [Class::X(_) | Class::H] => {
                if xi < regs {
                    xi += 1;
                    alloc::vec![ArgLoc::X(9 + xi)]
                } else {
                    alloc::vec![ArgLoc::Stack(on_stack(slot, slot)?)]
                }
            }
            // 两倍 XLEN 宽：整数对，或 RV32 按整数传的 f64
            [Class::X(_), Class::X(_)] | [Class::F64] => {
                if variadic && xi % 2 == 1 && xi < regs {
                    xi += 1;
                }
                if xi + 2 <= regs {
                    xi += 2;
                    alloc::vec![ArgLoc::X(8 + xi), ArgLoc::X(9 + xi)]
                } else if xi + 1 == regs {
                    xi += 1;
                    alloc::vec![ArgLoc::X(9 + xi), ArgLoc::Stack(on_stack(slot, slot)?)]
                } else {
                    let at = on_stack(2 * slot, 2 * slot)?;
                    alloc::vec![ArgLoc::Stack(at), ArgLoc::Stack(at + slot)]
                }
            }
            _ => return None,
        };
        out.push(locs);
    }
    Some((out, xi, sp))
}

/// 布局类型 `t` 的标量占的寄存器（[`Class::parts`] 的同类）；聚合等为 `None`
pub(in super::super) fn ty_parts<X: mlirformat::dialects::riscv::Xlen>(t: &Ty) -> Option<Vec<Class>> {
    let xlen = X::BITS;
    match *t {
        Ty::Int(w) if w <= xlen => Some(alloc::vec![Class::X(w)]),
        Ty::Int(w) if w == 2 * xlen => Some(alloc::vec![Class::X(xlen), Class::X(xlen)]),
        Ty::Half => Some(alloc::vec![Class::H]),
        Ty::F32 => Some(alloc::vec![Class::F32]),
        Ty::F64 => Some(alloc::vec![Class::F64]),
        Ty::Ptr | Ty::Ptr32 => Some(alloc::vec![Class::X(xlen)]),
        _ => None,
    }
}

/// 聚合类型 `t` 的各叶子（标量）：（`extractvalue` / `insertvalue` 的位置，类型，字节偏移）；标量自己是一个叶子（位置为空）
pub(in super::super) fn leaves(t: &Ty) -> Vec<(Vec<i64>, Ty, u64)> {
    fn walk(t: &Ty, path: &mut Vec<i64>, off: u64, out: &mut Vec<(Vec<i64>, Ty, u64)>) {
        match t {
            Ty::Array(n, e) => {
                for i in 0..*n {
                    path.push(i as i64);
                    walk(e, path, off + i * e.size(), out);
                    path.pop();
                }
            }
            Ty::Struct { fields, .. } => {
                for (i, f) in fields.iter().enumerate() {
                    let fo = t.field_offset(i).unwrap_or(0);
                    path.push(i as i64);
                    walk(f, path, off + fo, out);
                    path.pop();
                }
            }
            t => out.push((path.clone(), t.clone(), off)),
        }
    }
    let mut out = Vec::new();
    walk(t, &mut Vec::new(), 0, &mut out);
    out
}

/// 聚合的返回值 `t` 放得进返回寄存器（各叶子按 [`assign`] 分）
pub(in super::super) fn ret_fits<X: RvXlen>(cc: Conv<X>, t: &Ty) -> bool {
    let parts: Option<Vec<Vec<Class>>> = leaves(t).iter().map(|(_, l, _)| ty_parts::<X>(l)).collect();
    parts.is_some_and(|p| assign(cc, &p, RET_REGS, usize::MAX, false).is_some())
}

/// llvm 函数类型的文字（`!llvm.func<R (P, ...)>` 尖括号里的部分）：（结果，各固定参数，是否变参）。结果 `void` 为 `None`
pub(in super::super) fn llvm_sig<X: RvXlen>(body: &str) -> Option<(Option<Ty>, Vec<Ty>, bool)> {
    let inner = body.trim().strip_prefix('<')?.strip_suffix('>')?;
    // 结果与参数表之间：顶层的第一个 `(`
    let mut depth = 0i32;
    let mut open = None;
    for (i, ch) in inner.char_indices() {
        match ch {
            '<' | '[' | '{' => depth += 1,
            '>' | ']' | '}' => depth -= 1,
            '(' if depth == 0 => {
                open = Some(i);
                break;
            }
            _ => {}
        }
    }
    let open = open?;
    let ret = inner[..open].trim();
    let ret = if ret == "void" { None } else { Some(of_text::<X>(ret)?) };
    let params = inner[open + 1..].trim().strip_suffix(')')?;
    let mut out = Vec::new();
    let mut variadic = false;
    let mut cur = alloc::string::String::new();
    depth = 0;
    for ch in params.chars().chain(core::iter::once(',')) {
        match ch {
            '<' | '(' | '[' | '{' => depth += 1,
            '>' | ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                let p = cur.trim();
                if p == "..." {
                    variadic = true;
                } else if !p.is_empty() {
                    out.push(of_text::<X>(p)?);
                }
                cur.clear();
                continue;
            }
            _ => {}
        }
        cur.push(ch);
    }
    Some((ret, out, variadic))
}

/// 类型文字（`i32`、`ptr`、`struct<(..)>`、`!llvm.array<..>`）按寄存器宽 `xlen` 的布局
fn of_text<X: RvXlen>(t: &str) -> Option<Ty> {
    let ty = Ty::parse(t.trim())?;
    Some(ty.with_ptr_bits(X::BITS))
}

/// 变参函数（固定参数的各部分 `fixed`，含隐藏的结果地址）里第一个变参相对进入时 sp 的偏移：固定参数没用完整数
/// 寄存器时是存剩下的 `a<k>`–`a7` 的区域的起点（负），否则是固定参数之后的栈上实参
pub(in super::super) fn va_start_offset<X: RvXlen>(cc: Conv<X>, fixed: &[Vec<Class>]) -> Option<i64> {
    let (_, xi, sp) = assign_used(cc, fixed, ARG_REGS, usize::MAX, true)?;
    Some(if xi < ARG_REGS { -i64::from(ARG_REGS - xi) * i64::from(X::BITS / 8) } else { sp })
}

/// 变参函数的入口：没被固定参数用掉的整数参数寄存器从几号起（`a<k>` 的 k）
pub(in super::super) fn va_first_reg<X: RvXlen>(cc: Conv<X>, fixed: &[Vec<Class>]) -> Option<u8> {
    assign_used(cc, fixed, ARG_REGS, usize::MAX, true).map(|(_, xi, _)| xi)
}

/// 函数里栈帧对象已占的字节数：`sp_in`（进入时的 sp）的使用者里最深的负偏移（`addi rd, sp_in, -k`，或
/// `add rd, sp_in, k` 而 `k` 是常量）
pub(in super::super) fn frame_depth(ssa: &SsaCfg<'_>, sp_in: ValueId) -> u64 {
    let mut deepest = 0i64;
    for u in ssa.value(sp_in).uses() {
        let off = if let Some(a) = ssa.op(u.op).get::<riscv::Addi>() {
            match a.imm {
                Lo12::Imm(k) => k,
                _ => 0,
            }
        } else if let Some(a) = ssa.op(u.op).get::<riscv::Add>() {
            let k = if a.rs1 == sp_in { a.rs2 } else { a.rs1 };
            li_value(ssa, k).unwrap_or(0)
        } else {
            0
        };
        deepest = deepest.min(off);
    }
    (-deepest) as u64
}

/// `li` 出来的常量（`lui` / `addi x0` / `lui` + `addi(w)`）
fn li_value(ssa: &SsaCfg<'_>, v: ValueId) -> Option<i64> {
    if let Some(l) = ssa.value(v).defining::<riscv::Lui>() {
        let riscv::Hi20::Imm(h) = l.imm else { return None };
        return Some(i64::from(((h << 12) as u32) as i32));
    }
    let (rs1, imm) = if let Some(a) = ssa.value(v).defining::<riscv::Addi>() {
        (a.rs1, a.imm)
    } else if let Some(a) = ssa.value(v).defining::<riscv::Addiw>() {
        (a.rs1, a.imm)
    } else {
        return None;
    };
    let Lo12::Imm(k) = imm else { return None };
    if riscv::Gpr::try_from(ssa.value(rs1).ty()) == Ok(riscv::Gpr::ZERO) {
        return Some(k);
    }
    Some(li_value(ssa, rs1)? + k)
}

/// 帧里新放一个 8 字节、8 字节对齐的临时槽（在已有帧对象之下），返回它的地址
fn scratch<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>) -> ValueId {
    let sp = e.live_in(riscv::Gpr::x(2));
    let off = (frame_depth(e.rw.ssa(), sp) + 8).div_ceil(8) * 8;
    let neg = -(off as i64);
    if fits12(neg) {
        e.addi(sp, neg)
    } else {
        let k = e.li(neg);
        e.add(sp, k)
    }
}

/// RV32：`f64` 的位搬进一对整数寄存器（低半，高半）：经栈上的临时槽
pub(in super::super) fn f64_to_pair<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, v: ValueId) -> (ValueId, ValueId) {
    let a = scratch(e);
    e.op(&riscv::Fsd { data: v, rs1: a, offset: Lo12::Imm(0) });
    let lo = e.v(&riscv::Lw { rs1: a, offset: Lo12::Imm(0), ..Default::default() });
    let hi = e.v(&riscv::Lw { rs1: a, offset: Lo12::Imm(4), ..Default::default() });
    (lo, hi)
}

/// RV32：一对整数寄存器（低半，高半）的位拼成 `f64`：经栈上的临时槽
pub(in super::super) fn pair_to_f64<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, lo: ValueId, hi: ValueId) -> ValueId {
    let a = scratch(e);
    e.op(&riscv::Sw { data: lo, rs1: a, offset: Lo12::Imm(0) });
    e.op(&riscv::Sw { data: hi, rs1: a, offset: Lo12::Imm(4) });
    e.v(&riscv::Fld { rs1: a, offset: Lo12::Imm(0), ..Default::default() })
}
