//! instcombine 的内存规则（同 LLVM InstCombine 的 `isAllocSiteRemovable` 与"从未初始化的内存复制"）：
//!
//! - 只写不读的 `llvm.alloca`：经 `getelementptr` 的各个用处只有写（`store` 到它、`memset` / `memcpy` / `memmove` 的目的、
//!   `lifetime`），写全删掉，连同 `getelementptr` 与 `alloca` 本身。
//! - 从没写过的 `llvm.alloca` 复制出去的 `memcpy` / `memmove`：源对象的各个用处只有被复制（`memcpy` / `memmove` 的源、
//!   `lifetime`），复制的是未定义的字节，删掉这次复制（目的保留原内容，是对未定义值的细化）。
//!
//! - 常量长度 1 / 2 / 4 / 8 字节的 `memcpy` / `memmove`（内建，或调用同名的库函数）：换成一次同宽整数的
//!   `load` + `store`（对齐按 1；同 LLVM InstCombine 的 `SimplifyAnyMemTransfer` 与 LibCallSimplifier；按名字认库函数，
//!   pass 按函数并行跑看不到模块层的声明）；
//!   调用的结果（返回目的指针）换成目的指针。
//!
//! - 窄写拼宽读：同块里紧挨着的几次整数写恰好盖满一次整数读，读换成写入值的拼接，见 [`StoreForward`]。
//! - 读合并：`or` 树里 2 / 4 / 8 个相邻字节的 `zext(load i8) << 8j` 换成一次宽读（大端顺序再 `bswap`），见 [`LoadCombine`]。
//!
//! 都不碰 volatile 的访问。


use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, Str, Type, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::SsaCfg;

use crate::alias::{self, LlvmLayout, PtrUse, UseKind, P64};
use crate::{Rewriter, Rule, RuleTable};

/// 经它（或它派生的地址）的非易变的写：store、填充、作复制的目的（调用库函数且返回值有人用的不算）
fn is_write(u: &PtrUse) -> bool {
    matches!(u.kind, UseKind::Store { volatile: false, .. } | UseKind::Set { volatile: false, call: false, .. } | UseKind::Copy { dst: true, volatile: false, call: false, .. })
}

/// 只写不读的 `llvm.alloca`
struct WriteOnlyAlloca;

impl<'a> Rule<'a> for WriteOnlyAlloca {
    type Root = llvm::AllocaOp;

    fn rewrite(&self, _: &llvm::AllocaOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let uses = alias::uses_of(rw.ssa(), rw.ssa().op(op).result(0), &LlvmLayout::<P64>::new());
        if !uses.iter().all(|u| is_write(u) || matches!(u.kind, UseKind::Lifetime | UseKind::Gep)) {
            return false;
        }
        // 先删读写与 lifetime，再按先子后父删 getelementptr
        for u in uses.iter().filter(|u| !matches!(u.kind, UseKind::Gep)) {
            rw.erase(u.op);
        }
        for u in uses.iter().rev().filter(|u| matches!(u.kind, UseKind::Gep)) {
            rw.erase(u.op);
        }
        rw.erase(op);
        true
    }
}

/// 源对象从没写过（只被复制、`lifetime`）
fn never_written(ssa: &SsaCfg<'_>, src: ValueId) -> bool {
    let Some(base) = alias::root_alloca(ssa, src) else { return false };
    alias::uses_of(ssa, ssa.op(base).result(0), &LlvmLayout::<P64>::new())
        .iter()
        .all(|u| matches!(u.kind, UseKind::Copy { dst: false, volatile: false, call: false, .. } | UseKind::Lifetime | UseKind::Gep))
}

/// 从没写过的对象 `memcpy` 出去
struct CopyFromUninit;

impl<'a> Rule<'a> for CopyFromUninit {
    type Root = llvm::MemcpyOp;

    fn rewrite(&self, r: &llvm::MemcpyOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !(r.is_volatile.as_bool() == Some(false)) || !never_written(rw.ssa(), r.src) {
            return false;
        }
        rw.erase(op);
        true
    }
}

/// 从没写过的对象 `memmove` 出去
struct MoveFromUninit;

impl<'a> Rule<'a> for MoveFromUninit {
    type Root = llvm::MemmoveOp;

    fn rewrite(&self, r: &llvm::MemmoveOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !(r.is_volatile.as_bool() == Some(false)) || !never_written(rw.ssa(), r.src) {
            return false;
        }
        rw.erase(op);
        true
    }
}

/// 能换成一次整数访问的长度
fn small_len(ssa: &SsaCfg<'_>, len: ValueId) -> Option<u64> {
    super::instcombine::cint(ssa, len).filter(|n| matches!(n, 1 | 2 | 4 | 8))
}

/// 在 `op` 前建 `load iN src` + `store .., dst`
fn copy_once(rw: &mut Rewriter<'_, '_>, op: OpId, dst: ValueId, src: ValueId, n: u64) {
    let one = || Some(Attribute::Int { lit: Str::from("1"), ty: Some(Type::int(64)) });
    let ty = Type::int(8 * n as u32);
    let v = rw.create_value(&llvm::LoadOp { addr: src, alignment: one(), res: ty, ..Default::default() }, op);
    rw.create(&llvm::StoreOp { value: v, addr: dst, alignment: one(), ..Default::default() }, op);
}

/// 小的 `memcpy`
struct SmallMemcpy;

impl<'a> Rule<'a> for SmallMemcpy {
    type Root = llvm::MemcpyOp;

    fn rewrite(&self, r: &llvm::MemcpyOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(n) = small_len(rw.ssa(), r.len).filter(|_| r.is_volatile.as_bool() == Some(false)) else { return false };
        copy_once(rw, op, r.dst, r.src, n);
        rw.erase(op);
        true
    }
}

/// 小的 `memmove`（先读后写，重叠也对）
struct SmallMemmove;

impl<'a> Rule<'a> for SmallMemmove {
    type Root = llvm::MemmoveOp;

    fn rewrite(&self, r: &llvm::MemmoveOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(n) = small_len(rw.ssa(), r.len).filter(|_| r.is_volatile.as_bool() == Some(false)) else { return false };
        copy_once(rw, op, r.dst, r.src, n);
        rw.erase(op);
        true
    }
}

/// `llvm.call @memcpy / @memmove(dst, src, n)`：按名字当库函数（同 LLVM 的 TargetLibraryInfo；调用带 `nobuiltins` 时不动）
struct SmallCopyCall;

impl<'a> Rule<'a> for SmallCopyCall {
    type Root = llvm::CallOp;

    fn rewrite(&self, r: &llvm::CallOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Some(&[dst, src, len]) = alias::libc_args(r, "memcpy").or_else(|| alias::libc_args(r, "memmove")) else { return false };
        let Some(n) = small_len(ssa, len) else { return false };
        copy_once(rw, op, dst, src, n);
        let results = rw.ssa().op(op).results().to_vec();
        if results.len() == 1 && *rw.ssa().value(results[0]).ty() == *rw.ssa().value(dst).ty() {
            rw.replace(op, &[dst]);
        } else if results.is_empty() {
            rw.erase(op);
        } else {
            return false;
        }
        true
    }
}

/// 读合并（同 LLVM InstCombine / AggressiveInstCombine 的 load combine）：`or` 树里 N（2 / 4 / 8）个
/// `zext(load i8 p + k) << 8j`，字节地址连续、同一块里、中间没有写内存的 op：
/// 移位按地址递增（小端）→ 一次 `load iN`；按地址递减（大端，`from_be_bytes`）→ `load iN` + `llvm.intr.bswap`；结果更宽再 `zext`
struct LoadCombine;

/// `or` 树的叶子（只穿过本身没有别处用到的内层 `or`）
fn or_leaves(ssa: &SsaCfg<'_>, v: ValueId, out: &mut Vec<ValueId>) {
    match ssa.value(v).defining::<llvm::OrOp>() {
        Some(o) if ssa.value(v).uses().len() == 1 => {
            or_leaves(ssa, o.lhs, out);
            or_leaves(ssa, o.rhs, out);
        }
        _ => out.push(v),
    }
}

/// 叶子 `zext(load i8 p) << s`（`s` 可为 0）：（读的 op，地址基址，偏移，移位）
fn byte_leaf(ssa: &SsaCfg<'_>, v: ValueId) -> Option<(OpId, ValueId, i64, u64)> {
    let (x, s) = match ssa.value(v).defining::<llvm::ShlOp>() {
        Some(sh) => (sh.lhs, super::instcombine::cint(ssa, sh.rhs)?),
        None => (v, 0),
    };
    let z = ssa.value(x).defining::<llvm::ZExtOp>()?;
    let lop = ssa.value(z.arg).defining_op()?;
    let l = ssa.op(lop).get::<llvm::LoadOp>()?;
    if l.res != Type::int(8) || l.volatile_ || l.ordering.is_some_and(|o| o != llvm::AtomicOrdering::NotAtomic) {
        return None;
    }
    let (base, off) = alias::decompose(ssa, l.addr);
    Some((lop, base, off, s))
}

/// `a` 是只经 `getelementptr` 当读写地址用、地址本身没被存出去也没传给别处的 `llvm.alloca`（别的指针不可能指进它）
fn private_alloca(ssa: &SsaCfg<'_>, a: ValueId) -> bool {
    if ssa.value(a).defining::<llvm::AllocaOp>().is_none() {
        return false;
    }
    let mut work = alloc::vec![a];
    let mut seen = 0usize;
    while let Some(v) = work.pop() {
        seen += 1;
        if seen > 64 {
            return false;
        }
        for u in ssa.value(v).uses() {
            let x = ssa.op(u.op);
            if let Some(g) = x.get::<llvm::GEPOp>() {
                if g.base == v {
                    work.extend(x.results().iter().copied());
                    continue;
                }
                return false;
            }
            if x.get::<llvm::LoadOp>().is_some_and(|l| l.addr == v) || x.get::<llvm::StoreOp>().is_some_and(|st| st.addr == v && st.value != v) {
                continue;
            }
            return false;
        }
    }
    true
}

/// 块里 `from` 到 `to`（都含）之间有没有可能写到基址 `base` 所指对象的 op（写进别的私有 `alloca` 的不算）
fn writes_between(ssa: &SsaCfg<'_>, from: OpId, to: OpId, base: ValueId) -> bool {
    let Some(b) = ssa.op(to).parent_block() else { return true };
    let mut on = false;
    for o in ssa.block(b).ops() {
        on |= o == from;
        if on {
            if let Some(st) = ssa.op(o).get::<llvm::StoreOp>() {
                let (sb, _) = alias::decompose(ssa, st.addr);
                if sb != base && private_alloca(ssa, sb) && !st.volatile_ {
                    if o == to {
                        return false;
                    }
                    continue;
                }
            }
            let n = ssa.op(o).name();
            if n == "llvm.store" || n == "llvm.call" || n == "llvm.invoke" || n == "llvm.inline_asm" || n == "llvm.atomicrmw" || n == "llvm.cmpxchg" || n == "llvm.fence" || n.starts_with("llvm.intr.mem") || n.starts_with("llvm.intr.lifetime") {
                return true;
            }
        }
        if o == to {
            return !on;
        }
    }
    true
}

impl<'a> Rule<'a> for LoadCombine {
    type Root = llvm::OrOp;

    fn rewrite(&self, r: &llvm::OrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let res = ssa.op(op).results()[0];
        // 外层还有 `or` 时留给外层合
        if ssa.value(res).uses().iter().any(|u| ssa.op(u.op).is::<llvm::OrOp>()) {
            return false;
        }
        let Some(w) = r.res.int_width().map(|(w, _)| w) else { return false };
        let mut leaves = Vec::new();
        or_leaves(ssa, r.lhs, &mut leaves);
        or_leaves(ssa, r.rhs, &mut leaves);
        let n = leaves.len();
        if !matches!(n, 2 | 4 | 8) || u32::try_from(8 * n).unwrap_or(u32::MAX) > w {
            return false;
        }
        let Some(bytes) = leaves.iter().map(|&v| byte_leaf(ssa, v)).collect::<Option<Vec<_>>>() else { return false };
        let base = bytes[0].1;
        if bytes.iter().any(|b| b.1 != base) {
            return false;
        }
        let lo = bytes.iter().map(|b| b.2).min().unwrap_or(0);
        let (mut le, mut be) = (true, true);
        let mut seen = [false; 8];
        for &(_, _, off, s) in &bytes {
            let Ok(t) = usize::try_from(off - lo) else { return false };
            if t >= n || seen[t] {
                return false;
            }
            seen[t] = true;
            le &= s == 8 * t as u64;
            be &= s == 8 * (n - 1 - t) as u64;
        }
        if !(le || be) {
            return false;
        }
        // 都在根所在的块里，最早的读到根之间不写内存
        let block = ssa.op(op).parent_block();
        if bytes.iter().any(|b| ssa.op(b.0).parent_block() != block) {
            return false;
        }
        let Some(b) = block else { return false };
        let first = ssa.block(b).ops().find(|o| bytes.iter().any(|x| x.0 == *o));
        let Some(first) = first else { return false };
        if writes_between(ssa, first, op, base) {
            return false;
        }
        // 最低字节的地址
        let Some(lo_op) = bytes.iter().find(|b| b.2 == lo).map(|b| b.0) else { return false };
        let Some(addr) = ssa.op(lo_op).get::<llvm::LoadOp>().map(|l| l.addr) else { return false };
        let one = || Some(Attribute::Int { lit: Str::from("1"), ty: Some(Type::int(64)) });
        let nt = Type::int(u32::try_from(8 * n).unwrap_or(64));
        let mut v = rw.create_value(&llvm::LoadOp { addr, alignment: one(), res: nt.clone(), ..Default::default() }, op);
        if !le {
            v = rw.create_value(&llvm::ByteSwapOp { in_: v, res: nt.clone(), ..Default::default() }, op);
        }
        if u32::try_from(8 * n).unwrap_or(0) < w {
            v = rw.create_value(&llvm::ZExtOp { arg: v, res: r.res.clone(), ..Default::default() }, op);
        }
        rw.replace(op, &[v]);
        true
    }
}

/// 窄写拼宽读（store-to-load forwarding；LLVM 由 SROA 的整数拓宽与 GVN 做）：同一块里 `load iN p` 之前、紧挨着的几次
/// 整数 `store` 恰好盖满 `[p, p + N)`，中间没有别的写内存的 op 时，读换成各次写入值的拼接
/// `zext(v) << 8 · 偏移`（小端；mliruno 的目标都是小端）。典型是 `u32::from_le_bytes([c[0], c[1], c[2], c[3]])`：
/// 数组先逐字节写进栈槽再整读；改后栈槽只写不读被删掉，读合并（[`LoadCombine`]）再把逐字节读合成一次宽读
struct StoreForward;

impl<'a> Rule<'a> for StoreForward {
    type Root = llvm::LoadOp;

    fn rewrite(&self, r: &llvm::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Some(w) = r.res.int_width().map(|(w, _)| w).filter(|&w| w % 8 == 0 && (16..=64).contains(&w)) else { return false };
        if r.volatile_ || r.ordering.is_some_and(|o| o != llvm::AtomicOrdering::NotAtomic) {
            return false;
        }
        let n = (w / 8) as i64;
        let (base, lo) = alias::decompose(ssa, r.addr);
        let Some(b) = ssa.op(op).parent_block() else { return false };
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        let Some(at) = ops.iter().position(|&o| o == op) else { return false };
        // 从读往前找：（字节偏移，宽度字节数，值）
        let mut parts: Vec<(i64, i64, ValueId)> = Vec::new();
        let mut covered = 0u64;
        let full = (1u64 << n) - 1;
        for &o in ops[..at].iter().rev() {
            if covered == full {
                break;
            }
            let x = ssa.op(o);
            if let Some(st) = x.get::<llvm::StoreOp>() {
                let (sb, so) = alias::decompose(ssa, st.addr);
                let Some(k) = ssa.value(st.value).ty().int_width().map(|(k, _)| k).filter(|&k| k % 8 == 0 && k <= 64) else { return false };
                if sb != base || st.volatile_ {
                    return false;
                }
                let (off, len) = (so - lo, i64::from(k / 8));
                if off < 0 || off + len > n {
                    // 写在读的范围外（同一对象的别处）：不影响
                    if off + len <= 0 || off >= n {
                        continue;
                    }
                    return false;
                }
                let bits = ((1u64 << len) - 1) << off;
                if covered & bits != 0 {
                    // 部分被后面的写盖住：不拼
                    if covered & bits != bits {
                        return false;
                    }
                    continue;
                }
                covered |= bits;
                parts.push((off, len, st.value));
                continue;
            }
            let name = x.name();
            if name == "llvm.call" || name == "llvm.invoke" || name == "llvm.inline_asm" || name == "llvm.atomicrmw" || name == "llvm.cmpxchg" || name == "llvm.fence" || name.starts_with("llvm.intr.mem") || name.starts_with("llvm.intr.lifetime") {
                return false;
            }
        }
        if covered != full || parts.len() < 2 {
            return false;
        }
        let ty = r.res.clone();
        let mut acc: Option<ValueId> = None;
        for (off, len, v) in parts {
            let mut x = v;
            if len * 8 < i64::from(w) {
                x = rw.create_value(&llvm::ZExtOp { arg: x, res: ty.clone(), ..Default::default() }, op);
            }
            if off > 0 {
                let sh = rw.create_value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{}", off * 8)), ty: Some(ty.clone()) }, res: ty.clone(), ..Default::default() }, op);
                x = rw.create_value(&llvm::ShlOp { lhs: x, rhs: sh, res: ty.clone(), ..Default::default() }, op);
            }
            acc = Some(match acc {
                None => x,
                Some(a) => rw.create_value(&llvm::OrOp { lhs: a, rhs: x, res: ty.clone(), ..Default::default() }, op),
            });
        }
        let Some(v) = acc else { return false };
        rw.replace(op, &[v]);
        true
    }
}

/// 登记到 instcombine
pub(super) fn register(t: &mut RuleTable) {
    t.add(WriteOnlyAlloca).add(CopyFromUninit).add(MoveFromUninit).add(SmallMemcpy).add(SmallMemmove).add(SmallCopyCall).add(StoreForward).add(LoadCombine);
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use crate::{InstCombine, PassCx, PassManager};

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(InstCombine::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 未初始化的对象一路复制：复制全删；只写不读的对象连写一起删；被读的对象保留
    #[test]
    fn uninit_copies_and_write_only() {
        let src = r#"llvm.func @f(%x: i64) -> i64 {
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c7 = llvm.mlir.constant(7 : i64) : i64
  %a = llvm.alloca %c1 x !llvm.array<7 x i8> : (i64) -> !llvm.ptr
  %b = llvm.alloca %c1 x !llvm.array<7 x i8> : (i64) -> !llvm.ptr
  %w = llvm.alloca %c1 x !llvm.array<16 x i8> : (i64) -> !llvm.ptr
  %r = llvm.alloca %c1 x !llvm.array<16 x i8> : (i64) -> !llvm.ptr
  "llvm.intr.memcpy"(%b, %a, %c7) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i64) -> ()
  %g = llvm.getelementptr %w[8] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.store %x, %g : i64, !llvm.ptr
  "llvm.intr.memcpy"(%w, %b, %c7) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i64) -> ()
  llvm.store %x, %r : i64, !llvm.ptr
  %v = llvm.load %r : !llvm.ptr -> i64
  llvm.return %v : i64
}
"#;
        let want = r#"llvm.func @f(%arg0: i64) -> i64 {
  %0 = llvm.mlir.constant(1 : i64) : i64
  %1 = llvm.alloca %0 x !llvm.array<16 x i8> : (i64) -> !llvm.ptr
  llvm.store %arg0, %1 : i64, !llvm.ptr
  %2 = llvm.load %1 : !llvm.ptr -> i64
  llvm.return %2 : i64
}
"#;
        let got = run(src);
        assert_eq!(got, want, "{got}");
    }

    /// 4 字节的 memmove 调用、8 字节内建 memcpy 换成 load + store；3 字节的不动
    #[test]
    fn small_copies() {
        let src = r#"module {
  llvm.func @memmove(!llvm.ptr, !llvm.ptr, i64) -> !llvm.ptr
  llvm.func @memcpy(!llvm.ptr, !llvm.ptr, i64) -> !llvm.ptr
  llvm.func @f(%a: !llvm.ptr, %b: !llvm.ptr) -> !llvm.ptr {
    %c4 = llvm.mlir.constant(4 : i64) : i64
    %c8 = llvm.mlir.constant(8 : i64) : i64
    %c3 = llvm.mlir.constant(3 : i64) : i64
    %r = llvm.call @memmove(%a, %b, %c4) : (!llvm.ptr, !llvm.ptr, i64) -> !llvm.ptr
    "llvm.intr.memcpy"(%a, %b, %c8) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i64) -> ()
    "llvm.intr.memcpy"(%a, %b, %c3) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i64) -> ()
    %u = llvm.call @memcpy(%a, %b, %c3) : (!llvm.ptr, !llvm.ptr, i64) -> !llvm.ptr
    llvm.return %r : !llvm.ptr
  }
}
"#;
        let got = run(src);
        let f = &got[got.find("@f(").unwrap()..];
        assert!(f.contains("-> i32") && f.contains("-> i64"), "{got}");
        assert_eq!(f.matches("llvm.store").count(), 2, "{got}");
        assert!(!f.contains("@memmove(") && f.contains("@memcpy(") && f.contains("llvm.intr.memcpy"), "{got}");
        assert!(f.contains("llvm.return %arg0"), "{got}");
    }

    /// 四个相邻字节按大端拼成 i32（`u32::from_be_bytes`）→ 一次 `load i32` + `bswap`；小端顺序 → 只有 `load i32`
    #[test]
    fn load_combine() {
        let src = |shifts: [u32; 4]| {
            let mut body = String::new();
            for (k, s) in shifts.iter().enumerate() {
                body += &alloc::format!("    %g{k} = llvm.getelementptr %p[{k}] : (!llvm.ptr) -> !llvm.ptr, i8\n    %b{k} = llvm.load %g{k} : !llvm.ptr -> i8\n    %z{k} = llvm.zext %b{k} : i8 to i32\n    %c{k} = llvm.mlir.constant({s} : i32) : i32\n    %s{k} = llvm.shl %z{k}, %c{k} : i32\n");
            }
            alloc::format!("llvm.func @f(%p: !llvm.ptr) -> i32 {{\n{body}    %o1 = llvm.or %s0, %s1 : i32\n    %o2 = llvm.or %o1, %s2 : i32\n    %o3 = llvm.or %o2, %s3 : i32\n    llvm.return %o3 : i32\n}}\n")
        };
        let be = run(&src([24, 16, 8, 0]));
        assert!(be.contains("llvm.load") && be.contains("-> i32") && be.contains("llvm.intr.bswap") && !be.contains("-> i8"), "{be}");
        let le = run(&src([0, 8, 16, 24]));
        assert!(le.contains("-> i32") && !le.contains("llvm.intr.bswap") && !le.contains("-> i8"), "{le}");
    }

    /// `u32::from_le_bytes([c[0], c[1], c[2], c[3]])`：逐字节写进栈槽再整读 → 写入值拼接（窄写拼宽读）→ 栈槽删掉 →
    /// 四次逐字节读合成一次 `load i32`
    #[test]
    fn store_forward_from_le_bytes() {
        let src = r#"llvm.func @f(%p: !llvm.ptr) -> i32 {
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %a = llvm.alloca %c1 x !llvm.array<4 x i8> : (i64) -> !llvm.ptr
  %g1 = llvm.getelementptr %p[1] : (!llvm.ptr) -> !llvm.ptr, i8
  %g2 = llvm.getelementptr %p[2] : (!llvm.ptr) -> !llvm.ptr, i8
  %g3 = llvm.getelementptr %p[3] : (!llvm.ptr) -> !llvm.ptr, i8
  %b0 = llvm.load %p : !llvm.ptr -> i8
  %b1 = llvm.load %g1 : !llvm.ptr -> i8
  %b2 = llvm.load %g2 : !llvm.ptr -> i8
  %b3 = llvm.load %g3 : !llvm.ptr -> i8
  %a1 = llvm.getelementptr %a[1] : (!llvm.ptr) -> !llvm.ptr, i8
  %a2 = llvm.getelementptr %a[2] : (!llvm.ptr) -> !llvm.ptr, i8
  %a3 = llvm.getelementptr %a[3] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.store %b0, %a : i8, !llvm.ptr
  llvm.store %b1, %a1 : i8, !llvm.ptr
  llvm.store %b2, %a2 : i8, !llvm.ptr
  llvm.store %b3, %a3 : i8, !llvm.ptr
  %w = llvm.load %a : !llvm.ptr -> i32
  llvm.return %w : i32
}
"#;
        let out = run(src);
        assert!(!out.contains("llvm.store") && !out.contains("-> i8") && out.contains("-> i32"), "{out}");
    }
}
