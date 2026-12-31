//! `StackColoring`（`llvm-stack-coloring`）：活跃范围互不重叠的栈对象合用一个槽（同 LLVM `StackColoring`），
//! 接在选指令之前，帧变小、访存更集中。
//!
//! 活跃范围来自 `llvm.intr.lifetime.start` / `end`（rustc 的 `StorageLive` / `StorageDead`）：
//! - 候选：入口块里、个数是常量、元素大小已知的 `llvm.alloca`，有标记、且标记直接落在它上面；没有标记的一律不合；
//! - 数据流（前向，交汇取并）："可能已开始"：块入口活着的 = 各前驱出口活着的并；块内按标记开始 / 结束；
//! - 检查：它的每个使用者（地址经 `gep` 派生的也算）都在它活着的位置上，否则不合（防优化把访问挪出了标记的范围）；
//!   地址经别的途径派生（`select`、块参数、`ptrtoint` 等）的也不合；
//! - 合并：按大小从大到小贪心，放进第一个成员都和它不重叠的槽；槽取成员里最大的尺寸与对齐，成员都改用槽的地址。
//!
//! 最后删掉函数里所有 lifetime 标记（合并后它们已不对应单个对象；选指令本来也不要它们）。

use core::marker::PhantomData;
use alloc::vec;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{AttrData, BlockId, IdMap, OpId, Ty, ValueId};
use mlirformat::dialects::llvm;
use mlircontext::At;
use mlirformat::ConstQuery;

use crate::analysis::{slot_lifetimes, LiveSpan};
use crate::layout::{is_llvm_ptr, LlvmLayout, PtrWidth, P64};
use crate::{Pass, PassError, PassRewriter};

/// 栈槽着色
/// 指针宽度是类型参数（[`P64`] / [`P32`]）
pub struct StackColoring<P = P64>(PhantomData<fn() -> P>);

impl<P> Default for StackColoring<P> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<P> StackColoring<P> {
    pub fn new() -> Self {
        Self::default()
    }
}

impl<P: PtrWidth, E: Executor + Sync> Pass<E> for StackColoring<P> {
    fn name(&self) -> &str {
        "llvm-stack-coloring"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, op: OpId) -> Result<(), PassError> {
        let funcs: Vec<OpId> = rw.ssa().op(op).preorder().filter(|&o| rw.ssa().op(o).is::<llvm::LLVMFuncOp>()).collect();
        let layout = LlvmLayout::<P>::new();
        for f in funcs {
            color(rw, f, &layout);
        }
        Ok(())
    }
}

/// 一个候选栈对象
struct Slot {
    alloca: OpId,
    ptr: ValueId,
    size: u64,
    align: u64,
    /// 活着的区间：（块，从第几个 op 起，到第几个 op 止（含））
    live: Vec<LiveSpan>,
}

fn color<P: PtrWidth>(rw: &mut PassRewriter<'_, '_>, f: OpId, layout: &LlvmLayout<P>) {
    let ctx = rw.ctx();
    let Some(&region) = rw.ssa().op(f).regions().first() else { return };
    let blocks: Vec<BlockId> = rw.ssa().region(region).blocks().to_vec();
    let Some(&entry) = blocks.first() else { return };
    let markers: Vec<OpId> = blocks
        .iter()
        .flat_map(|&b| rw.ssa().block(b).ops().collect::<Vec<_>>())
        .filter(|&o| rw.ssa().op(o).is::<llvm::LifetimeStartOp>() || rw.ssa().op(o).is::<llvm::LifetimeEndOp>())
        .collect();
    if markers.is_empty() {
        return;
    }
    // 候选
    let mut slots: Vec<Slot> = Vec::new();
    let mut index: IdMap<ValueId, usize> = IdMap::default();
    for o in rw.ssa().block(entry).ops().collect::<Vec<_>>() {
        let Some(a) = rw.ssa().op(o).get::<llvm::AllocaOp>() else { continue };
        let AttrData::Type(elem) = ctx.attr_data(a.elem_type) else { continue };
        let (Some(n), Some((esize, ealign))) = (rw.ssa().const_int(a.array_size), crate::layout::size_align(ctx, layout, *elem)) else { continue };
        let Some(n) = n.as_i64().and_then(|n| u64::try_from(n).ok()) else { continue };
        let align = a.alignment.and_then(|a| ctx.attr_data(a).as_i64()).map_or(ealign, |x| (x as u64).max(1));
        let ptr = rw.ssa().op(o).results()[0];
        let marked = rw.ssa().value(ptr).uses().iter().any(|u| rw.ssa().op(u.op).is::<llvm::LifetimeStartOp>());
        if !marked || n == 0 || esize == 0 {
            continue;
        }
        index.insert(ptr, slots.len());
        slots.push(Slot { alloca: o, ptr, size: esize * n, align, live: Vec::new() });
    }
    if slots.len() < 2 {
        erase_markers(rw, &markers);
        return;
    }
    let k = slots.len();
    // 标记：op → （对象，开始？）
    let mut mark: IdMap<OpId, (usize, bool)> = IdMap::default();
    for &o in &markers {
        let (p, start) = match (rw.ssa().op(o).get::<llvm::LifetimeStartOp>(), rw.ssa().op(o).get::<llvm::LifetimeEndOp>()) {
            (Some(s), _) => (s.ptr, true),
            (_, Some(e)) => (e.ptr, false),
            _ => continue,
        };
        if let Some(&i) = index.get(&p) {
            mark.insert(o, (i, start));
        }
    }
    let ops: Vec<Vec<OpId>> = blocks.iter().map(|&b| rw.ssa().block(b).ops().collect()).collect();
    for (s, live) in slots.iter_mut().zip(slot_lifetimes(rw.ssa(), &blocks, &ops, &mark, k)) {
        s.live = live;
    }
    // 每个对象的使用者都在它活着的位置上，地址只经 gep 派生
    let pos: IdMap<OpId, (BlockId, usize)> = blocks.iter().zip(&ops).flat_map(|(&b, os)| os.iter().enumerate().map(move |(j, &o)| (o, (b, j)))).collect();
    let mut ok = vec![true; k];
    for (i, s) in slots.iter().enumerate() {
        let mut work = vec![s.ptr];
        while let Some(p) = work.pop() {
            for u in rw.ssa().value(p).uses() {
                if mark.contains_key(&u.op) {
                    continue;
                }
                let Some(&(b, j)) = pos.get(&u.op) else {
                    ok[i] = false;
                    continue;
                };
                if !s.live.iter().any(|&(lb, from, to)| lb == b && from <= j && j <= to) {
                    ok[i] = false;
                }
                if let Some(g) = rw.ssa().op(u.op).get::<llvm::GEPOp>()
                    && g.base == p
                {
                    work.push(rw.ssa().op(u.op).results()[0]);
                } else if !rw.ssa().op(u.op).is::<llvm::LoadOp>() && !rw.ssa().op(u.op).is::<llvm::CallOp>() && rw.ssa().op(u.op).results().iter().any(|&r| is_llvm_ptr(ctx, rw.ssa().value(r).ty())) {
                    // 结果可能还是这块内存的地址（select 等）：不追，不合
                    ok[i] = false;
                }
            }
            if !ok[i] {
                break;
            }
        }
    }
    let overlap = |a: &Slot, b: &Slot| a.live.iter().any(|&(ab, af, at)| b.live.iter().any(|&(bb, bf, bt)| ab == bb && af <= bt && bf <= at));
    // 贪心着色：大的先放
    let mut order: Vec<usize> = (0..k).filter(|&i| ok[i]).collect();
    order.sort_by_key(|&i| core::cmp::Reverse(slots[i].size));
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for i in order {
        match groups.iter_mut().find(|g| g.iter().all(|&j| !overlap(&slots[i], &slots[j]))) {
            Some(g) => g.push(i),
            None => groups.push(vec![i]),
        }
    }
    // 入口块里各 op 的次序（挪组长用）
    let entry_pos: IdMap<OpId, usize> = rw.ssa().block(entry).ops().enumerate().map(|(i, o)| (o, i)).collect();
    for g in groups.iter().filter(|g| g.len() > 1) {
        let leader = g[0];
        let align = g.iter().map(|&i| slots[i].align).max().unwrap_or(1);
        if let Some(mut a) = rw.ssa().op(slots[leader].alloca).get::<llvm::AllocaOp>() {
            a.alignment = Some(ctx.attr(AttrData::int(align as i128, Some(Ty::I64))));
            rw.update(slots[leader].alloca, &a);
        }
        // 组长（最大的）挪到组里最早的那个 alloca 处：成员可能在入口块里、组长定义之前就被用到，替换后不能先用后定义
        let first = g.iter().map(|&i| slots[i].alloca).min_by_key(|&o| entry_pos.get(&o).copied().unwrap_or(usize::MAX));
        if let Some(first) = first
            && first != slots[leader].alloca
        {
            // 组长的个数操作数也要在那之前定义：入口块里排在后面的常量一起挪；不是常量就不合这一组
            let Some(n) = rw.ssa().op(slots[leader].alloca).get::<llvm::AllocaOp>().map(|a| a.array_size) else { continue };
            match rw.ssa().value(n).defining_op() {
                Some(d) if entry_pos.get(&d).is_some_and(|&p| p > entry_pos.get(&first).copied().unwrap_or(0)) => {
                    if !rw.ssa().op(d).is::<llvm::ConstantOp>() {
                        continue;
                    }
                    rw.move_to(d, At::Before(first));
                }
                _ => {}
            }
            rw.move_to(slots[leader].alloca, At::Before(first));
        }
        let to = slots[leader].ptr;
        for &i in &g[1..] {
            rw.replace_all_uses(slots[i].ptr, to);
            rw.erase(slots[i].alloca);
        }
    }
    erase_markers(rw, &markers);
}

fn erase_markers(rw: &mut PassRewriter<'_, '_>, markers: &[OpId]) {
    for &o in markers {
        if rw.ssa().op(o).exists() {
            rw.erase(o);
        }
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::{Context, StaticSingleAssignment};
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(StackColoring::<P64>::new()).run(&crate::test_exec(), &ds, &crate::Behaviors::upstream(&ds), &mut ssa).unwrap();
        ds.print((&crate::test_exec(), &ctx), &ssa, false)
    }

    /// 两个栈对象的活跃范围（lifetime.start .. end）先后不重叠：合用一个槽，标记删掉
    #[test]
    fn disjoint_lifetimes_share_a_slot() {
        let src = r#"llvm.func @f(%v: i64) {
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %a = llvm.alloca %c1 x i64 : (i64) -> !llvm.ptr
  %b = llvm.alloca %c1 x i64 : (i64) -> !llvm.ptr
  llvm.intr.lifetime.start %a : !llvm.ptr
  llvm.store %v, %a : i64, !llvm.ptr
  llvm.intr.lifetime.end %a : !llvm.ptr
  llvm.intr.lifetime.start %b : !llvm.ptr
  llvm.store %v, %b : i64, !llvm.ptr
  llvm.intr.lifetime.end %b : !llvm.ptr
  llvm.return
}
"#;
        let out = run(src);
        assert_eq!(out.matches("llvm.alloca").count(), 1, "{out}");
        assert!(!out.contains("lifetime"), "{out}");
        assert_eq!(out.matches("llvm.store").count(), 2, "{out}");
    }

    /// 活跃范围重叠：各留各的槽
    #[test]
    fn overlapping_lifetimes_keep_two_slots() {
        let src = r#"llvm.func @f(%v: i64) {
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %a = llvm.alloca %c1 x i64 : (i64) -> !llvm.ptr
  %b = llvm.alloca %c1 x i64 : (i64) -> !llvm.ptr
  llvm.intr.lifetime.start %a : !llvm.ptr
  llvm.intr.lifetime.start %b : !llvm.ptr
  llvm.store %v, %a : i64, !llvm.ptr
  llvm.store %v, %b : i64, !llvm.ptr
  llvm.intr.lifetime.end %a : !llvm.ptr
  llvm.intr.lifetime.end %b : !llvm.ptr
  llvm.return
}
"#;
        let out = run(src);
        assert_eq!(out.matches("llvm.alloca").count(), 2, "{out}");
    }

    /// 没有 lifetime 标记的对象一律不合
    #[test]
    fn unmarked_allocas_are_left_alone() {
        let src = r#"llvm.func @f(%v: i64) {
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %a = llvm.alloca %c1 x i64 : (i64) -> !llvm.ptr
  %b = llvm.alloca %c1 x i64 : (i64) -> !llvm.ptr
  llvm.store %v, %a : i64, !llvm.ptr
  llvm.store %v, %b : i64, !llvm.ptr
  llvm.return
}
"#;
        let out = run(src);
        assert_eq!(out.matches("llvm.alloca").count(), 2, "{out}");
    }
}
