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
//! - 长度按条件二选一（两个都是小常量）的 `memcpy`：按条件分两路，各自定长复制，见 [`SelectCopy`]。
//! - 窄写拼宽读：同块里紧挨着的几次整数写恰好盖满一次整数读，读换成写入值的拼接，见 [`StoreForward`]。
//! - 读合并：`or` 树里 2 / 4 / 8 个相邻字节的 `zext(load i8) << 8j` 换成一次宽读（大端顺序再 `bswap`），见 [`LoadCombine`]。
//!
//! 都不碰 volatile 的访问。


use crate::consts::CtxBuild;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, ValueId, Context};
use mlirformat::{AccessKind, AccessResource, ConstQuery, Shaped};
use mlirformat::dialects::llvm;
use mlircontext::{At, StaticSingleAssignment};

use crate::analysis::{PtrUse, UseKind};
use crate::behaviors::MemEffects;
use crate::layout::{LlvmLayout, P64};
use crate::{analysis, layout};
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
        let uses = analysis::uses_of(rw.ssa(), rw.ssa().op(op).results()[0], &LlvmLayout::<P64>::new());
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

/// 只写不读的堆分配（同 LLVM InstCombine 的 isAllocSiteRemovable 对 malloc / free）：
/// `__rust_alloc` / `__rust_alloc_zeroed` 的结果（经 `getelementptr` 派生的地址）只被写、只和空指针比较、只交给
/// `__rust_dealloc` 释放时，比较换成常量（分配算作成功）、写与释放、分配本身一起删掉。没用到的 `Vec`（collect 出来、填满、
/// drop）：只开 k_sort 时计时程序里两个没用到的输入（16 MB + 2 MB，xorshift 填充）每次运行 4 亿条指令，LLVM 整个删掉
struct HeapWriteOnly;

/// 直接调用 `call`、被调者名字以 `suffix` 结尾（rustc 的 `__rust_alloc` 经 v0 修饰后是 `…___rust_alloc`）
fn calls_named(ctx: &Context, c: &llvm::CallOp, suffix: &str) -> bool {
    let Some(AttrData::SymbolRef(path)) = c.callee.map(|x| ctx.attr_data(x)) else { return false };
    let [n] = &path[..] else { return false };
    ctx.sym_str(*n).ends_with(suffix) && c.var_callee_type.is_none() && c.op_bundle_operands.is_empty()
}

/// 调用 `op` 的被调者是单段符号名且 `f(名字)` 成立：不转换出 CallOp 结构体，给 [`Rule::may_match`] 用（是 [`calls_named`] /
/// `libc_args` 认名字那一半的必要条件）
fn callee_named(ssa: &StaticSingleAssignment<'_>, op: OpId, f: impl Fn(&str) -> bool) -> bool {
    let ctx = ssa.ctx();
    let d = ssa.op(op).data();
    match d.prop_or_attr(ssa.ctx(), "callee").map(|x| ctx.attr_data(x)) {
        Some(AttrData::SymbolRef(path)) if path.len() == 1 => f(ctx.sym_str(path[0])),
        _ => false,
    }
}

impl<'a> Rule<'a> for HeapWriteOnly {
    type Root = llvm::CallOp;

    fn may_match(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        callee_named(ssa, op, |n| n.ends_with("__rust_alloc") || n.ends_with("__rust_alloc_zeroed"))
    }

    fn rewrite(&self, r: &llvm::CallOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if !(calls_named(ctx, r, "__rust_alloc") || calls_named(ctx, r, "__rust_alloc_zeroed")) {
            return false;
        }
        let ssa = rw.ssa();
        let [p] = ssa.op(op).results() else { return false };
        let p = *p;
        let uses = analysis::uses_of(ssa, p, &LlvmLayout::<P64>::new());
        // 和空指针比较的 icmp：（op，结果为真的谓词是 ne）
        let mut cmps: Vec<(OpId, bool)> = Vec::new();
        let mut frees: Vec<OpId> = Vec::new();
        for u in &uses {
            if is_write(u) || matches!(u.kind, UseKind::Lifetime | UseKind::Gep) {
                continue;
            }
            let x = ssa.op(u.op);
            if let Some(ic) = x.get::<llvm::ICmpOp>()
                && matches!(ic.predicate, llvm::ICmpPredicate::Eq | llvm::ICmpPredicate::Ne)
                && u.ptr == p
                && [ic.lhs, ic.rhs].iter().any(|&v| ssa.value(v).defining::<llvm::ZeroOp>().is_some())
                && [ic.lhs, ic.rhs].contains(&p)
            {
                cmps.push((u.op, ic.predicate == llvm::ICmpPredicate::Ne));
                continue;
            }
            if let Some(c) = x.get::<llvm::CallOp>()
                && calls_named(ctx, &c, "__rust_dealloc")
                && u.ptr == p
                && c.callee_operands.first() == Some(&p)
                && c.callee_operands.iter().skip(1).all(|&v| v != p)
                && x.results().is_empty()
            {
                frees.push(u.op);
                continue;
            }
            return false;
        }
        for (o, ne) in cmps {
            let res = rw.ssa().op(o).results()[0];
            let h_res = mlircontext::Ty::I1;
            let k = rw.create_value(&llvm::ConstantOp { value: ctx.attr(AttrData::Bool(ne)), res: h_res, ..Default::default() }, o);
            rw.replace_all_uses(res, k);
            rw.erase(o);
        }
        for o in frees {
            rw.erase(o);
        }
        for u in uses.iter().filter(|u| is_write(u) || matches!(u.kind, UseKind::Lifetime)) {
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
fn never_written(ssa: &StaticSingleAssignment<'_>, src: ValueId) -> bool {
    let Some(base) = analysis::root_alloca(ssa, src) else { return false };
    analysis::uses_of(ssa, ssa.op(base).results()[0], &LlvmLayout::<P64>::new())
        .iter()
        .all(|u| matches!(u.kind, UseKind::Copy { dst: false, volatile: false, call: false, .. } | UseKind::Lifetime | UseKind::Gep))
}

/// 源与目的是同一个地址的复制（`memcpy(p ← p)` / `memmove(p ← p)`，非易变）：什么都不改，删掉（同 LLVM）。zmij 的
/// write_to_zmij_buffer 里有，还会让 LoadFromCopy反复改写
struct SelfCopy;

impl<'a> Rule<'a> for SelfCopy {
    type Root = llvm::MemcpyOp;

    fn rewrite(&self, r: &llvm::MemcpyOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if r.dst != r.src || ctx.attr_data(r.is_volatile).as_bool() != Some(false) {
            return false;
        }
        rw.erase(op);
        true
    }
}

/// [`SelfCopy`] 的 memmove 版
struct SelfMove;

impl<'a> Rule<'a> for SelfMove {
    type Root = llvm::MemmoveOp;

    fn rewrite(&self, r: &llvm::MemmoveOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if r.dst != r.src || ctx.attr_data(r.is_volatile).as_bool() != Some(false) {
            return false;
        }
        rw.erase(op);
        true
    }
}

/// [`SelectCopy`] 两边的长度至多这么多字节（定长复制就地展开成一两对读写）
const SELECT_COPY_MAX: u64 = 16;

/// `memcpy(d, select(c, A, B), select(c, 4, 5))` → `if c { memcpy(d, A, 4) } else { memcpy(d, B, 5) }`：变长复制要调库函数，
/// 分两路后各是一两条定长读写。写"二选一的字面量"都是这样：`Display for bool`、serde_json 的 `write_bool`——
/// 原来的两路在 `write_bool` 自己里面就并成了 select，内联后也分不回来
struct SelectCopy;

impl<'a> Rule<'a> for SelectCopy {
    type Root = llvm::MemcpyOp;

    fn rewrite(&self, r: &llvm::MemcpyOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (ctx, ssa) = (rw.ctx(), rw.ssa());
        let Some(len) = ssa.value(r.len).defining::<llvm::SelectOp>() else { return false };
        let (Some(a), Some(b)) = (ssa.const_u64(len.true_value), ssa.const_u64(len.false_value)) else { return false };
        let Some(from) = ssa.op(op).parent_block().filter(|&b| ssa.block(b).parent_op().is_some_and(|f| ssa.op(f).is::<llvm::LLVMFuncOp>())) else { return false };
        // 条件是向量时长度也是向量，进不来；相同的长度由 select 自己的规则折
        if a == b || a.max(b) > SELECT_COPY_MAX || ctx.attr_data(r.is_volatile).as_bool() != Some(false) {
            return false;
        }
        let src = ssa.value(r.src).defining::<llvm::SelectOp>().filter(|s| s.condition == len.condition);
        // 三次都从 op 处切：前两次切出的块随后空出来，正好在 from 与余下部分之间
        let (yes, no, rest) = (rw.split_block(op), rw.split_block(op), rw.split_block(op));
        let (sa, sb) = src.map_or((r.src, r.src), |s| (s.true_value, s.false_value));
        for (blk, n, src, len) in [(yes, a, sa, len.true_value), (no, b, sb, len.false_value)] {
            if n != 0 {
                rw.create_at(&llvm::MemcpyOp { src, len, ..r.clone() }, At::End(blk));
            }
            rw.create_at(&llvm::BrOp { dest: rest, ..Default::default() }, At::End(blk));
        }
        rw.create_at(&llvm::CondBrOp { condition: len.condition, true_dest: yes, false_dest: no, ..Default::default() }, At::End(from));
        rw.erase(op);
        true
    }
}

/// 从没写过的对象 `memcpy` 出去
struct CopyFromUninit;

impl<'a> Rule<'a> for CopyFromUninit {
    type Root = llvm::MemcpyOp;

    fn rewrite(&self, r: &llvm::MemcpyOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if !(ctx.attr_data(r.is_volatile).as_bool() == Some(false)) || !never_written(rw.ssa(), r.src) {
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
        let ctx = rw.ctx();
        if !(ctx.attr_data(r.is_volatile).as_bool() == Some(false)) || !never_written(rw.ssa(), r.src) {
            return false;
        }
        rw.erase(op);
        true
    }
}

/// 经临时槽的复制直接从源复制（LLVM MemCpyOpt 的 memcpy-memcpy 转发）：`memcpy(T ← S, n)` 之后同一块里 `memcpy(D ← T, n)`，
/// T 是只被这两次复制（与 lifetime）用到的 `alloca`、两次之间没有可能改到 S 的写时，第二次改成直接从 S 复制；T 随后只写不读，
/// [`WriteOnlyAlloca`] 把它连同第一次复制删掉。链（S → T1 → T2 → D）反复转发到底。D 与 S 不能证明是不同的 `alloca` 时
/// 用 `memmove`（原来经 T 中转时重叠也对）。serde_json 的 BTreeMap<String, Value>::insert：同一个 32 字节的 K / V 在五六个
/// 栈槽之间一路倒手，每次插入 177 条（LLVM 52 条）
struct MemcpyForward;

impl<'a> Rule<'a> for MemcpyForward {
    type Root = llvm::MemcpyOp;

    fn rewrite(&self, r: &llvm::MemcpyOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        self.forward(op, r.dst, r.src, r.len, r.is_volatile, rw)
    }
}

/// [`MemcpyForward`] 的 memmove 版（第二次复制是 `memmove(D ← T)`）
struct MemmoveForward(MemcpyForward);

impl<'a> Rule<'a> for MemmoveForward {
    type Root = llvm::MemmoveOp;

    fn rewrite(&self, r: &llvm::MemmoveOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        self.0.forward(op, r.dst, r.src, r.len, r.is_volatile, rw)
    }
}

impl MemcpyForward {
    /// 第二次复制 `op`：`D ← T`（`dst ← t`，长 `len`）
    fn forward(&self, op: OpId, dst0: ValueId, t: ValueId, len0: ValueId, vol: Attr, rw: &mut Rewriter<'_, '_>) -> bool {
        let ctx = rw.ctx();
        if ctx.attr_data(vol).as_bool() != Some(false) {
            return false;
        }
        let ssa = rw.ssa();
        let Some(n) = ssa.const_u64(len0) else { return false };
        if ssa.value(t).defining::<llvm::AllocaOp>().is_none() {
            return false;
        }
        let Some(blk) = ssa.op(op).parent_block() else { return false };
        // T 的用处：这次复制（源）、恰好一次写满它的复制（目的）、lifetime
        let uses = analysis::uses_of(ssa, t, &LlvmLayout::<P64>::new());
        let mut first: Option<OpId> = None;
        for u in &uses {
            if u.op == op {
                continue;
            }
            match u.kind {
                UseKind::Lifetime => {}
                UseKind::Copy { dst: true, volatile: false, call: false, .. } if first.is_none() => first = Some(u.op),
                // T 还被别的复制读出（同一份临时值复制给好几处：BTreeMap::insert 的 Value
                // 在 %22 之后既复制给 %17 又复制给 %18）：每次读各自判断能不能直接从 S 复制，读全转走后 T 只写不读
                UseKind::Copy { dst: false, volatile: false, call: false, .. } => {}
                _ => return false,
            }
        }
        let Some(c1) = first else { return false };
        let m1 = match ssa.op(c1).get::<llvm::MemcpyOp>() {
            Some(m) => (m.dst, m.src, m.len, ctx.attr_data(m.is_volatile).as_bool()),
            None => match ssa.op(c1).get::<llvm::MemmoveOp>() {
                Some(m) => (m.dst, m.src, m.len, ctx.attr_data(m.is_volatile).as_bool()),
                None => return false,
            },
        };
        if m1.0 != t || m1.3 != Some(false) || ssa.const_u64(m1.2) != Some(n) {
            return false;
        }
        let src = m1.1;
        let root = root_of(ssa, src);
        let guarded = match root {
            Root::Arg(a) => noalias_unescaped(ssa, a),
            Root::Alloca(a) => unescaped(ssa, ssa.op(a).results()[0]),
            _ => false,
        };
        let Some(b1) = ssa.op(c1).parent_block() else { return false };
        // S 自己的 lifetime 标记夹在中间时删掉它（只是把 S 的生命期放长）；S 不是 alloca 时，写进
        // 地址没逃逸的 alloca 不算改到 S
        let mut drop_life: Vec<OpId> = Vec::new();
        // 从 `from`（不含）往后到 `to`（不含；None 到块尾）之间的 op 都改不到 S
        let mut clean = |from: Option<OpId>, first: Option<OpId>, to: Option<OpId>| {
            let mut at = from.map_or(first, |f| ssa.op(f).next());
            while let Some(o) = at {
                if Some(o) == to {
                    return true;
                }
                let x = ssa.op(o);
                let own_life = matches!(root, Root::Alloca(_))
                    && (x.is::<llvm::LifetimeStartOp>() || x.is::<llvm::LifetimeEndOp>())
                    && x.operands().first().is_some_and(|&p| root_of(ssa, p) == root);
                if own_life {
                    drop_life.push(o);
                } else if may_write(rw, o, root, guarded) {
                    return false;
                }
                at = ssa.op(o).next();
            }
            to.is_none()
        };
        if b1 == blk {
            // 同一块：第一次在前，之间不写 S
            if !ssa.op(c1).is_before(op) || !clean(Some(c1), None, Some(op)) {
                return false;
            }
        } else {
            // 跨块：第一次所在块支配第二次所在块；从第一次到第二次的每条路上都不写 S（第一次之后的块尾、中间的块、第二次之前的
            // 块首）；两个块不在经过中间块的环上
            let Some(r) = ssa.block(blk).parent() else { return false };
            // 先用驱动的支配关系缓存排掉第一次所在块不支配第二次所在块的（同下面 cfg.dominates 的判断，纯判断提前）：
            // 免得每个跨块的 memcpy 都建一遍整个 CFG（regex_lite instcombine 里 Cfg::new 约 8%，几乎都在这里）
            // 有驱动的支配关系缓存时用它（支配、前驱后继都在里面），不必每个跨块的 memcpy 都建一遍整个 CFG
            // （regex_lite instcombine 里 Cfg::new 约 8%，几乎都在这里）；没有时照旧建 Cfg。两者给的可达性相同
            let mid: Vec<mlircontext::BlockId> = if let Some(m) = rw.dom_memo()
                && let Some(f) = m.get(ssa, r)
            {
                let (Some(&i1), Some(&i2)) = (f.index.get(&b1), f.index.get(&blk)) else { return false };
                if !f.dominates(b1, blk) {
                    return false;
                }
                let Some(mid) = between(&*f, i1, i2) else { return false };
                mid
            } else {
                let Some(cfg) = crate::analysis::Cfg::new(ssa, r) else { return false };
                let (Some(i1), Some(i2)) = (cfg.index(b1), cfg.index(blk)) else { return false };
                if !cfg.dominates(i1, i2) {
                    return false;
                }
                let Some(mid) = between(&cfg, i1, i2) else { return false };
                mid
            };
            if !clean(Some(c1), None, None) || !clean(None, ssa.block(blk).first_op(), Some(op)) {
                return false;
            }
            if !mid.iter().all(|&b| clean(None, ssa.block(b).first_op(), None)) {
                return false;
            }
        }
        for o in drop_life {
            rw.erase(o);
        }
        let ssa = rw.ssa();
        let disjoint = matches!((root_of(ssa, dst0), root), (Root::Alloca(a), Root::Alloca(b)) if a != b);
        let (dst, len, is_volatile) = (dst0, len0, vol.clone());
        if disjoint {
            rw.create(&llvm::MemcpyOp { dst, src, len, is_volatile, ..Default::default() }, op);
        } else {
            rw.create(&llvm::MemmoveOp { dst, src, len, is_volatile, ..Default::default() }, op);
        }
        rw.erase(op);
        true
    }
}

/// `o` 可能改到根是 `src`（[`root_of`]）的内存：lifetime 看是不是同一个 alloca；其余按访存事实，写 / 释放的地址都落在别的
/// 对象上才不算；访存不明的 op、volatile / 原子的访问算
///
/// `guarded`：`src` 是地址不逃逸的对象（noalias 参数或 alloca）时，根不同的地址（别的 alloca / 参数、读出来的指针）、访存不明
/// 的调用都碰不到它：拿不到它的地址
fn may_write(rw: &Rewriter<'_, '_>, o: OpId, src: Root, guarded: bool) -> bool {
    let ssa = rw.ssa();
    let x = ssa.op(o);
    // 地址没逃逸的 alloca：只经它自己派生的地址访问，碰不到别的指针指向的内存（逃逸的判断同别名层 `analysis::escapes`：
    // 除了作读写的地址、gep 的基址以外的用处都算逃逸）
    let private = |a: OpId| {
        analysis::uses_of(ssa, ssa.op(a).results()[0], &LlvmLayout::<P64>::new()).iter().all(|u| matches!(u.kind, UseKind::Load { .. } | UseKind::Store { .. } | UseKind::Gep))
    };
    let other = |p: ValueId| match (src, root_of(ssa, p)) {
        (Root::TooDeep, _) | (_, Root::TooDeep | Root::Unknown) => false,
        (a, b) if guarded => a != b,
        (Root::Alloca(s), Root::Alloca(d)) => s != d,
        (_, Root::Alloca(d)) => private(d),
        _ => false,
    };
    if x.is::<llvm::LifetimeStartOp>() || x.is::<llvm::LifetimeEndOp>() {
        return !x.operands().first().is_some_and(|&p| other(p));
    }
    // 访存不明的 op（调用）：S 是不逃逸的 noalias 参数时拿不到它的地址，改不到
    let Some(acc) = rw.dialects().effects(rw.ctx(), ssa, o) else { return !guarded };
    acc.iter().any(|a| matches!(a.kind, AccessKind::Write | AccessKind::Free) && a.resource == AccessResource::Memory && !a.addr.is_some_and(other))
}

/// 地址的根（沿 gep 的基址往上；基于基址的地址不论下标都还基于它）
#[derive(Clone, Copy, PartialEq, Eq)]
enum Root {
    Alloca(OpId),
    /// 函数参数
    Arg(ValueId),
    /// 从内存读出来的指针
    Loaded,
    /// gep 套得太深，没走到根：可能基于任何对象
    TooDeep,
    /// 别处来的指针（调用的结果、块参数、`select` 等）
    Unknown,
}

fn root_of(ssa: &StaticSingleAssignment<'_>, mut p: ValueId) -> Root {
    for _ in 0..16 {
        let Some(d) = ssa.value(p).defining_op() else {
            // 块参数：是函数入口块的参数（函数参数）才认
            let mlircontext::Def::Arg(b, _) = ssa.value(p).def() else { return Root::Unknown };
            let Some(r) = ssa.block(b).parent() else { return Root::Unknown };
            if ssa.region(r).blocks().first() != Some(&b) || ssa.region(r).parent().is_none_or(|f| !ssa.op(f).is::<llvm::LLVMFuncOp>()) {
                return Root::Unknown;
            }
            return Root::Arg(p);
        };
        let x = ssa.op(d);
        if x.is::<llvm::AllocaOp>() {
            return Root::Alloca(d);
        }
        if x.is::<llvm::LoadOp>() {
            return Root::Loaded;
        }
        let Some(g) = x.get::<llvm::GEPOp>() else { return Root::Unknown };
        p = g.base;
    }
    Root::TooDeep
}

/// 函数参数 `a` 带 llvm.noalias、地址不逃逸（只作读写地址、gep 基址、lifetime、不是调用的复制 / 填充）：函数执行期间只经它
/// 自己派生的地址访问，别的指针、拿不到它的调用都碰不到它指向的内存
fn noalias_unescaped(ssa: &StaticSingleAssignment<'_>, a: ValueId) -> bool {
    let ctx = ssa.ctx();
    let mlircontext::Def::Arg(b, i) = ssa.value(a).def() else { return false };
    let Some(f) = ssa.block(b).parent().and_then(|r| ssa.region(r).parent()) else { return false };
    let Some(func) = ssa.op(f).get::<llvm::LLVMFuncOp>() else { return false };
    if !analysis::arg_has(ctx, func.arg_attrs, i as usize, "llvm.noalias") {
        return false;
    }
    unescaped(ssa, a)
}

/// 地址 `a` 不逃逸：派生出的用处只有读写的地址、gep 的基址、lifetime、不是调用的复制 / 填充
fn unescaped(ssa: &StaticSingleAssignment<'_>, a: ValueId) -> bool {
    analysis::uses_of(ssa, a, &LlvmLayout::<P64>::new()).iter().all(|u| {
        matches!(u.kind, UseKind::Load { .. } | UseKind::Store { .. } | UseKind::Gep | UseKind::Lifetime | UseKind::Copy { call: false, .. } | UseKind::Set { call: false, .. })
    })
}

/// 能换成一次整数访问的长度
fn small_len(ssa: &StaticSingleAssignment<'_>, len: ValueId) -> Option<u64> {
    ssa.const_u64(len).filter(|n| matches!(n, 1 | 2 | 4 | 8))
}

/// 在 `op` 前建 `load iN src` + `store .., dst`
fn copy_once(rw: &mut Rewriter<'_, '_>, op: OpId, dst: ValueId, src: ValueId, n: u64) {
    let ctx = rw.ctx();
    let one = || Some(ctx.attr(AttrData::int(1, Some(Ty::I64))));
    let ty = ctx.int(8 * n as u32);
    let h_res = ty;
    let v = rw.create_value(&llvm::LoadOp { addr: src, alignment: one(), res: h_res, ..Default::default() }, op);
    rw.create(&llvm::StoreOp { value: v, addr: dst, alignment: one(), ..Default::default() }, op);
}

/// `mem::swap` 的三次复制 `memcpy(t ← a); memcpy(a ← b); memcpy(b ← t)`（中间只隔
/// `lifetime`，长度相同、是 8 的倍数、不超过 256 字节，`t` 是只被这两次复制与 `lifetime` 用到的 `alloca`）换成逐 8 字节交换：
/// 读 `a[k]`、`b[k]`，交叉写回，不经栈上临时（同 LLVM：两边读进寄存器再写回）。第二次复制 `memcpy(a ← b)` 本身就要求 `a`、`b`
/// 不重叠，所以逐段交换与原来一样。`t` 之后只剩 `lifetime`，由只写不读的 `alloca` 规则删掉。regex PikeVM::search 每个字节
/// 交换 curr / next（96 字节）：原来经 96 字节临时往返，还是三次 `memcpy` 库调用（超过就地展开的 64 字节）
struct MemSwap;

impl<'a> Rule<'a> for MemSwap {
    type Root = llvm::MemcpyOp;

    fn rewrite(&self, r: &llvm::MemcpyOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        let (t, a) = (r.dst, r.src);
        let Some(n) = ssa.const_u64(r.len).filter(|&n| n > 0 && n % 8 == 0 && n <= 256) else { return false };
        if ctx.attr_data(r.is_volatile).as_bool() != Some(false) || a == t || ssa.value(t).defining::<llvm::AllocaOp>().is_none() {
            return false;
        }
        let Some(blk) = ssa.op(op).parent_block() else { return false };
        let lifetime = |o: OpId| ssa.op(o).is::<llvm::LifetimeStartOp>() || ssa.op(o).is::<llvm::LifetimeEndOp>();
        let ops: Vec<OpId> = ssa.block(blk).ops().filter(|&o| !lifetime(o)).collect();
        let Some(i) = ops.iter().position(|&o| o == op) else { return false };
        let (Some(&o2), Some(&o3)) = (ops.get(i + 1), ops.get(i + 2)) else { return false };
        let (Some(m2), Some(m3)) = (ssa.op(o2).get::<llvm::MemcpyOp>(), ssa.op(o3).get::<llvm::MemcpyOp>()) else { return false };
        let same = |x: &llvm::MemcpyOp| ssa.const_u64(x.len) == Some(n) && ctx.attr_data(x.is_volatile).as_bool() == Some(false);
        let b = m2.src;
        if !same(&m2) || !same(&m3) || m2.dst != a || m3.src != t || m3.dst != b || b == t {
            return false;
        }
        if !ssa.value(t).uses().iter().all(|u| u.op == op || u.op == o3 || lifetime(u.op)) {
            return false;
        }
        let pty = ssa.value(a).ty();
        let ity = Ty::I64;
        let one = || Some(ctx.attr(AttrData::int(1, Some(Ty::I64))));
        // 每 16 字节一组：先读 a 的两个字、再读 b 的两个字，再按同样次序交叉写回。同基址、偏移差 8 的两次读 / 写紧挨着，
        // 分配后的成对合并（aarch64 pair_ldst）合成 ldp / stp，每 16 字节 4 条（同 LLVM 的两读两写 q 寄存器）；原来逐 8 字节
        // "读 a、读 b、写 a、写 b"交错，一条也合不上，每 16 字节 8 条（regex search 交换 curr / next 每字节 48 条，LLVM 24 条）
        let at = |rw: &mut Rewriter<'_, 'a>, p: ValueId, off: u64| {
            if off == 0 {
                return p;
            }
            let g = llvm::GEPOp { base: p, raw_constant_indices: ctx.dense_array(32, &[off as i64]), elem_type: ctx.attr(AttrData::Type(Ty::I8)), res: pty, ..Default::default() };
            rw.create_value(&g, op)
        };
        let mut k = 0u64;
        while k < n {
            let words: u64 = if n - k >= 16 { 2 } else { 1 };
            let pa: Vec<ValueId> = (0..words).map(|j| at(rw, a, k + 8 * j)).collect();
            let pb: Vec<ValueId> = (0..words).map(|j| at(rw, b, k + 8 * j)).collect();
            let xs: Vec<ValueId> = pa.iter().map(|&p| rw.create_value(&llvm::LoadOp { addr: p, alignment: one(), res: ity, ..Default::default() }, op)).collect();
            let ys: Vec<ValueId> = pb.iter().map(|&p| rw.create_value(&llvm::LoadOp { addr: p, alignment: one(), res: ity, ..Default::default() }, op)).collect();
            for (&p, &y) in pa.iter().zip(&ys) {
                rw.create(&llvm::StoreOp { value: y, addr: p, alignment: one(), ..Default::default() }, op);
            }
            for (&p, &x) in pb.iter().zip(&xs) {
                rw.create(&llvm::StoreOp { value: x, addr: p, alignment: one(), ..Default::default() }, op);
            }
            k += 8 * words;
        }
        rw.erase(o3);
        rw.erase(o2);
        rw.erase(op);
        true
    }
}

/// 小的 `memcpy`
struct SmallMemcpy;

impl<'a> Rule<'a> for SmallMemcpy {
    type Root = llvm::MemcpyOp;

    fn rewrite(&self, r: &llvm::MemcpyOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if ctx.attr_data(r.is_volatile).as_bool() != Some(false) {
            return false;
        }
        let Some(n) = small_len(rw.ssa(), r.len) else { return false };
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
        let ctx = rw.ctx();
        if ctx.attr_data(r.is_volatile).as_bool() != Some(false) {
            return false;
        }
        let Some(n) = small_len(rw.ssa(), r.len) else { return false };
        copy_once(rw, op, r.dst, r.src, n);
        rw.erase(op);
        true
    }
}

/// `llvm.call @memcpy / @memmove(dst, src, n)`：按名字当库函数（同 LLVM 的 TargetLibraryInfo；调用带 `nobuiltins` 时不动）
struct SmallCopyCall;

impl<'a> Rule<'a> for SmallCopyCall {
    type Root = llvm::CallOp;

    fn may_match(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        callee_named(ssa, op, |n| n == "memcpy" || n == "memmove")
    }

    fn rewrite(&self, r: &llvm::CallOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        let Some(&[dst, src, len]) = analysis::libc_args(ctx, r, "memcpy").or_else(|| analysis::libc_args(ctx, r, "memmove")) else { return false };
        let Some(n) = small_len(ssa, len) else { return false };
        copy_once(rw, op, dst, src, n);
        let results = rw.ssa().op(op).results().to_vec();
        if results.len() == 1 && rw.ssa().value(results[0]).ty() == rw.ssa().value(dst).ty() {
            rw.replace(op, &[dst]);
        } else if results.is_empty() {
            rw.erase(op);
        } else {
            return false;
        }
        true
    }
}

/// 就地比较的长度上限（字节）：两边各至多两次整数读
const SMALL_CMP: u64 = 16;

/// `llvm.call @memcmp / @bcmp(a, b, n)`，`n` 是不超过 [`SMALL_CMP`] 的常量、结果只用来和 0 比相等 / 不等（同 LLVM
/// ExpandMemCmp 的"只判相等"）：两边各读成整数直接比，不调库函数。`n` 不是 1 / 2 / 4 / 8 时读两段，后一段贴着末尾、
/// 与前一段重叠（3 字节：`i16` 读 0、1；13 字节：`i64` 读 0、5），两段的异或或起来和 0 比。`i8` / `i16` 的读零扩展到 `i32` 再比。
/// syn 的 `ident == "fn"`、`starts_with("r#")`：长度先比过，到这里是常量；原来 73 处 `memcmp` 调用里 52 处如此
struct SmallCompareCall;

impl<'a> Rule<'a> for SmallCompareCall {
    type Root = llvm::CallOp;

    fn may_match(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        callee_named(ssa, op, |n| n == "memcmp" || n == "bcmp")
    }

    fn rewrite(&self, r: &llvm::CallOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        let Some(&[a, b, len]) = analysis::libc_args(ctx, r, "memcmp").or_else(|| analysis::libc_args(ctx, r, "bcmp")) else { return false };
        let Some(n) = ssa.const_u64(len).filter(|&n| (1..=SMALL_CMP).contains(&n)) else { return false };
        let &[res] = ssa.op(op).results() else { return false };
        // 用到结果的都是 `icmp eq / ne 结果, 0`：（op，谓词）
        let mut cmps: Vec<(OpId, llvm::ICmpPredicate)> = Vec::new();
        for u in ssa.value(res).uses() {
            let Some(ic) = ssa.op(u.op).get::<llvm::ICmpOp>() else { return false };
            let other = if ic.lhs == res { ic.rhs } else { ic.lhs };
            if !matches!(ic.predicate, llvm::ICmpPredicate::Eq | llvm::ICmpPredicate::Ne) || other == res || ssa.const_u64(other) != Some(0) {
                return false;
            }
            cmps.push((u.op, ic.predicate));
        }
        if cmps.is_empty() {
            return false;
        }
        // 一段的宽度：不超过 n 的最大的 1 / 2 / 4 / 8；不够时再读贴着末尾的一段
        let w = if n >= 8 { 8 } else { 1u64 << n.ilog2() };
        let ty = ctx.int(8 * w as u32);
        let h_res = ty;
        let cmp_ty = ctx.int(8 * w.max(4) as u32);
        let h_cmp = cmp_ty;
        let pty = ssa.value(a).ty();
        let one = || Some(ctx.attr(AttrData::int(1, Some(Ty::I64))));
        let read = |rw: &mut Rewriter<'_, 'a>, p: ValueId, off: u64| {
            let addr = if off == 0 {
                p
            } else {
                let g = llvm::GEPOp { base: p, raw_constant_indices: ctx.dense_array(32, &[off as i64]), elem_type: ctx.attr(AttrData::Type(Ty::I8)), res: pty, ..Default::default() };
                rw.create_value(&g, op)
            };
            let v = rw.create_value(&llvm::LoadOp { addr, alignment: one(), res: h_res, ..Default::default() }, op);
            // 不足 32 位的零扩展到 32 位再比：窄的读本来就零扩展，在 `i8` / `i16` 上比要先各做一次符号扩展
            if w < 4 { rw.create_value(&llvm::ZExtOp { arg: v, res: h_cmp, ..Default::default() }, op) } else { v }
        };
        let (x, y) = (read(rw, a, 0), read(rw, b, 0));
        let (lhs, rhs) = if n == w {
            (x, y)
        } else {
            let (x2, y2) = (read(rw, a, n - w), read(rw, b, n - w));
            let d1 = rw.create_value(&llvm::XOrOp { lhs: x, rhs: y, res: h_cmp, ..Default::default() }, op);
            let d2 = rw.create_value(&llvm::XOrOp { lhs: x2, rhs: y2, res: h_cmp, ..Default::default() }, op);
            let d = rw.create_value(&llvm::OrOp { lhs: d1, rhs: d2, res: h_cmp, ..Default::default() }, op);
            let zero = rw.create_value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(0, Some(cmp_ty.clone()))), res: h_cmp, ..Default::default() }, op);
            (d, zero)
        };
        for (o, predicate) in cmps {
            rw.replace_with(o, &llvm::ICmpOp { lhs, rhs, predicate, res: mlircontext::Ty::I1, ..Default::default() });
        }
        rw.erase(op);
        true
    }
}

/// 读合并（同 LLVM InstCombine / AggressiveInstCombine 的 load combine）：`or` 树里 N（2 / 4 / 8）个
/// `zext(load i8 p + k) << 8j`，字节地址连续、同一块里、中间没有写内存的 op：
/// 移位按地址递增（小端）→ 一次 `load iN`；按地址递减（大端，`from_be_bytes`）→ `load iN` + `llvm.intr.bswap`；结果更宽再 `zext`
struct LoadCombine;

/// 根 `r` 的 `or` 树的叶子，从左到右（只穿过本身没有别处用到的内层 `or`）
fn or_leaves(ssa: &StaticSingleAssignment<'_>, r: &llvm::OrOp) -> Vec<ValueId> {
    let mut out = Vec::new();
    let mut todo = alloc::vec![r.rhs, r.lhs];
    while let Some(v) = todo.pop() {
        match ssa.value(v).defining::<llvm::OrOp>() {
            Some(o) if ssa.value(v).uses().len() == 1 => todo.extend([o.rhs, o.lhs]),
            _ => out.push(v),
        }
    }
    out
}

/// 叶子 `zext(load i8 p) << s`（`s` 可为 0）：（读的 op，地址基址，偏移，移位）
fn byte_leaf(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<(OpId, ValueId, i64, u64)> {
    let (x, s) = match ssa.value(v).defining::<llvm::ShlOp>() {
        Some(sh) => (sh.lhs, ssa.const_u64(sh.rhs)?),
        None => (v, 0),
    };
    let z = ssa.value(x).defining::<llvm::ZExtOp>()?;
    let lop = ssa.value(z.arg).defining_op()?;
    let l = ssa.op(lop).get::<llvm::LoadOp>()?;
    if l.res != mlircontext::Ty::I8 || l.volatile_ || l.ordering.is_some_and(|o| o != llvm::AtomicOrdering::NotAtomic) {
        return None;
    }
    let (base, off) = analysis::decompose(ssa, l.addr);
    Some((lop, base, off, s))
}

/// 同一块里 `from` 之后、`to` 之前（都不含）有没有可能改到 `p` 所指对象的 op
pub(super) fn writes_between(rw: &Rewriter<'_, '_>, from: OpId, to: OpId, p: ValueId) -> bool {
    let ssa = rw.ssa();
    let root = root_of(ssa, p);
    core::iter::successors(ssa.op(from).next(), |&o| ssa.op(o).next()).take_while(|&o| o != to).any(|o| may_write(rw, o, root, false))
}

impl<'a> Rule<'a> for LoadCombine {
    type Root = llvm::OrOp;

    fn rewrite(&self, r: &llvm::OrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        let res = ssa.op(op).results()[0];
        // 外层还有 `or` 时留给外层合
        if ssa.value(res).uses().iter().any(|u| ssa.op(u.op).is::<llvm::OrOp>()) {
            return false;
        }
        let Some(w) = Shaped::int_width_of(r.res, ctx).map(|(w, _)| w) else { return false };
        let leaves = or_leaves(ssa, r);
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
        if writes_between(rw, first, op, base) {
            return false;
        }
        // 最低字节的地址
        let Some(lo_op) = bytes.iter().find(|b| b.2 == lo).map(|b| b.0) else { return false };
        let Some(addr) = ssa.op(lo_op).get::<llvm::LoadOp>().map(|l| l.addr) else { return false };
        let one = || Some(ctx.attr(AttrData::int(1, Some(Ty::I64))));
        let nt = ctx.int(u32::try_from(8 * n).unwrap_or(64));
        let h_res = nt;
        let mut v = rw.create_value(&llvm::LoadOp { addr, alignment: one(), res: h_res, ..Default::default() }, op);
        if !le {
            v = rw.create_value(&llvm::ByteSwapOp { in_: v, res: nt, ..Default::default() }, op);
        }
        if u32::try_from(8 * n).unwrap_or(0) < w {
            v = rw.create_value(&llvm::ZExtOp { arg: v, res: r.res, ..Default::default() }, op);
        }
        rw.replace(op, &[v]);
        true
    }
}

/// 从复制的目的读改成从源读（同 LLVM GVN 的 memcpy → load 转发）：同一块里 `memcpy(D ← S, n)`
/// （n 常量、非易变）之后 `load T, D + off`，`0 ≤ off`、`off + size(T) ≤ n`，两者之间没有可能改到 S 或 D 的写时，读改成
/// `load T, S + off`（对齐按 1，别名域不带：那是 D 那一侧的）。读不必等复制完成，复制之后若没人再读 D 也好删。
/// core::slice::sort 的插入排序（sort_by_key 的 `(u32, u64)`）：每步 `memcpy(dst ← src, 16)` 之后马上从 dst 读 u32 键，
/// 选出来是 `str x6, [x2]; ldr w3, [x2]`
struct LoadFromCopy;

/// [`LoadFromCopy`] 往前找复制时至多看几个 op
const LDCPY_WINDOW: usize = 16;

impl<'a> Rule<'a> for LoadFromCopy {
    type Root = llvm::LoadOp;

    fn rewrite(&self, r: &llvm::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if r.volatile_ || r.ordering.is_some_and(|o| o != llvm::AtomicOrdering::NotAtomic) {
            return false;
        }
        let ssa = rw.ssa();
        let Some(size) = layout::size_of(ctx, &LlvmLayout::<P64>::new(), r.res) else { return false };
        let (lb, lo) = analysis::decompose(ssa, r.addr);
        let mut at = ssa.op(op).prev();
        let mut between: Vec<OpId> = Vec::new();
        let mut found = None;
        for _ in 0..LDCPY_WINDOW {
            let Some(o) = at else { break };
            if let Some(m) = ssa.op(o).get::<llvm::MemcpyOp>()
                && ctx.attr_data(m.is_volatile).as_bool() == Some(false)
                && let Some(n) = ssa.const_u64(m.len)
            {
                let (db, d_off) = analysis::decompose(ssa, m.dst);
                let off = lo - d_off;
                if db == lb && off >= 0 && (off as u64).checked_add(size).is_some_and(|e| e <= n) {
                    found = Some((m.src, m.dst, off));
                    break;
                }
            }
            between.push(o);
            at = ssa.op(o).prev();
        }
        let Some((src, dst, off)) = found else { return false };
        // 源与目的同一个基址（`memcpy(p ← p)` 之类）：换过去还是同一处，会反复改写
        if analysis::decompose(ssa, src).0 == lb {
            return false;
        }
        // 之间的 op 都改不到 S 与 D
        let (sr, dr) = (root_of(ssa, src), root_of(ssa, dst));
        if between.iter().any(|&o| may_write(rw, o, sr, false) || may_write(rw, o, dr, false)) {
            return false;
        }
        let addr = if off == 0 {
            src
        } else {
            let res_id = rw.ssa().value(src).ty();
            rw.create_value(
                &llvm::GEPOp {
                    base: src,
                    raw_constant_indices: ctx.dense_array(32, &[off]),
                    elem_type: ctx.attr(AttrData::Type(Ty::I8)),
                    res: res_id,
                    ..Default::default()
                },
                op,
            )
        };
        let one = Some(ctx.attr(AttrData::int(1, Some(Ty::I64))));
        rw.replace_with(op, &llvm::LoadOp { addr, alignment: one, res: r.res, ..Default::default() })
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
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        let Some(w) = Shaped::int_width_of(r.res, ctx).map(|(w, _)| w).filter(|&w| w % 8 == 0 && (16..=64).contains(&w)) else { return false };
        if r.volatile_ || r.ordering.is_some_and(|o| o != llvm::AtomicOrdering::NotAtomic) {
            return false;
        }
        let n = (w / 8) as i64;
        let (base, lo) = analysis::decompose(ssa, r.addr);
        let root = root_of(ssa, base);
        // 从读往前找：（字节偏移，宽度字节数，值）
        let mut parts: Vec<(i64, i64, ValueId)> = Vec::new();
        let mut covered = 0u64;
        let full = (1u64 << n) - 1;
        for o in core::iter::successors(ssa.op(op).prev(), |&o| ssa.op(o).prev()) {
            if covered == full {
                break;
            }
            let x = ssa.op(o);
            if x.is::<llvm::StoreOp>() {
                let &[value, addr] = x.operands() else { return false };
                let (sb, so) = analysis::decompose(ssa, addr);
                let Some(k) = Shaped::int_width_of(ssa.value(value).ty(), ctx).map(|(k, _)| k).filter(|&k| k % 8 == 0 && k <= 64) else { return false };
                if sb != base || x.get::<llvm::StoreOp>().is_none_or(|st| st.volatile_) {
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
                parts.push((off, len, value));
                continue;
            }
            if may_write(rw, o, root, false) {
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
                x = rw.create_value(&llvm::ZExtOp { arg: x, res: ty, ..Default::default() }, op);
            }
            if off > 0 {
                let h_res = ty;
                let sh = rw.create_value(&llvm::ConstantOp { value: ctx.attr(AttrData::int((off * 8) as i128, Some(ty.clone()))), res: h_res, ..Default::default() }, op);
                x = rw.create_value(&llvm::ShlOp { lhs: x, rhs: sh, res: ty, ..Default::default() }, op);
            }
            acc = Some(match acc {
                None => x,
                Some(a) => rw.create_value(&llvm::OrOp { lhs: a, rhs: x, res: ty, ..Default::default() }, op),
            });
        }
        let Some(v) = acc else { return false };
        rw.replace(op, &[v]);
        true
    }
}

/// 登记到 instcombine
/// 地址拆成（基址, 动态下标的 x, 字节偏移）：先剥常量偏移的 gep，再认一个动态下标的 gep（下标是 `x + c` 时 c 折进偏移）
fn split_addr(ssa: &StaticSingleAssignment<'_>, p: ValueId) -> (ValueId, Option<ValueId>, i64) {
    let ctx = ssa.ctx();
    let (b, off) = analysis::decompose(ssa, p);
    let Some(g) = ssa.value(b).defining::<llvm::GEPOp>() else { return (b, None, off) };
    let (Some(&d), 1) = (g.dynamic_indices.first(), g.dynamic_indices.len()) else { return (b, None, off) };
    let size = match ctx.attr_data(g.elem_type) {
        AttrData::Type(t) => layout::size_of(ctx, &LlvmLayout::<P64>::new(), *t),
        _ => None,
    };
    let (Some(size), AttrData::DenseArray { values, .. }) = (size, ctx.attr_data(g.raw_constant_indices)) else { return (b, None, off) };
    if values.len() != 1 {
        return (b, None, off);
    }
    let (gb, go) = analysis::decompose(ssa, g.base);
    let (x, c) = match ssa.value(d).defining::<llvm::AddOp>().and_then(|a| ssa.const_u64(a.rhs).map(|c| (a.lhs, c as i64))) {
        Some((x, c)) => (x, c),
        None => (d, 0),
    };
    match c.checked_mul(size as i64).and_then(|c| c.checked_add(off)).and_then(|c| c.checked_add(go)) {
        Some(o) => (gb, Some(x), o),
        None => (b, None, off),
    }
}

/// 可识别的对象（同 LLVM isIdentifiedObject）：`alloca`、全局量的地址、带 `llvm.noalias` 的函数参数；两个不同的互不重叠
fn identified(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> bool {
    let ctx = ssa.ctx();
    match ssa.value(v).def() {
        mlircontext::Def::Result(o, _) => ssa.op(o).is::<llvm::AllocaOp>() || ssa.op(o).is::<llvm::AddressOfOp>(),
        mlircontext::Def::Arg(b, i) => {
            let Some(f) = ssa.block(b).parent_op().and_then(|f| ssa.op(f).get::<llvm::LLVMFuncOp>()) else { return false };
            let entry = ssa.block(b).parent().and_then(|r| ssa.region(r).blocks().first().copied());
            let Some(AttrData::Array(all)) = f.arg_attrs.map(|x| ctx.attr_data(x)) else { return false };
            entry == Some(b) && matches!(all.get(i as usize).map(|x| ctx.attr_data(*x)), Some(AttrData::Dict(d)) if d.iter().any(|n| ctx.sym_str(n.0) == "llvm.noalias"))
        }
        _ => false,
    }
}

/// 可能读写内存的 op（访存不明的、volatile / 原子的都算；栈上分配不算）：不能跨过它挪写
fn touches_memory(rw: &Rewriter<'_, '_>, o: OpId) -> bool {
    rw.dialects().effects(rw.ctx(), rw.ssa(), o).is_none_or(|acc| acc.iter().any(|a| a.resource == AccessResource::Memory))
}

/// 相邻读写合并（同 LLVM DAGCombiner 的 MergeConsecutiveStores 对"读了就写"的那种）：同一块里
/// `store (load p), q` 之后 `store (load p+n), q+n`（n 字节，1 / 2 / 4），两个读各只给自己的写用 → 一次 2n 字节的读与写。
/// itoa 的两位数字 `buf[i] = PAIRS[d]; buf[i+1] = PAIRS[d+1]`：两对 ldrb / strb 换成一对 ldrh / strh。
/// 条件：第一个读到第二个写之间，除了这两对读写，只有不碰内存的 op（第二个读之外不再有读）；第一个写不能改到第二个读的
/// 地方（同一基址时看偏移，不同基址时两边都要是可识别对象）
struct StoreMerge;

impl<'a> Rule<'a> for StoreMerge {
    type Root = llvm::StoreOp;

    fn rewrite(&self, r: &llvm::StoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        let simple_store = |st: &llvm::StoreOp| !st.volatile_ && st.ordering.is_none_or(|o| o == llvm::AtomicOrdering::NotAtomic);
        let simple_load = |l: &llvm::LoadOp| !l.volatile_ && l.ordering.is_none_or(|o| o == llvm::AtomicOrdering::NotAtomic);
        if !simple_store(r) {
            return false;
        }
        let Some(w) = Shaped::int_width_of(ssa.value(r.value).ty(), ctx).map(|(w, _)| w).filter(|w| matches!(w, 8 | 16 | 32)) else { return false };
        let n = i64::from(w / 8);
        let Some(b) = ssa.op(op).parent_block() else { return false };
        let Some(l2op) = ssa.value(r.value).defining_op().filter(|&o| ssa.op(o).parent_block() == Some(b) && ssa.value(r.value).uses().len() == 1) else { return false };
        let Some(l2) = ssa.op(l2op).get::<llvm::LoadOp>().filter(|l| simple_load(l)) else { return false };
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        let Some(at) = ops.iter().position(|&o| o == op) else { return false };
        // 往前找第一个写
        let mut s1 = None;
        for (k, &o) in ops[..at].iter().enumerate().rev() {
            if ssa.op(o).is::<llvm::StoreOp>() {
                s1 = Some(k);
                break;
            }
            if o != l2op && touches_memory(rw, o) {
                return false;
            }
        }
        let Some(k1) = s1 else { return false };
        let s1op = ops[k1];
        let Some(st1) = ssa.op(s1op).get::<llvm::StoreOp>().filter(|s| simple_store(s)) else { return false };
        if Shaped::int_width_of(ssa.value(st1.value).ty(), ctx).map(|(x, _)| x) != Some(w) || ssa.value(st1.value).uses().len() != 1 {
            return false;
        }
        let Some(l1op) = ssa.value(st1.value).defining_op().filter(|&o| ssa.op(o).parent_block() == Some(b)) else { return false };
        let Some(l1) = ssa.op(l1op).get::<llvm::LoadOp>().filter(|l| simple_load(l)) else { return false };
        let Some(k0) = ops.iter().position(|&o| o == l1op) else { return false };
        // 第一个读到第一个写之间不写内存；第二个读在两个写之间或第一个写之前
        if k0 > k1 || writes_between(rw, l1op, s1op, l1.addr) {
            return false;
        }
        let Some(k2) = ops.iter().position(|&o| o == l2op) else { return false };
        if k2 < k0 {
            return false;
        }
        let (qb, qi, qo) = split_addr(ssa, st1.addr);
        let (qb2, qi2, qo2) = split_addr(ssa, r.addr);
        let (pb, pi, po) = split_addr(ssa, l1.addr);
        let (pb2, pi2, po2) = split_addr(ssa, l2.addr);
        if (qb, qi) != (qb2, qi2) || qo2 != qo + n || (pb, pi) != (pb2, pi2) || po2 != po + n {
            return false;
        }
        // 合并后的读提前到第一个读处、合并后的写推后到第二个写处：第一个写与源（p .. p+2n）不能重叠
        let apart = if (qb, qi) == (pb, pi) { qo + n <= po || po + 2 * n <= qo } else { qb != pb && identified(ssa, qb) && identified(ssa, pb) };
        if !apart {
            return false;
        }
        let one = || Some(ctx.attr(AttrData::int(1, Some(Ty::I64))));
        let (src, dst) = (l1.addr, st1.addr);
        let h_res = ctx.int(2 * w);
        let v = rw.create_value(&llvm::LoadOp { addr: src, alignment: one(), res: h_res, ..Default::default() }, l1op);
        rw.create(&llvm::StoreOp { value: v, addr: dst, alignment: one(), ..Default::default() }, op);
        rw.erase(op);
        rw.erase(s1op);
        rw.erase(l2op);
        rw.erase(l1op);
        true
    }
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(SelfCopy).add(SelfMove).add(SelectCopy);
    t.add(MemSwap);
    t.add(LoadFromCopy);
    t.add(HeapWriteOnly);
    t.add(WriteOnlyAlloca).add(MemcpyForward).add(MemmoveForward(MemcpyForward)).add(CopyFromUninit).add(MoveFromUninit).add(SmallMemcpy).add(SmallMemmove).add(SmallCopyCall).add(SmallCompareCall).add(StoreForward).add(LoadCombine).add(StoreMerge);
}

#[cfg(test)]
mod tests {
    use mlircontext::StaticSingleAssignment;
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use crate::{InstCombine, PassCx, PassManager};

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(InstCombine::new()).run((&crate::test_exec(), PassCx::new(&ctx, &ds)), &mut ssa).unwrap();
        ds.print((&crate::test_exec(), &ctx), &ssa, false)
    }

    /// 写 `if b { "true" } else { "false" }`：长度 4 / 5 二选一的复制按条件分两路定长复制（4 字节那路成一次读写）；
    /// 有一边太长、或长度不是常量时不分
    #[test]
    fn select_length_copy() {
        let f = |a: &str| {
            format!(
                r#"llvm.func @f(%d: !llvm.ptr, %t: !llvm.ptr, %e: !llvm.ptr, %b: i1, %n: i64) {{
  %a = llvm.mlir.constant({a} : i64) : i64
  %five = llvm.mlir.constant(5 : i64) : i64
  %s = llvm.select %b, %t, %e : i1, !llvm.ptr
  %l = llvm.select %b, %a, %five : i1, i64
  "llvm.intr.memcpy"(%d, %s, %l) <{{isVolatile = false}}> : (!llvm.ptr, !llvm.ptr, i64) -> ()
  llvm.return
}}
"#
            )
        };
        let got = run(&f("4"));
        assert!(!got.contains("llvm.select") && got.contains("llvm.cond_br"), "{got}");
        assert!(got.contains("llvm.load %arg1") && got.contains("(%arg0, %arg2, "), "两路各用各的源：{got}");
        let got = run(&f("40"));
        assert!(got.contains("llvm.select") && !got.contains("llvm.cond_br"), "{got}");
        let got = run(&f("4").replace("%b, %a, %five", "%b, %n, %five"));
        assert!(!got.contains("llvm.cond_br"), "{got}");
    }

    /// 两万个 `or` 连成一串：在小栈的线程上也走得完（读合并要收整棵 `or` 树的叶子）
    #[test]
    #[cfg_attr(miri, ignore = "两万个 op，Miri 太慢")]
    fn long_or_chain_on_a_small_stack() {
        let body: String = (1..=20_000).map(|i| alloc::format!("  %v{i} = llvm.or %v{}, %{} : i64\n", i - 1, if i % 2 == 0 { "a" } else { "b" })).collect();
        let src = alloc::format!("llvm.func @f(%v0: i64, %a: i64, %b: i64) -> i64 {{\n{body}  llvm.return %v20000 : i64\n}}\n");
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let ctx = Context::new();
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), &src).unwrap();
        let ssa = StaticSingleAssignment::new(&mut cfg);
        let f = ssa.block(ssa.cfg().top()).first_op().unwrap();
        let entry = ssa.region(ssa.op(f).regions()[0]).blocks()[0];
        let ret = ssa.block(entry).last_op().unwrap();
        let root = ssa.value(ssa.op(ret).operands()[0]).defining::<super::llvm::OrOp>().unwrap();
        let leaves = std::thread::scope(|s| std::thread::Builder::new().stack_size(256 << 10).spawn_scoped(s, || super::or_leaves(&ssa, &root)).unwrap().join().unwrap());
        // 从左到右：最里面的 %v0 在最前，之后 %b、%a 交替
        let args = ssa.block(entry).args();
        assert_eq!(leaves.len(), 20_001);
        assert!(leaves[0] == args[0] && leaves[1..].iter().enumerate().all(|(i, &v)| v == args[2 - i % 2]));
    }

    /// 经两个临时槽的复制链 S → T1 → T2 → D：转发成一次从 S 复制，两个临时槽删掉；两次复制之间写了 S 时不转发
    #[test]
    fn memcpy_chain_forwarding() {
        let f = |clobber: &str| {
            alloc::format!(
                r#"llvm.func @g(!llvm.ptr)
llvm.func @f(%d: !llvm.ptr, %x: i64) {{
  %n = llvm.mlir.constant(32 : i64) : i64
  %s = llvm.alloca %n x i8 {{alignment = 8 : i64}} : (i64) -> !llvm.ptr
  %t1 = llvm.alloca %n x i8 {{alignment = 8 : i64}} : (i64) -> !llvm.ptr
  %t2 = llvm.alloca %n x i8 {{alignment = 8 : i64}} : (i64) -> !llvm.ptr
  llvm.call @g(%s) : (!llvm.ptr) -> ()
  "llvm.intr.memcpy"(%t1, %s, %n) <{{isVolatile = false}}> : (!llvm.ptr, !llvm.ptr, i64) -> ()
  {clobber}
  "llvm.intr.memcpy"(%t2, %t1, %n) <{{isVolatile = false}}> : (!llvm.ptr, !llvm.ptr, i64) -> ()
  "llvm.intr.memcpy"(%d, %t2, %n) <{{isVolatile = false}}> : (!llvm.ptr, !llvm.ptr, i64) -> ()
  llvm.return
}}
"#
            )
        };
        let got = run(&f(""));
        assert_eq!(got.matches("llvm.alloca").count(), 1, "{got}");
        assert_eq!(got.matches("llvm.intr.mem").count(), 1, "{got}");
        let got = run(&f("llvm.store %x, %s : i64, !llvm.ptr"));
        assert!(got.matches("llvm.alloca").count() >= 2, "写了 S 不转发：{got}");
    }

    /// 跨块：第一次复制在分支前、第二次在汇合块；一臂写了 S 时不转发
    #[test]
    fn memcpy_forwarding_across_blocks() {
        let f = |arm: &str| {
            alloc::format!(
                r#"llvm.func @g(!llvm.ptr)
llvm.func @f(%d: !llvm.ptr, %x: i64, %c: i1) {{
  %n = llvm.mlir.constant(32 : i64) : i64
  %s = llvm.alloca %n x i8 {{alignment = 8 : i64}} : (i64) -> !llvm.ptr
  %t = llvm.alloca %n x i8 {{alignment = 8 : i64}} : (i64) -> !llvm.ptr
  llvm.call @g(%s) : (!llvm.ptr) -> ()
  "llvm.intr.memcpy"(%t, %s, %n) <{{isVolatile = false}}> : (!llvm.ptr, !llvm.ptr, i64) -> ()
  llvm.cond_br %c, ^bb1, ^bb2
^bb1:
  {arm}
  llvm.br ^bb2
^bb2:
  "llvm.intr.memcpy"(%d, %t, %n) <{{isVolatile = false}}> : (!llvm.ptr, !llvm.ptr, i64) -> ()
  llvm.return
}}
"#
            )
        };
        let got = run(&f(""));
        assert_eq!(got.matches("llvm.alloca").count(), 1, "{got}");
        let got = run(&f("llvm.store %x, %s : i64, !llvm.ptr"));
        assert_eq!(got.matches("llvm.alloca").count(), 2, "一臂写了 S 不转发：{got}");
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

    /// 4 字节的 memmove 调用、8 字节内建 memcpy 换成 load + store；3 字节的内建 memcpy 与库调用都不动（不再在中端拆成
    /// i16 + i8：拆开的碎片被 SROA 提升、跨调用溢出；交给选指令按重叠读写展开，同 LLVM）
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
        assert!(f.contains("-> i32") && f.contains("-> i64") && !f.contains("-> i16"), "{got}");
        assert_eq!(f.matches("llvm.store").count(), 2, "{got}");
        assert!(!f.contains("@memmove(") && f.contains("@memcpy(") && f.matches("llvm.intr.memcpy").count() == 1, "{got}");
        assert!(f.contains("llvm.return %arg0"), "{got}");
    }

    /// 常量长度、只判相等的 `memcmp` / `bcmp`：4 字节一次 `load i32` 直接比；5 字节两段 `i32`（读 0、1）异或再或；
    /// 结果当数用（返回出去）、长度 17、长度不是常量的不动
    #[test]
    fn small_compares() {
        let f = |name: &str, len: &str, tail: &str| {
            alloc::format!(
                r#"module {{
  llvm.func @memcmp(!llvm.ptr, !llvm.ptr, i64) -> i32
  llvm.func @bcmp(!llvm.ptr, !llvm.ptr, i64) -> i32
  llvm.func @f(%a: !llvm.ptr, %b: !llvm.ptr, %n: i64) -> {ret} {{
    %c2 = llvm.mlir.constant(2 : i64) : i64
    %c3 = llvm.mlir.constant(3 : i64) : i64
    %c4 = llvm.mlir.constant(4 : i64) : i64
    %c5 = llvm.mlir.constant(5 : i64) : i64
    %c17 = llvm.mlir.constant(17 : i64) : i64
    %z = llvm.mlir.constant(0 : i32) : i32
    %r = llvm.call @{name}(%a, %b, {len}) : (!llvm.ptr, !llvm.ptr, i64) -> i32
{tail}
  }}
}}
"#,
                ret = if tail.contains("icmp") { "i1" } else { "i32" }
            )
        };
        let eq = "    %e = llvm.icmp \"eq\" %r, %z : i32\n    llvm.return %e : i1";
        let ne = "    %e = llvm.icmp \"ne\" %z, %r : i32\n    llvm.return %e : i1";
        let body = |got: &str| String::from(&got[got.find("@f(").unwrap()..]);
        let four = body(&run(&f("memcmp", "%c4", eq)));
        assert!(!four.contains("llvm.call") && four.matches("-> i32").count() == 2 && four.contains("\"eq\"") && !four.contains("llvm.xor"), "{four}");
        let five = body(&run(&f("bcmp", "%c5", ne)));
        assert!(!five.contains("llvm.call") && five.matches("-> i32").count() == 4 && five.matches("llvm.xor").count() == 2 && five.contains("llvm.or") && five.contains("\"ne\""), "{five}");
        assert!(five.matches("llvm.getelementptr").count() == 2 && five.contains("[1]"), "{five}");
        // 不足 4 字节的读零扩展到 i32 再比（2 字节：两次 `load i16`；3 字节：`i16` 读 0、1 共四次）
        let two = body(&run(&f("memcmp", "%c2", eq)));
        assert!(!two.contains("llvm.call") && two.matches("-> i16").count() == 2 && two.matches("llvm.zext").count() == 2 && two.contains("\"eq\"") && two.contains(": i32"), "{two}");
        let three = body(&run(&f("bcmp", "%c3", ne)));
        assert!(!three.contains("llvm.call") && three.matches("-> i16").count() == 4 && three.matches("llvm.zext").count() == 4 && three.matches("llvm.xor").count() == 2, "{three}");
        for (len, tail) in [("%c4", "    llvm.return %r : i32"), ("%c17", eq), ("%n", eq)] {
            let kept = body(&run(&f("memcmp", len, tail)));
            assert!(kept.contains("llvm.call @memcmp"), "{kept}");
        }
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

    /// 夹在中间的 op 能不能越过按访存事实看，四条规则一致（两字节拼 u16、四字节拼 u32、窄写拼宽读、两次相邻读写合并）：
    /// 改不到所读对象的（只算数的内建函数、写别的私有栈槽）越过；调用、原子的读、写同一个对象（下标是变量也一样）不越过
    #[test]
    fn ops_in_between() {
        let head = r#"llvm.func @g()
llvm.func @f(%q: !llvm.ptr, %d: !llvm.ptr {llvm.noalias}, %i: i64, %v: i8, %n: i32) -> i32 {
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %o = llvm.alloca %c1 x i8 : (i64) -> !llvm.ptr
  %a = llvm.alloca %c1 x !llvm.array<16 x i8> : (i64) -> !llvm.ptr
"#;
        let clear = ["", "%x = llvm.intr.ctpop(%n) : (i32) -> i32", "llvm.store %v, %o : i8, !llvm.ptr"];
        let block = ["llvm.call @g() : () -> ()", "%x = llvm.load %q atomic acquire {alignment = 1 : i64} : !llvm.ptr -> i8", "llvm.store volatile %v, %q : i8, !llvm.ptr"];
        let bytes = |n: usize, base: &str, mid: &str| {
            let mut s = alloc::string::String::from(head);
            for k in 0..n {
                s += &alloc::format!("  %g{k} = llvm.getelementptr {base}[{k}] : (!llvm.ptr) -> !llvm.ptr, i8\n  %b{k} = llvm.load %g{k} : !llvm.ptr -> i8\n  %z{k} = llvm.zext %b{k} : i8 to i32\n");
                if k == 0 {
                    s += &alloc::format!("  {mid}\n");
                }
            }
            s += "  %r0 = llvm.or %z0, %z0 : i32\n";
            for k in 1..n {
                s += &alloc::format!("  %k{k} = llvm.mlir.constant({} : i32) : i32\n  %s{k} = llvm.shl %z{k}, %k{k} : i32\n  %r{k} = llvm.or %r{}, %s{k} : i32\n", 8 * k, k - 1);
            }
            s + &alloc::format!("  llvm.return %r{} : i32\n}}\n", n - 1)
        };
        for (n, wide) in [(2, "-> i16"), (4, "-> i32")] {
            for mid in clear {
                assert!(run(&bytes(n, "%d", mid)).contains(wide), "{n} 字节越过 {mid:?}");
            }
            for mid in block {
                // `@f` 自己的返回类型也是 i32：只看读
                let got = run(&bytes(n, "%d", mid));
                assert!(!got.lines().any(|l| l.contains("llvm.load") && l.ends_with(wide)), "{n} 字节不越过 {mid:?}：{got}");
            }
        }
        // 所读对象是下标为变量的私有栈槽：写同一个栈槽的别处也可能写到它
        let on_stack = |mid: &str| bytes(2, "%e", mid).replace("  %g0 =", "  %e = llvm.getelementptr %a[%i] : (!llvm.ptr, i64) -> !llvm.ptr, i8\n  %g0 =");
        assert!(run(&on_stack("llvm.store %v, %o : i8, !llvm.ptr")).lines().any(|l| l.contains("llvm.load") && l.ends_with("-> i16")));
        let got = run(&on_stack("llvm.store %v, %a : i8, !llvm.ptr"));
        assert!(!got.lines().any(|l| l.contains("llvm.load") && l.ends_with("-> i16")), "{got}");
        // 窄写拼宽读
        let forward = |mid: &str| {
            alloc::format!("{head}  %h = llvm.trunc %n : i32 to i16\n  %p1 = llvm.getelementptr %d[2] : (!llvm.ptr) -> !llvm.ptr, i8\n  llvm.store %h, %d : i16, !llvm.ptr\n  llvm.store %h, %p1 : i16, !llvm.ptr\n  {mid}\n  %w = llvm.load %d : !llvm.ptr -> i32\n  llvm.return %w : i32\n}}\n")
        };
        // 两次相邻读写合并
        let pair = |mid: &str| {
            alloc::format!("{head}  %q1 = llvm.getelementptr %a[1] : (!llvm.ptr) -> !llvm.ptr, i8\n  %d1 = llvm.getelementptr %d[1] : (!llvm.ptr) -> !llvm.ptr, i8\n  %b0 = llvm.load %a : !llvm.ptr -> i8\n  llvm.store %b0, %d : i8, !llvm.ptr\n  {mid}\n  %b1 = llvm.load %q1 : !llvm.ptr -> i8\n  llvm.store %b1, %d1 : i8, !llvm.ptr\n  llvm.return %n : i32\n}}\n")
        };
        let whole = |got: &str| !got.lines().any(|l| l.contains("llvm.load") && l.ends_with("-> i32"));
        let merged = |got: &str| got.lines().any(|l| l.contains("llvm.load") && l.ends_with("-> i16"));
        for mid in &clear[..2] {
            assert!(whole(&run(&forward(mid))) && merged(&run(&pair(mid))), "越过 {mid:?}");
        }
        for mid in block {
            assert!(!whole(&run(&forward(mid))) && !merged(&run(&pair(mid))), "不越过 {mid:?}");
        }
    }

    /// 一个块里许多次调用与读：个数到八倍，用时不该接近六十四倍（原来每条读都先把整个块收成表）
    #[test]
    fn many_loads_in_one_block() {
        let took = |n: usize| {
            let body: alloc::string::String = (0..n).map(|i| alloc::format!("  %v{i} = llvm.load %p : !llvm.ptr -> i32\n  llvm.call @g(%v{i}) : (i32) -> ()\n")).collect();
            let src = alloc::format!("llvm.func @g(i32)\nllvm.func @f(%p: !llvm.ptr) {{\n{body}  llvm.return\n}}\n");
            (0..3)
                .map(|_| {
                    let at = std::time::Instant::now();
                    assert_eq!(run(&src).matches("llvm.load").count(), n);
                    at.elapsed()
                })
                .min()
                .unwrap()
        };
        // 机器忙时单独一轮会偏，有一轮落在线内就算；真是平方级的每轮都在六十四倍上下
        let rounds: Vec<_> = (0..10).map(|_| (took(1000), took(8000))).take_while(|&(a, b)| b >= a * 20).collect();
        assert!(rounds.len() < 10, "1000 次与 8000 次，十轮都超出：{rounds:?}");
    }

    /// itoa 的两位数字：从表里逐字节读、逐字节写到 noalias 的缓冲区 → 一次 i16 读写；目标不是可识别对象（可能指进表里）时不合并
    #[test]
    fn store_merge_digit_pair() {
        let body = |attr: &str| alloc::format!(r#"module {{
  llvm.mlir.global internal constant @T("0001020304") : !llvm.array<10 x i8>
  llvm.func @f(%buf: !llvm.ptr {attr}, %i: i64, %d: i64) {{
    %c1 = llvm.mlir.constant(1 : i64) : i64
    %t = llvm.mlir.addressof @T : !llvm.ptr
    %q0 = llvm.getelementptr inbounds %buf[%i] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.array<1 x i8>
    %p0 = llvm.getelementptr inbounds %t[%d] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.array<1 x i8>
    %a = llvm.load %p0 : !llvm.ptr -> i8
    llvm.store %a, %q0 : i8, !llvm.ptr
    %i1 = llvm.add %i, %c1 : i64
    %q1 = llvm.getelementptr inbounds %buf[%i1] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.array<1 x i8>
    %d1 = llvm.add %d, %c1 : i64
    %p1 = llvm.getelementptr inbounds %t[%d1] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.array<1 x i8>
    %b = llvm.load %p1 : !llvm.ptr -> i8
    llvm.store %b, %q1 : i8, !llvm.ptr
    llvm.return
  }}
}}
"#);
        let got = run(&body("{llvm.noalias}"));
        assert!(got.contains("-> i16") && !got.contains("-> i8"), "{got}");
        let got = run(&body(""));
        assert!(!got.contains("-> i16"), "目标可能指进表里，不合并：{got}");
    }
}

/// 跨块转发时第一次（块 `i1`）与第二次（块 `i2`）之间的块：从 `i1` 往后走得到、又能往前走到 `i2` 的块。
/// 两次复制在同一个环上也行，只看不再经过 `i1` 的路（走到 `i1` 记下但不再往下走）。`i1` 或 `i2`
/// 自己落在其中（两块在经过中间块的环上）时为 `None`
fn between<G: crate::analysis::Flow>(g: &G, i1: usize, i2: usize) -> Option<Vec<mlircontext::BlockId>> {
    let stop = Some(i1);
    let reach = |start: &[usize], forward: bool| {
        let mut seen = alloc::vec![false; g.len()];
        let mut work = start.to_vec();
        while let Some(x) = work.pop() {
            if core::mem::replace(&mut seen[x], true) || Some(x) == stop {
                continue;
            }
            work.extend_from_slice(if forward { g.succs(x) } else { g.preds(x) });
        }
        seen
    };
    let (fwd, bwd) = (reach(g.succs(i1), true), reach(g.preds(i2), false));
    let mid: Vec<usize> = (0..g.len()).filter(|&x| fwd[x] && bwd[x] && Some(x) != stop).collect();
    if mid.contains(&i1) || mid.contains(&i2) {
        return None;
    }
    Some(mid.into_iter().map(|x| g.block(x)).collect())
}
