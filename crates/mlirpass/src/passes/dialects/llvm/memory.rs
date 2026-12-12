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
//! 都不碰 volatile 的访问。

use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, Str, Type, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::SsaCfg;

use crate::{Rewriter, Rule, RuleTable};

/// 一个指针的用处
enum Use {
    /// 经它（或它派生的地址）写，可删
    Write(OpId),
    /// 被复制出去（`memcpy` / `memmove` 的源）
    CopySrc,
    /// `lifetime.start` / `lifetime.end`
    Lifetime(OpId),
    /// 派生地址
    Gep(OpId),
    /// 别的（读、逃逸、volatile …）
    Other,
}

/// `isVolatile` 属性为假
fn not_volatile(a: &Attribute<'_>) -> bool {
    match a {
        Attribute::Bool(b) => !b,
        Attribute::Int { lit, .. } => matches!(lit.trim(), "0" | "false"),
        _ => false,
    }
}

/// `p` 派生出的全部用处（经 `getelementptr` 往下找）；`getelementptr` 按先父后子的顺序出现
fn uses_of(ssa: &SsaCfg<'_>, p: ValueId) -> Vec<Use> {
    let mut out = Vec::new();
    let mut work = alloc::vec![p];
    while let Some(v) = work.pop() {
        for u in ssa.value(v).uses() {
            let o = u.op;
            let op = ssa.op(o);
            let k = if let Some(s) = op.get::<llvm::StoreOp>() {
                if s.addr == v && s.value != v && !s.volatile_ { Use::Write(o) } else { Use::Other }
            } else if let Some(m) = op.get::<llvm::MemsetOp>() {
                if m.dst == v && not_volatile(&m.is_volatile) { Use::Write(o) } else { Use::Other }
            } else if let Some(m) = op.get::<llvm::MemcpyOp>() {
                copy_use(v, m.dst, m.src, &m.is_volatile, o)
            } else if let Some(m) = op.get::<llvm::MemmoveOp>() {
                copy_use(v, m.dst, m.src, &m.is_volatile, o)
            } else if op.is::<llvm::LifetimeStartOp>() || op.is::<llvm::LifetimeEndOp>() {
                Use::Lifetime(o)
            } else if let Some(g) = op.get::<llvm::GEPOp>() {
                if g.base == v {
                    work.push(op.result(0));
                    Use::Gep(o)
                } else {
                    Use::Other
                }
            } else {
                Use::Other
            };
            out.push(k);
        }
    }
    out
}

/// `memcpy` / `memmove` 对 `v` 的用处
fn copy_use(v: ValueId, dst: ValueId, src: ValueId, vol: &Attribute<'_>, o: OpId) -> Use {
    match (dst == v, src == v, not_volatile(vol)) {
        (true, false, true) => Use::Write(o),
        (false, true, true) => Use::CopySrc,
        _ => Use::Other,
    }
}

/// 只写不读的 `llvm.alloca`
struct WriteOnlyAlloca;

impl<'a> Rule<'a> for WriteOnlyAlloca {
    type Root = llvm::AllocaOp;

    fn rewrite(&self, _: &llvm::AllocaOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let p = rw.ssa().op(op).result(0);
        let uses = uses_of(rw.ssa(), p);
        if uses.iter().any(|u| matches!(u, Use::CopySrc | Use::Other)) {
            return false;
        }
        let mut geps = Vec::new();
        for u in uses {
            match u {
                Use::Write(o) | Use::Lifetime(o) => rw.erase(o),
                Use::Gep(o) => geps.push(o),
                Use::CopySrc | Use::Other => {}
            }
        }
        for g in geps.into_iter().rev() {
            rw.erase(g);
        }
        rw.erase(op);
        true
    }
}

/// `p` 的基对象：往上越过 `getelementptr` 找到的 `llvm.alloca`
fn alloca_base(ssa: &SsaCfg<'_>, mut p: ValueId) -> Option<ValueId> {
    loop {
        if ssa.value(p).defining::<llvm::AllocaOp>().is_some() {
            return Some(p);
        }
        p = ssa.value(p).defining::<llvm::GEPOp>()?.base;
    }
}

/// 源对象从没写过（只被复制、`lifetime`）
fn never_written(ssa: &SsaCfg<'_>, src: ValueId) -> bool {
    let Some(base) = alloca_base(ssa, src) else { return false };
    uses_of(ssa, base).iter().all(|u| matches!(u, Use::CopySrc | Use::Lifetime(_) | Use::Gep(_)))
}

/// 从没写过的对象 `memcpy` 出去
struct CopyFromUninit;

impl<'a> Rule<'a> for CopyFromUninit {
    type Root = llvm::MemcpyOp;

    fn rewrite(&self, r: &llvm::MemcpyOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !not_volatile(&r.is_volatile) || !never_written(rw.ssa(), r.src) {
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
        if !not_volatile(&r.is_volatile) || !never_written(rw.ssa(), r.src) {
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
        let Some(n) = small_len(rw.ssa(), r.len).filter(|_| not_volatile(&r.is_volatile)) else { return false };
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
        let Some(n) = small_len(rw.ssa(), r.len).filter(|_| not_volatile(&r.is_volatile)) else { return false };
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
        let Some(Attribute::SymbolRef(path)) = &r.callee else { return false };
        let [name] = &path[..] else { return false };
        if !matches!(&**name, "memcpy" | "memmove") || r.nobuiltins.is_some() || r.var_callee_type.is_some() || !r.op_bundle_operands.is_empty() {
            return false;
        }
        let ssa = rw.ssa();
        let [dst, src, len] = r.callee_operands[..] else { return false };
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

/// 登记到 instcombine
pub(super) fn register(t: &mut RuleTable) {
    t.add(WriteOnlyAlloca).add(CopyFromUninit).add(MoveFromUninit).add(SmallMemcpy).add(SmallMemmove).add(SmallCopyCall);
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
}
