//! 指针的用处（SPEC 12.17.2 `uses_of`）：从一个指针出发，经 `getelementptr` 往下，列出每一处用到它的 op、相对出发点的
//! 字节偏移（常量偏移算得出时）和用法。逃逸分析、只写的 alloca、`llvm-sroa` 的切片、常量复制消除都读这一份。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attribute, IdSet, OpId, Type, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::SsaCfg;

use super::layout::{gep_offset_of, DataLayout};
use crate::consts::ConstQuery;

/// 一处用处的用法
#[derive(Debug, Clone)]
pub(crate) enum UseKind {
    /// 作地址读出类型 `ty`
    Load { ty: Type<'static>, volatile: bool },
    /// 作地址写进类型 `ty` 的值
    Store { ty: Type<'static>, volatile: bool },
    /// 复制（`memcpy` / `memmove`，内建或调用同名库函数）：这一边是目的（`dst`）还是源，另一边 `other`，长度 `len`；
    /// `call` 为调用库函数且返回值有人用
    Copy { dst: bool, other: ValueId, len: ValueId, volatile: bool, moved: bool, call: bool },
    /// 填充（`memset`）：字节（`Err` 为值）、长度；`call` 同上
    Set { val: Result<u8, ValueId>, len: ValueId, volatile: bool, call: bool },
    /// `lifetime.start` / `lifetime.end`
    Lifetime,
    /// 派生地址（`getelementptr` 的基址），接着往下列它的用处
    Gep,
    /// 别的：指针被当作值存走、传给调用、比较、转整数……（地址逃逸）
    Other,
}

/// 一处用处
#[derive(Debug, Clone)]
pub(crate) struct PtrUse {
    pub(crate) op: OpId,
    /// 用到的那个值（出发点或派生地址）
    pub(crate) ptr: ValueId,
    /// 相对出发点的字节偏移；经过下标不是常量的 `getelementptr` 后为 `None`
    pub(crate) off: Option<i64>,
    pub(crate) kind: UseKind,
}

fn volatile(a: &Attribute<'_>) -> bool {
    a.as_bool() != Some(false)
}

/// 调用名为 `name` 的库函数（不带 `nobuiltins` 等）时的实参
pub(crate) fn libc_args<'s>(c: &'s llvm::CallOp, name: &str) -> Option<&'s [ValueId]> {
    let Some(Attribute::SymbolRef(path)) = &c.callee else { return None };
    let [n] = &path[..] else { return None };
    (&**n == name && c.nobuiltins.is_none() && c.var_callee_type.is_none() && c.op_bundle_operands.is_empty()).then_some(&c.callee_operands[..])
}

/// `o` 对值 `v` 的用法
fn kind_of(ssa: &SsaCfg<'_>, o: OpId, v: ValueId) -> UseKind {
    let op = ssa.op(o);
    let used = || op.results().iter().any(|&r| ssa.value(r).has_uses());
    // 读 / 写：按名字认、只读出 volatile / 原子两个字段、按位置取操作数（读 [地址]，写 [值, 地址]），不 get 出整个结构体
    // （统筹采样 regex_lite release：uses_of 里 LoadOp / StoreOp::from_op 约 140 样本，大半是复制别名域等属性）
    let is_load = op.is::<llvm::LoadOp>();
    if is_load || op.is::<llvm::StoreOp>() {
        if let Some(volatile) = ordered_flag(op.data(), ssa.interners(), if is_load { LOAD_FLAGS } else { STORE_FLAGS }) {
            if is_load {
                return UseKind::Load { ty: mlircontext::IntoStatic::into_static(ssa.value(op.result(0)).ty().clone()), volatile };
            }
            if let &[value, addr] = op.operands() {
                if addr == v && value != v {
                    return UseKind::Store { ty: mlircontext::IntoStatic::into_static(ssa.value(value).ty().clone()), volatile };
                }
                return UseKind::Other;
            }
        }
    }
    if let Some(l) = op.get::<llvm::LoadOp>() {
        return UseKind::Load { ty: ssa.interners().legacy_type(l.res).clone(), volatile: l.volatile_ || l.ordering.is_some() };
    }
    if let Some(s) = op.get::<llvm::StoreOp>() {
        if s.addr == v && s.value != v {
            return UseKind::Store { ty: mlircontext::IntoStatic::into_static(ssa.value(s.value).ty().clone()), volatile: s.volatile_ || s.ordering.is_some() };
        }
        return UseKind::Other;
    }
    // GEP 只要基址与动态下标：按字段直接读，不转整个结构体
    if let Some(base) = llvm::GEPOp::base_of(ssa, o) {
        let dynamic = llvm::GEPOp::dynamic_indices_of(ssa, o).unwrap_or(&[]);
        return if base == v && !dynamic.contains(&v) { UseKind::Gep } else { UseKind::Other };
    }
    if op.is::<llvm::LifetimeStartOp>() || op.is::<llvm::LifetimeEndOp>() {
        return UseKind::Lifetime;
    }
    let copy = |d: ValueId, s: ValueId, len: ValueId, vol: bool, moved: bool, call: bool| {
        if d == s {
            UseKind::Other
        } else {
            UseKind::Copy { dst: d == v, other: if d == v { s } else { d }, len, volatile: vol, moved, call }
        }
    };
    if let Some(m) = op.get::<llvm::MemcpyOp>() {
        return copy(m.dst, m.src, m.len, volatile(&m.is_volatile), false, false);
    }
    if let Some(m) = op.get::<llvm::MemmoveOp>() {
        return copy(m.dst, m.src, m.len, volatile(&m.is_volatile), true, false);
    }
    if let Some(m) = op.get::<llvm::MemsetOp>() {
        return if m.dst == v && m.val != v { UseKind::Set { val: Err(m.val), len: m.len, volatile: volatile(&m.is_volatile), call: false } } else { UseKind::Other };
    }
    // 只有调用这三个库函数时才要整个结构体（带的属性多，转一次很贵）
    let libc = |a: &Attribute<'_>| matches!(a, Attribute::SymbolRef(p) if matches!(&p[..], [n] if matches!(&**n, "memcpy" | "memmove" | "memset")));
    if llvm::CallOp::callee_of(ssa, o).is_some_and(libc)
        && let Some(c) = op.get::<llvm::CallOp>()
    {
        for (name, moved) in [("memcpy", false), ("memmove", true)] {
            if let Some(&[d, s, n]) = libc_args(&c, name) {
                return copy(d, s, n, false, moved, used());
            }
        }
        if let Some(&[d, b, n]) = libc_args(&c, "memset") {
            // C 库的 `memset` 的字节是 `int`：只收常量
            let val = ssa.const_int(b).and_then(|x| u8::try_from(x.trunc(8).unsigned()).ok());
            return match val {
                Some(byte) if d == v => UseKind::Set { val: Ok(byte), len: n, volatile: false, call: used() },
                _ => UseKind::Other,
            };
        }
    }
    UseKind::Other
}

/// 一个 property：（槽位表里的下标，properties 里的序号）
type PropSlot = (usize, usize);

/// 读、写 op 的 `volatile_` 与 `ordering`（编译期从槽位表算好，用时不按名字找）
const LOAD_FLAGS: (&[mlircontext::Slot], PropSlot, PropSlot) = flag_slots(<llvm::LoadOp as mlircontext::Op<'static>>::SLOTS);
const STORE_FLAGS: (&[mlircontext::Slot], PropSlot, PropSlot) = flag_slots(<llvm::StoreOp as mlircontext::Op<'static>>::SLOTS);

const fn flag_slots(slots: &'static [mlircontext::Slot]) -> (&'static [mlircontext::Slot], PropSlot, PropSlot) {
    (slots, prop_slot(slots, "volatile_"), prop_slot(slots, "ordering"))
}

/// 名为 `name` 的 property；没有时编译不过
const fn prop_slot(slots: &[mlircontext::Slot], name: &str) -> PropSlot {
    let (mut i, mut k) = (0, 0);
    while i < slots.len() {
        if slots[i].part.is_none() {
            if same(slots[i].name.as_bytes(), name.as_bytes()) {
                return (i, k);
            }
            k += 1;
        }
        i += 1;
    }
    panic!("槽位表里没有这个 property")
}

const fn same(a: &[u8], b: &[u8]) -> bool {
    let mut i = 0;
    while i < a.len() && i < b.len() && a[i] == b[i] {
        i += 1;
    }
    i == a.len() && i == b.len()
}

/// 读 / 写 op 是 volatile 或原子（同 get 出结构体后的 `volatile_ || ordering.is_some()`）：按序号只读出这两个字段；
/// 读不出时为 `None`（调用方退回 get）
fn ordered_flag(d: &mlircontext::Operation<'_>, itn: &mlircontext::Interners, (slots, vol, ord): (&[mlircontext::Slot], PropSlot, PropSlot)) -> Option<bool> {
    // property 缺席时看同名的可丢弃属性（多数 op 没有可丢弃属性）
    let read = |(i, k): PropSlot| d.prop_at(k).map(|a| itn.legacy_attr(a)).or_else(|| if d.attrs().is_empty() { None } else { d.attr(itn, slots[i].name) });
    let vol = <bool as mlirformat::PropValue>::from_attr(read(vol), &slots[vol.0]).ok()?;
    let ord = <Option<llvm::AtomicOrdering> as mlirformat::PropValue>::from_attr(read(ord), &slots[ord.0]).ok()?;
    Some(vol || ord.is_some())
}

/// 指针 `p` 派生出的全部用处（`getelementptr` 在它的用处之前出现）；偏移按布局 `l` 算
pub(crate) fn uses_of(ssa: &SsaCfg<'_>, p: ValueId, l: &dyn DataLayout) -> Vec<PtrUse> {
    let mut out = Vec::new();
    let mut work = vec![(p, Some(0i64))];
    // 走不到的块里的 `getelementptr` 环：每个派生地址只展开一次
    let mut seen: IdSet<ValueId> = IdSet::default();
    while let Some((v, off)) = work.pop() {
        if !seen.insert(v) {
            continue;
        }
        for u in ssa.value(v).uses() {
            let kind = kind_of(ssa, u.op, v);
            if let UseKind::Gep = kind {
                let d = off.and_then(|o| o.checked_add(gep_offset_of(ssa, u.op, l)?));
                work.push((ssa.op(u.op).result(0), d));
            }
            out.push(PtrUse { op: u.op, ptr: v, off, kind });
        }
    }
    out
}

/// `p` 落在哪个 `llvm.alloca` 上（往上越过下标全是常量的 `getelementptr`）
pub(crate) fn root_alloca(ssa: &SsaCfg<'_>, mut p: ValueId) -> Option<OpId> {
    for _ in 0..super::MAX_CHAIN {
        let d = ssa.value(p).defining_op()?;
        if ssa.op(d).is::<llvm::AllocaOp>() {
            return Some(d);
        }
        let base = llvm::GEPOp::base_of(ssa, d)?;
        if !llvm::GEPOp::dynamic_indices_of(ssa, d)?.is_empty() {
            return None;
        }
        p = base;
    }
    None
}
