//! 先序、后序遍历：在随机嵌套的 IR 上与照定义写的递归对照次序
use mlircontext::{At, Context, ControlFlowGraph, IdSet, OpId, Operation};

fn op(cfg: &mut ControlFlowGraph, regions: usize) -> OpId {
    cfg.create((0..regions).fold(Operation::default(), |o, _| o.with_region()))
}

/// 照定义写的递归：（先序，后序）
fn plain(cfg: &ControlFlowGraph, o: OpId, skip: &IdSet<OpId>, pre: &mut Vec<OpId>, post: &mut Vec<OpId>) {
    pre.push(o);
    if !skip.contains(&o) {
        for &r in cfg.op(o).regions() {
            for &b in cfg.region(r).blocks() {
                for c in cfg.block(b).ops() {
                    plain(cfg, c, skip, pre, post);
                }
            }
        }
    }
    post.push(o);
}

fn preorder(cfg: &ControlFlowGraph, root: OpId, skip: &IdSet<OpId>) -> Vec<OpId> {
    let (mut out, mut walk) = (Vec::new(), cfg.op(root).preorder());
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
        let mut cfg = ControlFlowGraph::new(&ctx);
        let root = op(&mut cfg, 2);
        let mut all = vec![root];
        // 每次挑一个已有的 op，往它的某个 region 里加块、加 op
        for _ in 0..next(60) {
            let at = all[next(all.len())];
            let regions = cfg.op(at).regions().to_vec();
            if regions.is_empty() {
                continue;
            }
            let r = regions[next(regions.len())];
            let blocks = cfg.region(r).blocks().to_vec();
            let b = if blocks.is_empty() || next(3) == 0 { cfg.region_mut(r).add_block() } else { blocks[next(blocks.len())] };
            let made = op(&mut cfg, next(3));
            cfg.op_mut(made).insert(At::End(b));
            all.push(made);
        }
        let some: IdSet<OpId> = all.iter().copied().skip(1).filter(|_| next(4) == 0).collect();
        for skip in [IdSet::default(), some, IdSet::from_iter([root])] {
            for &from in &all {
                let (mut pre, mut post) = (Vec::new(), Vec::new());
                plain(&cfg, from, &skip, &mut pre, &mut post);
                assert_eq!(preorder(&cfg, from, &skip), pre);
                if skip.is_empty() {
                    assert_eq!(cfg.op(from).preorder().collect::<Vec<_>>(), pre);
                    assert_eq!(cfg.op(from).postorder(), post);
                }
                if skip.contains(&from) {
                    assert_eq!((pre.len(), post.len()), (1, 1));
                    if cfg.op(from).regions().is_empty() { leaves += 1 } else { nested += 1 }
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
    let mut cfg = ControlFlowGraph::new(&ctx);
    let all: Vec<OpId> = (0..50_001).map(|_| op(&mut cfg, 1)).collect();
    // 由里往外套：放进去时外层还没有祖先，查环不用走长链
    for w in all.windows(2).rev() {
        let r = cfg.op(w[0]).regions()[0];
        let b = cfg.region_mut(r).add_block();
        cfg.op_mut(w[1]).insert(At::End(b));
    }
    let walks = || (cfg.op(all[0]).preorder().collect::<Vec<_>>(), cfg.op(all[0]).postorder());
    let (pre, mut post) = std::thread::scope(|s| std::thread::Builder::new().stack_size(256 << 10).spawn_scoped(s, walks).unwrap().join().unwrap());
    post.reverse();
    assert!(pre == all && post == all);
}
