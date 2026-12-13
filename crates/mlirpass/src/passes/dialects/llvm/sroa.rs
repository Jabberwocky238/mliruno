//! `ScalarReplacementOfAggregates`（`llvm-sroa`，mliruno 专有；上游 mlir 的 `sroa` 按类型的字段拆，与这里不同）：把栈上的 `llvm.alloca` 按访问到的字节区间拆成若干小槽（同 LLVM 的 SROA：
//! 按切片分区，不按类型的字段拆），拆出来的槽多半能再被 `mem2reg` 提升成 SSA 值。
//!
//! 1. 收集：从 `alloca` 出发顺着常量偏移的 `getelementptr` 走，每个使用都要是下面之一，否则整个 `alloca` 不动：
//!    - 非 volatile、非原子的 `llvm.load` / `llvm.store`（标量类型；存进去的不能是槽的地址本身）——不可拆的切片；
//!    - 长度为常量的 `llvm.intr.memcpy` / `memmove` / `memset`，或调 C 库同名函数（结果没人用）——可拆的切片；
//!      复制的两边不能都在同一个 `alloca` 里。
//! 2. 分区：重叠的不可拆切片并成一块；其余只被可拆切片碰到的字节按块之间的空隙各成一段。都没碰到的字节不要。
//! 3. 每个分区一个新的 `alloca`（建在原来的位置）：分区里的读写都正好覆盖整个分区、类型能互相转换（同宽的整数 / 浮点 /
//!    指针，经 `bitcast` / `ptrtoint` / `inttoptr`）时用它们的类型（类型不一样时用同宽的整数），只被复制 / 填充碰到的
//!    1、2、4、8、16 字节的分区用同宽的整数；否则是字节数组，读写改成指向新槽内的偏移。
//! 4. 复制 / 填充按分区切开：整个覆盖有类型分区的复制换成一读一写（另一边按 1 字节对齐），常量字节的填充换成写常量；
//!    其余换成长度更短的 `llvm.intr.memcpy` / `memset`。
//! 5. 删掉原来的 `getelementptr` 与 `alloca`。整个 `alloca` 只有一个分区、拆了也不会更好的不动。拆出来的槽之间的复制
//!    会在下一轮里接着拆，pass 内反复做到不再变化。
//!
//! 指针的宽度不在 IR 里（没有数据布局），由选项 `ptr-bits` 给（缺省 64）。

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, Str, Type, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::{At, Exec, SsaCfg};

use super::super::super::conversions::{Build, LlvmTy, parse_int};
use crate::{Pass, PassCx, PassError};

/// 一个分区最多这么多字节（再大的 `alloca` 不拆：按字节记覆盖情况）
const MAX_BYTES: u64 = 1 << 16;

/// 反复拆的轮数上限
const MAX_ROUNDS: usize = 8;

/// `raw_constant_indices` 里表示"这一位用动态下标"的值（同 MLIR `GEPOp::kDynamicIndex`）
const DYNAMIC: i64 = i32::MIN as i64;

/// 栈上聚合的标量替换
pub struct ScalarReplacementOfAggregates {
    ptr_bits: u32,
}

impl Default for ScalarReplacementOfAggregates {
    fn default() -> Self {
        Self { ptr_bits: 64 }
    }
}

impl ScalarReplacementOfAggregates {
    /// 指针 64 位
    pub fn new() -> Self {
        Self::default()
    }

    /// 指针的宽度（32 或 64）
    pub fn ptr_bits(mut self, bits: u32) -> Self {
        self.ptr_bits = bits;
        self
    }
}

impl Pass for ScalarReplacementOfAggregates {
    fn name(&self) -> &str {
        "llvm-sroa"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        drop_lifetimes(ssa, op);
        for _ in 0..MAX_ROUNDS {
            presplit(cx, ssa, op);
            let allocas: Vec<OpId> = ssa.op(op).preorder().skip(1).filter(|&o| ssa.op(o).is::<llvm::AllocaOp>()).collect();
            let mut changed = false;
            for a in allocas {
                if ssa.op(a).exists() {
                    changed |= self.split(cx, ssa, a);
                }
            }
            if !changed {
                break;
            }
        }
        Ok(())
    }
}

/// `p` 经常量偏移的 `getelementptr` 追到的 `llvm.alloca`
fn root_alloca(ssa: &SsaCfg<'_>, mut p: ValueId) -> Option<OpId> {
    loop {
        let d = ssa.value(p).defining_op()?;
        if ssa.op(d).is::<llvm::AllocaOp>() {
            return Some(d);
        }
        let g = ssa.op(d).get::<llvm::GEPOp>()?;
        if !g.dynamic_indices.is_empty() {
            return None;
        }
        p = g.base;
    }
}

/// 槽 `alloca`（经 gep）上有没有比 `bits` 位窄的读写
fn has_narrower(ssa: &SsaCfg<'_>, alloca: OpId, bits: u32) -> bool {
    let mut work = vec![ssa.op(alloca).result(0)];
    while let Some(v) = work.pop() {
        for u in ssa.value(v).uses() {
            let o = u.op;
            let width = |t: &Type<'_>| match t {
                Type::Integer { width, .. } => Some(*width),
                Type::Float(_) => Some(64),
                _ => None,
            };
            if ssa.op(o).get::<llvm::GEPOp>().is_some_and(|g| g.base == v) {
                work.push(ssa.op(o).result(0));
            } else if let Some(l) = ssa.op(o).get::<llvm::LoadOp>() {
                if width(&l.res).is_some_and(|w| w < bits) {
                    return true;
                }
            } else if let Some(st) = ssa.op(o).get::<llvm::StoreOp>() {
                if width(ssa.value(st.value).ty()).is_some_and(|w| w < bits) {
                    return true;
                }
            }
        }
    }
    false
}

/// 删掉落在 alloca 上的 `lifetime.start` / `lifetime.end`：它们也是槽的使用者，会挡住拆分与提升（LLVM 的 SROA 认得它们；
/// 这里的后端不做栈着色、选指令时本来就删掉，删掉总是安全的）
fn drop_lifetimes(ssa: &mut SsaCfg<'_>, root: OpId) {
    let marks: Vec<OpId> = ssa
        .op(root)
        .preorder()
        .filter(|&o| {
            let p = ssa.op(o).get::<llvm::LifetimeStartOp>().map(|l| l.ptr).or_else(|| ssa.op(o).get::<llvm::LifetimeEndOp>().map(|l| l.ptr));
            p.is_some_and(|p| root_alloca(ssa, p).is_some())
        })
        .collect();
    for o in marks {
        ssa.op_mut(o).erase();
    }
}

/// 预拆分（同 LLVM SROA 的 load / store 预拆分）：`i128` 及更宽的整数 load 只被一个 store 用、两边地址都落在
/// alloca 上、中间没有写内存、且某一边的槽上有更窄的读写时，换成等长的 `llvm.intr.memcpy`——复制是可拆的切片，
/// 接下来按两边各自的分区拆成窄的读写（否则整块读写跨过几个分区，槽就拆不开）
fn presplit(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId) {
    let loads: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<llvm::LoadOp>()).collect();
    for lo in loads {
        let Some(l) = ssa.op(lo).get::<llvm::LoadOp>() else { continue };
        let Type::Integer { width, .. } = l.res else { continue };
        if width < 128 || width % 8 != 0 || l.volatile_ || l.ordering.is_some() {
            continue;
        }
        let r = ssa.op(lo).result(0);
        let [u] = ssa.value(r).uses() else { continue };
        let so = u.op;
        let Some(st) = ssa.op(so).get::<llvm::StoreOp>() else { continue };
        if st.value != r || st.addr == r || st.volatile_ || st.ordering.is_some() || ssa.op(so).parent_block() != ssa.op(lo).parent_block() {
            continue;
        }
        let (Some(src), Some(dst)) = (root_alloca(ssa, l.addr), root_alloca(ssa, st.addr)) else { continue };
        if !has_narrower(ssa, src, width) && !has_narrower(ssa, dst, width) {
            continue;
        }
        // load 与 store 之间不能写内存
        let mut clean = true;
        let mut at = ssa.op(lo).next();
        while let Some(o) = at {
            if o == so {
                break;
            }
            let name = ssa.op(o).name();
            if name == "llvm.store" || name == "llvm.call" || name.starts_with("llvm.intr.mem") {
                clean = false;
                break;
            }
            at = ssa.op(o).next();
        }
        if !clean || at != Some(so) {
            continue;
        }
        let mut b = Build::new(ssa, cx.dialects());
        let n = int64(&mut b, i64::from(width / 8), At::Before(so));
        b.op(&llvm::MemcpyOp { dst: st.addr, src: l.addr, len: n, is_volatile: Attribute::Bool(false), ..Default::default() }, At::Before(so));
        ssa.op_mut(so).erase();
        ssa.op_mut(lo).erase();
    }
}

/// 槽的一个使用
#[derive(Debug, Clone)]
enum Access {
    /// 读：`op` 在偏移 `off` 读出类型 `ty`
    Load { op: OpId, off: u64, ty: Type<'static> },
    /// 写
    Store { op: OpId, off: u64, ty: Type<'static> },
    /// 复制：槽里 `[off, off+len)` 是目的（`dst`）或源，另一边是 `other`
    Copy { op: OpId, off: u64, len: u64, dst: bool, other: ValueId },
    /// 填充：字节 `byte`（常量）或 `val`（`i8` 值）
    Set { op: OpId, off: u64, len: u64, val: Fill },
}

/// 填充的字节
#[derive(Debug, Clone, Copy)]
enum Fill {
    Const(u8),
    Value(ValueId),
}

impl Access {
    fn op(&self) -> OpId {
        match *self {
            Self::Load { op, .. } | Self::Store { op, .. } | Self::Copy { op, .. } | Self::Set { op, .. } => op,
        }
    }

    /// 碰到的字节区间与可不可拆
    fn range(&self, bits: u32) -> Option<(u64, u64, bool)> {
        match self {
            Self::Load { off, ty, .. } | Self::Store { off, ty, .. } => Some((*off, off + LlvmTy::of_xlen(ty, bits)?.size(), false)),
            Self::Copy { off, len, .. } | Self::Set { off, len, .. } => Some((*off, off + len, true)),
        }
    }
}

/// 一个分区
#[derive(Debug, Clone)]
struct Part {
    start: u64,
    end: u64,
    /// 有类型的分区：读写都按它（否则是字节数组）
    ty: Option<Type<'static>>,
    /// 新的槽
    ptr: Option<ValueId>,
    /// 新槽的对齐
    align: u64,
}

/// 整数常量（`llvm.mlir.constant`）的值
fn const_int(ssa: &SsaCfg<'_>, v: ValueId) -> Option<i64> {
    let c = ssa.value(v).defining::<llvm::ConstantOp>()?;
    match &c.value {
        Attribute::Int { lit, .. } => parse_int(lit),
        _ => None,
    }
}

/// 属性是假（`false` / 0）
fn is_false(a: &Attribute<'_>) -> bool {
    match a {
        Attribute::Bool(b) => !b,
        Attribute::Int { lit, .. } => matches!(lit.trim(), "0" | "false"),
        _ => false,
    }
}

/// 对齐属性的值
fn align_of(a: &Option<Attribute<'_>>) -> Option<u64> {
    match a {
        Some(Attribute::Int { lit, .. }) => parse_int(lit).map(|x| x as u64),
        _ => None,
    }
}

/// 对齐属性
fn align_attr(a: u64) -> Option<Attribute<'static>> {
    Some(Attribute::Int { lit: Str::from(alloc::format!("{a}")), ty: Some(Type::int(64)) })
}

/// `x` 整除的最大 2 的幂（0 为无穷）
fn low_bit(x: u64) -> u64 {
    if x == 0 { u64::MAX } else { 1 << x.trailing_zeros() }
}

/// 调 C 库函数 `name` 的 `llvm.call`（直接调用）的实参
fn libc_args<'s>(c: &'s llvm::CallOp, name: &str) -> Option<&'s [ValueId]> {
    let Some(Attribute::SymbolRef(path)) = &c.callee else { return None };
    let last = path.last()?;
    (last.trim_matches('"') == name).then_some(&c.callee_operands[..])
}

/// `getelementptr` 的常量偏移（字节）；有非常量下标为 `None`
pub(super) fn gep_offset(ssa: &SsaCfg<'_>, g: &llvm::GEPOp, bits: u32) -> Option<i64> {
    let Attribute::Type(t) = &g.elem_type else { return None };
    let elem = LlvmTy::of_xlen(t, bits)?;
    let Attribute::DenseArray { values, .. } = &g.raw_constant_indices else { return None };
    let mut dynamic = g.dynamic_indices.iter();
    let mut off: i64 = 0;
    let mut cur = &elem;
    for (i, v) in values.iter().enumerate() {
        let mut k = parse_int(v)?;
        if k == DYNAMIC {
            k = const_int(ssa, *dynamic.next()?)?;
        }
        if i == 0 {
            off = off.checked_add(k.checked_mul(cur.size() as i64)?)?;
        } else if let LlvmTy::Struct { .. } = cur {
            off = off.checked_add(cur.field_offset(usize::try_from(k).ok()?)? as i64)?;
            cur = cur.element(Some(k as usize))?;
        } else {
            let next = cur.element(None)?;
            off = off.checked_add(k.checked_mul(next.size() as i64)?)?;
            cur = next;
        }
    }
    Some(off)
}

/// 标量类型的种类：整数（位宽）、浮点、指针
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Int(u32),
    Float,
    Ptr,
}

fn kind(t: &Type<'_>, bits: u32) -> Option<Kind> {
    match LlvmTy::of_xlen(t, bits)? {
        LlvmTy::Int(w) => Some(Kind::Int(w)),
        LlvmTy::Half | LlvmTy::F32 | LlvmTy::F64 => Some(Kind::Float),
        LlvmTy::Ptr | LlvmTy::Ptr32 => Some(Kind::Ptr),
        _ => None,
    }
}

/// 类型 `t` 能当作 `len` 字节的分区类型（与别的同宽标量互转）
fn fits(t: &Type<'_>, len: u64, bits: u32) -> bool {
    match kind(t, bits) {
        Some(Kind::Int(w)) => u64::from(w) == len * 8,
        Some(_) => LlvmTy::of_xlen(t, bits).is_some_and(|x| x.size() == len),
        None => false,
    }
}

impl ScalarReplacementOfAggregates {
    /// 收集槽 `slot`（`size` 字节）的全部使用与经过的 `getelementptr`；有不认识的使用为 `None`
    fn collect(&self, ssa: &SsaCfg<'_>, slot: ValueId, size: u64) -> Option<(Vec<Access>, Vec<OpId>)> {
        let bits = self.ptr_bits;
        let mut accs = Vec::new();
        let mut geps = Vec::new();
        let mut work = vec![(slot, 0i64)];
        while let Some((v, base)) = work.pop() {
            for u in ssa.value(v).uses() {
                let o = u.op;
                let at = |len: u64| -> Option<u64> {
                    let off = u64::try_from(base).ok()?;
                    (off.checked_add(len)? <= size).then_some(off)
                };
                if let Some(g) = ssa.op(o).get::<llvm::GEPOp>() {
                    if g.base != v || g.dynamic_indices.contains(&v) {
                        return None;
                    }
                    let d = gep_offset(ssa, &g, bits)?;
                    work.push((ssa.op(o).result(0), base.checked_add(d)?));
                    geps.push(o);
                } else if let Some(l) = ssa.op(o).get::<llvm::LoadOp>() {
                    if l.volatile_ || l.ordering.is_some() || l.addr != v {
                        return None;
                    }
                    let n = LlvmTy::of_xlen(&l.res, bits)?;
                    n.ir()?;
                    accs.push(Access::Load { op: o, off: at(n.size())?, ty: l.res.clone() });
                } else if let Some(s) = ssa.op(o).get::<llvm::StoreOp>() {
                    if s.volatile_ || s.ordering.is_some() || s.addr != v || s.value == v {
                        return None;
                    }
                    let ty = ssa.value(s.value).ty().clone();
                    let n = LlvmTy::of_xlen(&ty, bits)?;
                    n.ir()?;
                    accs.push(Access::Store { op: o, off: at(n.size())?, ty: mlircontext::IntoStatic::into_static(ty) });
                } else if let Some((dst, src, len)) = Self::copy(ssa, o) {
                    if dst == src {
                        return None;
                    }
                    let len = u64::try_from(const_int(ssa, len)?).ok()?;
                    let (is_dst, other) = if dst == v { (true, src) } else { (false, dst) };
                    accs.push(Access::Copy { op: o, off: at(len)?, len, dst: is_dst, other });
                } else if let Some((dst, val, len)) = Self::set(ssa, o) {
                    if dst != v || val == Err(v) {
                        return None;
                    }
                    let len = u64::try_from(const_int(ssa, len)?).ok()?;
                    let val = match val {
                        Ok(b) => Fill::Const(b),
                        Err(x) => match const_int(ssa, x) {
                            Some(b) => Fill::Const(b as u8),
                            None => Fill::Value(x),
                        },
                    };
                    accs.push(Access::Set { op: o, off: at(len)?, len, val });
                } else {
                    return None;
                }
            }
        }
        // 两边都在本槽里的复制
        let mut copies: Vec<OpId> = accs.iter().filter(|a| matches!(a, Access::Copy { .. })).map(Access::op).collect();
        copies.sort_unstable();
        if copies.windows(2).any(|w| w[0] == w[1]) {
            return None;
        }
        Some((accs, geps))
    }

    /// 复制（`memcpy` / `memmove`，intrinsic 或 C 库调用）：目的、源、长度
    fn copy(ssa: &SsaCfg<'_>, o: OpId) -> Option<(ValueId, ValueId, ValueId)> {
        if let Some(m) = ssa.op(o).get::<llvm::MemcpyOp>() {
            return is_false(&m.is_volatile).then_some((m.dst, m.src, m.len));
        }
        if let Some(m) = ssa.op(o).get::<llvm::MemmoveOp>() {
            return is_false(&m.is_volatile).then_some((m.dst, m.src, m.len));
        }
        let c = ssa.op(o).get::<llvm::CallOp>()?;
        let args = libc_args(&c, "memcpy").or_else(|| libc_args(&c, "memmove"))?;
        if args.len() != 3 || ssa.op(o).results().iter().any(|&r| ssa.value(r).has_uses()) {
            return None;
        }
        Some((args[0], args[1], args[2]))
    }

    /// 填充（`memset`）：目的、字节（`Err` 为 `i8` / `i32` 值，`Ok` 不会出现在这里）、长度
    fn set(ssa: &SsaCfg<'_>, o: OpId) -> Option<(ValueId, Result<u8, ValueId>, ValueId)> {
        if let Some(m) = ssa.op(o).get::<llvm::MemsetOp>() {
            return is_false(&m.is_volatile).then_some((m.dst, Err(m.val), m.len));
        }
        let c = ssa.op(o).get::<llvm::CallOp>()?;
        let args = libc_args(&c, "memset")?;
        if args.len() != 3 || ssa.op(o).results().iter().any(|&r| ssa.value(r).has_uses()) {
            return None;
        }
        // C 库的 `memset` 的字节是 `int`：只收常量
        let b = const_int(ssa, args[1])?;
        Some((args[0], Ok(b as u8), args[2]))
    }

    /// 分区：重叠的不可拆切片并块，其余被碰到的字节按块间的空隙成段
    fn partition(&self, accs: &[Access], size: u64) -> Option<Vec<Part>> {
        let mut fixed: Vec<(u64, u64)> = Vec::new();
        let mut covered = vec![false; size as usize];
        for a in accs {
            let (s, e, splittable) = a.range(self.ptr_bits)?;
            if !splittable && e > s {
                fixed.push((s, e));
            }
            for b in &mut covered[s as usize..e as usize] {
                *b = true;
            }
        }
        fixed.sort_unstable();
        let mut blocks: Vec<(u64, u64)> = Vec::new();
        for (s, e) in fixed {
            match blocks.last_mut() {
                Some(last) if s < last.1 => last.1 = last.1.max(e),
                _ => blocks.push((s, e)),
            }
        }
        let mut parts = Vec::new();
        let mut at = 0u64;
        let push_runs = |from: u64, to: u64, parts: &mut Vec<Part>| {
            let mut i = from;
            while i < to {
                if !covered[i as usize] {
                    i += 1;
                    continue;
                }
                let s = i;
                while i < to && covered[i as usize] {
                    i += 1;
                }
                parts.push(Part { start: s, end: i, ty: None, ptr: None, align: 1 });
            }
        };
        for &(s, e) in &blocks {
            push_runs(at, s, &mut parts);
            parts.push(Part { start: s, end: e, ty: None, ptr: None, align: 1 });
            at = e;
        }
        push_runs(at, size, &mut parts);
        // 分区的类型
        let bits = self.ptr_bits;
        for p in &mut parts {
            let len = p.end - p.start;
            let mut tys: Vec<&Type<'static>> = Vec::new();
            let mut exact = true;
            for a in accs {
                let (Access::Load { off, ty, .. } | Access::Store { off, ty, .. }) = a else { continue };
                let Some(n) = LlvmTy::of_xlen(ty, bits) else { return None };
                if *off >= p.end || off + n.size() <= p.start {
                    continue;
                }
                exact &= *off == p.start && off + n.size() == p.end && fits(ty, len, bits);
                tys.push(ty);
            }
            p.ty = if !exact {
                None
            } else if tys.is_empty() {
                matches!(len, 1 | 2 | 4 | 8 | 16).then(|| Type::int(len as u32 * 8))
            } else if tys.iter().all(|t| *t == tys[0]) {
                Some(tys[0].clone())
            } else {
                Some(Type::int(len as u32 * 8))
            };
        }
        Some(parts)
    }

    /// 拆 `alloca`；动了 IR 为真
    fn split(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, alloca: OpId) -> bool {
        let bits = self.ptr_bits;
        let Some(a) = ssa.op(alloca).get::<llvm::AllocaOp>() else { return false };
        if a.inalloca {
            return false;
        }
        let Attribute::Type(elem) = &a.elem_type else { return false };
        let (Some(n), Some(et)) = (const_int(ssa, a.array_size), LlvmTy::of_xlen(elem, bits)) else { return false };
        let Some(size) = u64::try_from(n).ok().and_then(|n| n.checked_mul(et.size())) else { return false };
        if size == 0 || size > MAX_BYTES {
            return false;
        }
        let slot = ssa.op(alloca).result(0);
        let Some((accs, geps)) = self.collect(ssa, slot, size) else { return false };
        let Some(mut parts) = self.partition(&accs, size) else { return false };
        // 拆了也不会更好：只有一个占满的分区，且没有类型可用，或槽本来就是这个类型、只被直接读写
        if let [p] = &parts[..]
            && p.start == 0
            && p.end == size
        {
            let direct = geps.is_empty() && accs.iter().all(|x| matches!(x, Access::Load { ty, .. } | Access::Store { ty, .. } if Some(ty) == p.ty.as_ref()));
            if p.ty.is_none() || (direct && n == 1 && Some(elem) == p.ty.as_ref()) {
                return false;
            }
        }

        let orig_align = align_of(&a.alignment).unwrap_or_else(|| et.align());
        let ptr_ty = mlircontext::IntoStatic::into_static(ssa.value(slot).ty().clone());
        let mut b = Build::new(ssa, cx.dialects());
        let here = At::Before(alloca);
        let one = b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from("1"), ty: Some(Type::int(64)) }, res: Type::int(64), ..Default::default() }, here);
        for p in &mut parts {
            let len = p.end - p.start;
            let t = p.ty.clone().unwrap_or_else(|| mlirformat::Cursor::fixed_type(&alloc::format!("!llvm.array<{len} x i8>")));
            p.align = orig_align.min(low_bit(p.start));
            p.ptr = Some(b.value(&llvm::AllocaOp { array_size: one, elem_type: Attribute::Type(t), alignment: align_attr(p.align), res: ptr_ty.clone(), ..Default::default() }, here));
        }

        for acc in &accs {
            match acc {
                Access::Load { op, off, ty } => {
                    let p = parts.iter().find(|p| p.start <= *off && *off < p.end).expect("读落在某个分区里");
                    let at = At::Before(*op);
                    let old = b.ssa.op(*op).get::<llvm::LoadOp>().expect("读");
                    if let Some(pt) = &p.ty {
                        let v = b.value(&llvm::LoadOp { addr: p.ptr.expect("新槽"), alignment: align_attr(p.align), res: pt.clone(), ..Default::default() }, at);
                        let v = convert(&mut b, v, pt, ty, bits, at);
                        b.ssa.op_mut(*op).replace(&[v]);
                    } else {
                        let (addr, al) = inside(&mut b, p, *off, at);
                        let al = align_of(&old.alignment).map_or(al, |x| x.min(al));
                        let new = llvm::LoadOp { addr, alignment: align_attr(al), ..old };
                        b.ssa.op_mut(*op).update(&new).expect("同一个 op");
                    }
                }
                Access::Store { op, off, ty } => {
                    let p = parts.iter().find(|p| p.start <= *off && *off < p.end).expect("写落在某个分区里");
                    let at = At::Before(*op);
                    let old = b.ssa.op(*op).get::<llvm::StoreOp>().expect("写");
                    if let Some(pt) = &p.ty {
                        let v = convert(&mut b, old.value, ty, pt, bits, at);
                        b.op(&llvm::StoreOp { value: v, addr: p.ptr.expect("新槽"), alignment: align_attr(p.align), ..Default::default() }, at);
                        b.ssa.op_mut(*op).erase();
                    } else {
                        let (addr, al) = inside(&mut b, p, *off, at);
                        let al = align_of(&old.alignment).map_or(al, |x| x.min(al));
                        let new = llvm::StoreOp { addr, alignment: align_attr(al), ..old };
                        b.ssa.op_mut(*op).update(&new).expect("同一个 op");
                    }
                }
                Access::Copy { op, off, len, dst, other } => {
                    let at = At::Before(*op);
                    for p in parts.iter().filter(|p| p.start < off + len && *off < p.end) {
                        let (s, e) = (p.start.max(*off), p.end.min(off + len));
                        let q = offset(&mut b, *other, s - off, at);
                        match &p.ty {
                            Some(pt) if (s, e) == (p.start, p.end) => {
                                let ptr = p.ptr.expect("新槽");
                                let (from, to, fa, ta) = if *dst { (q, ptr, 1, p.align) } else { (ptr, q, p.align, 1) };
                                let v = b.value(&llvm::LoadOp { addr: from, alignment: align_attr(fa), res: pt.clone(), ..Default::default() }, at);
                                b.op(&llvm::StoreOp { value: v, addr: to, alignment: align_attr(ta), ..Default::default() }, at);
                            }
                            _ => {
                                let (ours, _) = inside(&mut b, p, s, at);
                                let n = int64(&mut b, (e - s) as i64, at);
                                let (d, sr) = if *dst { (ours, q) } else { (q, ours) };
                                b.op(&llvm::MemcpyOp { dst: d, src: sr, len: n, is_volatile: Attribute::Bool(false), ..Default::default() }, at);
                            }
                        }
                    }
                    b.ssa.op_mut(*op).erase();
                }
                Access::Set { op, off, len, val } => {
                    let at = At::Before(*op);
                    for p in parts.iter().filter(|p| p.start < off + len && *off < p.end) {
                        let (s, e) = (p.start.max(*off), p.end.min(off + len));
                        let whole = (s, e) == (p.start, p.end);
                        let filled = match (&p.ty, val) {
                            (Some(pt), Fill::Const(c)) if whole => splat(&mut b, pt, *c, bits, at),
                            _ => None,
                        };
                        if let Some(v) = filled {
                            b.op(&llvm::StoreOp { value: v, addr: p.ptr.expect("新槽"), alignment: align_attr(p.align), ..Default::default() }, at);
                            continue;
                        }
                        let (ours, _) = inside(&mut b, p, s, at);
                        let n = int64(&mut b, (e - s) as i64, at);
                        let byte = match val {
                            Fill::Const(c) => b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{}", *c as i8)), ty: Some(Type::int(8)) }, res: Type::int(8), ..Default::default() }, at),
                            Fill::Value(x) => *x,
                        };
                        b.op(&llvm::MemsetOp { dst: ours, val: byte, len: n, is_volatile: Attribute::Bool(false), ..Default::default() }, at);
                    }
                    b.ssa.op_mut(*op).erase();
                }
            }
        }
        for &g in geps.iter().rev() {
            b.ssa.op_mut(g).erase();
        }
        let size_def = b.ssa.op(alloca).get::<llvm::AllocaOp>().map(|x| x.array_size);
        b.ssa.op_mut(alloca).erase();
        if let Some(c) = size_def.and_then(|v| (!b.ssa.value(v).has_uses()).then(|| b.ssa.value(v).defining_op()).flatten()) {
            b.ssa.op_mut(c).erase();
        }
        true
    }
}

/// `i64` 常量
fn int64(b: &mut Build<'_, '_>, v: i64, at: At) -> ValueId {
    b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{v}")), ty: Some(Type::int(64)) }, res: Type::int(64), ..Default::default() }, at)
}

/// 指针 `p` 加 `d` 字节
fn offset(b: &mut Build<'_, '_>, p: ValueId, d: u64, at: At) -> ValueId {
    if d == 0 {
        return p;
    }
    let res = b.ty(p);
    b.value(
        &llvm::GEPOp {
            base: p,
            raw_constant_indices: Attribute::DenseArray { ty: Type::int(32), values: alloc::vec![Str::from(alloc::format!("{d}"))].into_boxed_slice() },
            elem_type: Attribute::Type(Type::int(8)),
            res,
            ..Default::default()
        },
        at,
    )
}

/// 分区 `p` 里原偏移 `off` 处的地址与它的对齐
fn inside(b: &mut Build<'_, '_>, p: &Part, off: u64, at: At) -> (ValueId, u64) {
    let d = off - p.start;
    (offset(b, p.ptr.expect("新槽"), d, at), p.align.min(low_bit(d)))
}

/// 同宽标量之间的转换（整数 / 浮点 / 指针）
fn convert(b: &mut Build<'_, '_>, v: ValueId, from: &Type<'static>, to: &Type<'static>, bits: u32, at: At) -> ValueId {
    if from == to {
        return v;
    }
    let (Some(kf), Some(kt)) = (kind(from, bits), kind(to, bits)) else { return v };
    let size = LlvmTy::of_xlen(from, bits).map_or(0, |t| t.size());
    let int = Type::int(size as u32 * 8);
    match (kf, kt) {
        (Kind::Ptr, Kind::Int(_)) => b.value(&llvm::PtrToIntOp { arg: v, res: to.clone(), ..Default::default() }, at),
        (Kind::Int(_), Kind::Ptr) => b.value(&llvm::IntToPtrOp { arg: v, res: to.clone(), ..Default::default() }, at),
        (Kind::Ptr, Kind::Float) => {
            let i = b.value(&llvm::PtrToIntOp { arg: v, res: int.clone(), ..Default::default() }, at);
            b.value(&llvm::BitcastOp { arg: i, res: to.clone(), ..Default::default() }, at)
        }
        (Kind::Float, Kind::Ptr) => {
            let i = b.value(&llvm::BitcastOp { arg: v, res: int, ..Default::default() }, at);
            b.value(&llvm::IntToPtrOp { arg: i, res: to.clone(), ..Default::default() }, at)
        }
        _ => b.value(&llvm::BitcastOp { arg: v, res: to.clone(), ..Default::default() }, at),
    }
}

/// 全是字节 `c` 的 `t` 型常量；做不出（非零的指针等）为 `None`
fn splat(b: &mut Build<'_, '_>, t: &Type<'static>, c: u8, bits: u32, at: At) -> Option<ValueId> {
    let size = LlvmTy::of_xlen(t, bits)?.size();
    match kind(t, bits)? {
        Kind::Ptr => (c == 0).then(|| b.value(&llvm::ZeroOp { res: t.clone(), ..Default::default() }, at)),
        k => {
            if size > 8 && c != 0 && c != 0xff {
                return None;
            }
            let w = size as u32 * 8;
            let lit = if c == 0 {
                String::from("0")
            } else if c == 0xff {
                String::from("-1")
            } else {
                let mut x: u64 = 0;
                for _ in 0..size {
                    x = (x << 8) | u64::from(c);
                }
                let x = if w < 64 { ((x << (64 - w)) as i64) >> (64 - w) } else { x as i64 };
                alloc::format!("{x}")
            };
            let int = Type::int(w);
            let v = b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(lit), ty: Some(int.clone()) }, res: int.clone(), ..Default::default() }, at);
            Some(if matches!(k, Kind::Int(_)) { v } else { b.value(&llvm::BitcastOp { arg: v, res: t.clone(), ..Default::default() }, at) })
        }
    }
}
