//! 先序、后序遍历：在随机嵌套的 IR 上与照定义写的递归对照次序
use alloc::vec::Vec;

use mlircontext::{Context, IdSet, OpId, OperationState};

use super::{At, SsaCfg};

fn op(ssa: &mut SsaCfg<'_>, regions: usize) -> OpId {
    ssa.create("t.op", OperationState { regions: alloc::vec![1; regions], ..Default::default() })
}

/// 照定义写的递归：（先序，后序）
fn plain(ssa: &SsaCfg<'_>, o: OpId, skip: &IdSet<OpId>, pre: &mut Vec<OpId>, post: &mut Vec<OpId>) {
    pre.push(o);
    if !skip.contains(&o) {
        for &r in ssa.op(o).regions() {
            for &b in ssa.region(r).blocks() {
                for c in ssa.block(b).ops() {
                    plain(ssa, c, skip, pre, post);
                }
            }
        }
    }
    post.push(o);
}

fn preorder(ssa: &SsaCfg<'_>, root: OpId, skip: &IdSet<OpId>) -> Vec<OpId> {
    let (mut out, mut walk) = (Vec::new(), ssa.op(root).preorder());
    while let Some(o) = walk.next() {
        out.push(o);
        if skip.contains(&o) {
            walk.skip_regions();
        }
    }
    out
}

#[test]
fn walks_match_the_recursion() {
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as usize
    };
    let (mut nested, mut leaves) = (0, 0);
    for _ in 0..200 {
        let ctx = Context::new();
        let mut ssa = SsaCfg::new(&ctx);
        let root = op(&mut ssa, 2);
        let mut all = alloc::vec![root];
        // 每次挑一个已有的 op，往它的某个 region 里加块、加 op
        for _ in 0..next(60) {
            let at = all[next(all.len())];
            let regions = ssa.op(at).regions().to_vec();
            if regions.is_empty() {
                continue;
            }
            let r = regions[next(regions.len())];
            let blocks = ssa.region(r).blocks().to_vec();
            let b = if blocks.is_empty() || next(3) == 0 { ssa.region_mut(r).add_block() } else { blocks[next(blocks.len())] };
            let made = op(&mut ssa, next(3));
            ssa.op_mut(made).insert(At::End(b));
            all.push(made);
        }
        let some: IdSet<OpId> = all.iter().copied().skip(1).filter(|_| next(4) == 0).collect();
        for skip in [IdSet::default(), some, IdSet::from_iter([root])] {
            for &from in &all {
                let (mut pre, mut post) = (Vec::new(), Vec::new());
                plain(&ssa, from, &skip, &mut pre, &mut post);
                assert_eq!(preorder(&ssa, from, &skip), pre);
                assert_eq!(ssa.op(from).postorder_skipping(|o| skip.contains(&o)), post);
                if skip.is_empty() {
                    assert_eq!(ssa.op(from).preorder().collect::<Vec<_>>(), pre);
                    assert_eq!(ssa.op(from).postorder(), post);
                }
                if skip.contains(&from) {
                    assert_eq!((pre.len(), post.len()), (1, 1));
                    if ssa.op(from).regions().is_empty() { leaves += 1 } else { nested += 1 }
                }
            }
        }
    }
    assert!(nested > 200 && leaves > 100, "跳过的 op 里带 region 的 {nested} 个，不带的 {leaves} 个");
}

/// 套得很深也不占调用栈
#[test]
fn walks_do_not_use_the_stack() {
    let ctx = Context::new();
    let mut ssa = SsaCfg::new(&ctx);
    let mut all = alloc::vec![op(&mut ssa, 1)];
    for i in 0..50_000 {
        let r = ssa.op(all[i]).region(0);
        let b = ssa.region_mut(r).add_block();
        let inner = op(&mut ssa, 1);
        ssa.op_mut(inner).insert(At::End(b));
        all.push(inner);
    }
    let walks = || (ssa.op(all[0]).preorder().collect::<Vec<_>>(), ssa.op(all[0]).postorder());
    let (pre, mut post) = std::thread::scope(|s| std::thread::Builder::new().stack_size(256 << 10).spawn_scoped(s, walks).unwrap().join().unwrap());
    post.reverse();
    assert!(pre == all && post == all);
}
