//! `CommonSubexpressionElimination`：公共子表达式消除（对应 MLIR 的 `-cse`）。
//!
//! - 按支配关系分作用域做值编号：块内自上而下，多块区域沿支配树向下继承；进入 `IsIsolatedFromAbove` 的 op 时换一张新表。
//! - 两个 op 相同：同一种 op、同样的操作数、属性、props、结果类型；没有 region、没有 successor、不是终结符。
//! - 副作用查 pass 自己保存的 [`EffectsTable`]：没有副作用的 op 随处可合并；只读的 op 只与同一块里、
//!   中间没有写的前一个相同 op 合并；其余不合并。
//! - 与 MLIR 一样，顺带删掉遇到的 trivially dead 的 op。

use std::collections::HashMap;

use mlircontext::{Context, OpId, RegionId, Traits, ValueId};
use mlirformat::{Exec, SsaCfg};

use crate::{EffectKind, EffectsTable, Pass, PassCx, PassError};

/// 公共子表达式消除
pub struct CommonSubexpressionElimination {
    effects: EffectsTable,
}

impl Default for CommonSubexpressionElimination {
    fn default() -> Self {
        Self { effects: EffectsTable::upstream() }
    }
}

impl CommonSubexpressionElimination {
    /// 登记了上游方言副作用的公共子表达式消除
    pub fn new() -> Self {
        Self::default()
    }

    /// 副作用表：外部扩展在这里登记自己的 op
    pub fn effects_mut(&mut self) -> &mut EffectsTable {
        &mut self.effects
    }
}

impl Pass for CommonSubexpressionElimination {
    fn name(&self) -> &str {
        "cse"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let mut w = Walk {
            effects: &self.effects,
            ctx: cx.ctx(),
        };
        w.regions(ssa, op, &mut Table::default());
        Ok(())
    }
}

/// 分作用域的表：键（op 编号、操作数）→ 先出现的 op；`log` 记录插入顺序，退出作用域时撤销
#[derive(Default)]
struct Table {
    map: HashMap<(u32, Vec<ValueId>), Vec<OpId>>,
    log: Vec<(u32, Vec<ValueId>)>,
}

impl Table {
    fn mark(&self) -> usize {
        self.log.len()
    }

    fn undo(&mut self, mark: usize) {
        while self.log.len() > mark {
            let k = self.log.pop().expect("log");
            if let Some(v) = self.map.get_mut(&k) {
                v.pop();
                if v.is_empty() {
                    self.map.remove(&k);
                }
            }
        }
    }

    fn push(&mut self, key: (u32, Vec<ValueId>), op: OpId) {
        self.map.entry(key.clone()).or_default().push(op);
        self.log.push(key);
    }
}

struct Walk<'t> {
    effects: &'t EffectsTable,
    ctx: &'t Context,
}

impl Walk<'_> {
    /// `op` 的各个 region
    fn regions(&mut self, ssa: &mut SsaCfg<'_>, op: OpId, t: &mut Table) {
        for r in ssa.regions(op).to_vec() {
            self.region(ssa, r, t);
        }
    }

    fn region(&mut self, ssa: &mut SsaCfg<'_>, r: RegionId, t: &mut Table) {
        let blocks = ssa.blocks(r).to_vec();
        if blocks.is_empty() {
            return;
        }
        if blocks.len() == 1 {
            let m = t.mark();
            self.block(ssa, blocks[0], t);
            t.undo(m);
            return;
        }
        // 多块：沿支配树先序走，每个块一个作用域，继承支配者的表；不可达的块不处理
        let index = |b| blocks.iter().position(|&x| x == b);
        let succs: Vec<Vec<usize>> = blocks
            .iter()
            .map(|&b| ssa.last_op(b).map_or_else(Vec::new, |o| ssa.successors(o).iter().filter_map(|&s| index(s)).collect()))
            .collect();
        let dominator = immediate_dominators(&succs);
        let mut children = vec![Vec::new(); blocks.len()];
        for (i, d) in dominator.iter().enumerate() {
            if let Some(d) = *d
                && i != 0
            {
                children[d].push(i);
            }
        }
        self.dom_walk(ssa, &blocks, &children, 0, t);
    }

    fn dom_walk(&mut self, ssa: &mut SsaCfg<'_>, blocks: &[mlircontext::BlockId], children: &[Vec<usize>], i: usize, t: &mut Table) {
        let m = t.mark();
        self.block(ssa, blocks[i], t);
        for &c in &children[i] {
            self.dom_walk(ssa, blocks, children, c, t);
        }
        t.undo(m);
    }

    fn block(&mut self, ssa: &mut SsaCfg<'_>, b: mlircontext::BlockId, t: &mut Table) {
        let ops: Vec<OpId> = ssa.block_ops(b).collect();
        for o in ops {
            if !ssa.contains(o) {
                continue;
            }
            if self.effects.trivially_dead(self.ctx, ssa, o) {
                ssa.erase(o);
                continue;
            }
            if !ssa.regions(o).is_empty() {
                if self.ctx.has_trait(ssa.op(o), Traits::IS_ISOLATED_FROM_ABOVE) {
                    self.regions(ssa, o, &mut Table::default());
                } else {
                    self.regions(ssa, o, t);
                }
                continue;
            }
            self.simplify(ssa, o, t);
        }
    }

    /// 与表里相同的 op 合并，否则登记
    fn simplify(&mut self, ssa: &mut SsaCfg<'_>, o: OpId, t: &mut Table) {
        let op = ssa.op(o);
        let Some(kind) = op.kind() else { return };
        if ssa.results(o).is_empty() || !ssa.successors(o).is_empty() || self.ctx.has_trait(op, Traits::IS_TERMINATOR) {
            return;
        }
        let Some(effects) = self.effects.of(self.ctx, ssa, o) else { return };
        if effects.iter().any(|e| e.kind != EffectKind::Read) {
            return;
        }
        let read_only = !effects.is_empty();
        let key = (kind, ssa.operands(o).to_vec());
        let found = t
            .map
            .get(&key)
            .and_then(|cs| cs.iter().rev().copied().find(|&c| same(ssa, c, o) && (!read_only || self.no_write_between(ssa, c, o))));
        match found {
            Some(c) => {
                let (old, new) = (ssa.results(o).to_vec(), ssa.results(c).to_vec());
                for (a, b) in old.into_iter().zip(new) {
                    ssa.replace_all_uses(a, b);
                }
                ssa.erase(o);
            }
            None => t.push(key, o),
        }
    }

    /// `a` 与 `b` 在同一块里，`a` 在前，中间的 op 都不写内存
    fn no_write_between(&self, ssa: &SsaCfg<'_>, a: OpId, b: OpId) -> bool {
        if ssa.parent_block(a) != ssa.parent_block(b) {
            return false;
        }
        let mut x = ssa.next_op(a);
        while let Some(o) = x
            && o != b
        {
            match self.effects.of(self.ctx, ssa, o) {
                Some(es) if es.iter().all(|e| e.kind == EffectKind::Read || e.kind == EffectKind::Alloc) => {}
                _ => return false,
            }
            x = ssa.next_op(o);
        }
        x == Some(b)
    }
}

/// 两个同种、同操作数的 op 其余部分也相同
fn same(ssa: &SsaCfg<'_>, a: OpId, b: OpId) -> bool {
    let (x, y) = (ssa.op(a), ssa.op(b));
    x.attrs() == y.attrs() && x.props() == y.props() && x.result_types() == y.result_types()
}

/// 各节点的直接支配者（节点 0 为入口，指向自己；不可达的为 `None`）。Cooper–Harvey–Kennedy 迭代算法
fn immediate_dominators(succs: &[Vec<usize>]) -> Vec<Option<usize>> {
    let n = succs.len();
    // 逆后序
    let mut order = Vec::with_capacity(n);
    let mut seen = vec![false; n];
    let mut stack = vec![(0usize, 0usize)];
    seen[0] = true;
    while let Some((v, i)) = stack.pop() {
        if let Some(&s) = succs[v].get(i) {
            stack.push((v, i + 1));
            if !seen[s] {
                seen[s] = true;
                stack.push((s, 0));
            }
        } else {
            order.push(v);
        }
    }
    order.reverse();
    let mut rpo = vec![usize::MAX; n];
    for (i, &v) in order.iter().enumerate() {
        rpo[v] = i;
    }
    let mut preds = vec![Vec::new(); n];
    for (v, ss) in succs.iter().enumerate() {
        for &s in ss {
            preds[s].push(v);
        }
    }
    let mut idom: Vec<Option<usize>> = vec![None; n];
    idom[0] = Some(0);
    let intersect = |idom: &[Option<usize>], mut a: usize, mut b: usize| {
        while a != b {
            while rpo[a] > rpo[b] {
                a = idom[a].expect("processed");
            }
            while rpo[b] > rpo[a] {
                b = idom[b].expect("processed");
            }
        }
        a
    };
    let mut changed = true;
    while changed {
        changed = false;
        for &v in order.iter().skip(1) {
            let mut new = None;
            for &p in &preds[v] {
                if idom[p].is_some() {
                    new = Some(new.map_or(p, |q| intersect(&idom, p, q)));
                }
            }
            if new != idom[v] {
                idom[v] = new;
                changed = true;
            }
        }
    }
    idom
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::dialects::{arith, builtin, func};
    use mlirformat::{Dialect, Dialects, parse, print};
    use moremath::ThreadSingle;

    use super::*;
    use crate::PassManager;

    fn setup() -> (Context, Dialects) {
        let mut b = builtin::BuiltinDialect::default();
        b.register_op::<builtin::ModuleOp>();
        let mut f = func::FuncDialect::default();
        f.register_op::<func::FuncOp>();
        f.register_op::<func::Return>();
        f.register_op::<func::Call>();
        let mut a = arith::ArithDialect::default();
        a.register_op::<arith::Constant>();
        a.register_op::<arith::AddI>();
        a.register_op::<arith::MulI>();
        let mut d = Dialects::new();
        d.add(b);
        d.add(f);
        d.add(a);
        let mut ctx = Context::new();
        d.declare_traits(&mut ctx);
        (ctx, d)
    }

    fn run(pm: PassManager, src: &str) -> String {
        let (ctx, ds) = setup();
        let mut ssa = parse(&ds, &ctx, src, &moremath::ThreadSingle).unwrap();
        pm.run(PassCx::new(&ctx, &ds), &mut ssa, &ThreadSingle).unwrap();
        print(&ds, &ctx, &ssa, false, &moremath::ThreadSingle)
    }

    /// 相同的常量与运算合并，属性不同的不合并
    #[test]
    fn merges_equal_ops() {
        let src = "func.func @f(%arg0: i32) -> i32 {
  %c1_i32 = arith.constant 1 : i32
  %c1_i32_0 = arith.constant 1 : i32
  %c2_i32 = arith.constant 2 : i32
  %0 = arith.addi %arg0, %c1_i32 : i32
  %1 = arith.addi %arg0, %c1_i32_0 : i32
  %2 = arith.muli %0, %1 : i32
  %3 = arith.muli %2, %c2_i32 : i32
  return %3 : i32
}
";
        let want = "func.func @f(%arg0: i32) -> i32 {
  %c1_i32 = arith.constant 1 : i32
  %c2_i32 = arith.constant 2 : i32
  %0 = arith.addi %arg0, %c1_i32 : i32
  %1 = arith.muli %0, %0 : i32
  %2 = arith.muli %1, %c2_i32 : i32
  return %2 : i32
}
";
        assert_eq!(run(PassManager::on("func.func").add(CommonSubexpressionElimination::new()), src), want);
    }

    /// 有副作用的 op 不合并
    #[test]
    fn keeps_side_effects() {
        let src = "func.func @g() -> i32
func.func @f() -> i32 {
  %0 = call @g() : () -> i32
  %1 = call @g() : () -> i32
  %2 = arith.addi %0, %1 : i32
  return %2 : i32
}
";
        assert_eq!(run(PassManager::on("func.func").add(CommonSubexpressionElimination::new()), src), src);
    }

    /// 隔离的 op（func.func）里不复用外面的值
    #[test]
    fn isolated_from_above() {
        let src = "module {
  %c1_i32 = arith.constant 1 : i32
  func.func @f() -> i32 {
    %c1_i32_0 = arith.constant 1 : i32
    return %c1_i32_0 : i32
  }
  func.func @g() -> i32 {
    %c1_i32_0 = arith.constant 1 : i32
    return %c1_i32_0 : i32
  }
}
";
        let out = run(PassManager::on("builtin.module").add(CommonSubexpressionElimination::new()), src);
        assert_eq!(out.matches("arith.constant 1").count(), 2, "{out}");
    }

    /// 菱形：入口支配全部，两个分支互不支配，汇合点由入口直接支配；不可达的节点为 None
    #[test]
    fn dominators() {
        let succs = vec![vec![1, 2], vec![3], vec![3], vec![], vec![3]];
        assert_eq!(immediate_dominators(&succs), vec![Some(0), Some(0), Some(0), Some(0), None]);
        // 循环：0 → 1 → 2 → 1，2 → 3
        let succs = vec![vec![1], vec![2], vec![1, 3], vec![]];
        assert_eq!(immediate_dominators(&succs), vec![Some(0), Some(0), Some(1), Some(2)]);
    }
}
