//! `CommonSubexpressionElimination`：公共子表达式消除（对应 MLIR 的 `-cse`）。
//!
//! - 按支配关系分作用域做值编号：块内自上而下，多块区域沿支配树向下继承；进入 `IsIsolatedFromAbove` 的 op 时换一张新表。
//! - 两个 op 相同：同一种 op、同样的操作数、属性、props、结果类型；没有 region、没有 successor、不是终结符。
//! - 副作用查注册表（[`MemEffects`]，op 声明的访存事实）：没有副作用的 op 随处可合并；只读的 op 只与同一块里、
//!   中间没有写的前一个相同 op 合并；其余不合并。
//! - 与 MLIR 一样，顺带删掉遇到的 trivially dead 的 op。


use core::hash::{BuildHasher, BuildHasherDefault};

use functable::MultiThreadExecutor;
use mlircontext::{Context, IdHasher, IdMap, IdSet, OpId, RegionId, Traits, ValueId};
use smallvec::SmallVec;
use mlirformat::{AccessKind, Dialects, SsaCfg};

use moremath::DomTree;
use crate::passes::manager::{isolated_children, run_each};
use crate::alias::MemEffects;
use crate::{Pass, PassCx, PassError};

/// 公共子表达式消除
#[derive(Default)]
pub struct CommonSubexpressionElimination;

impl CommonSubexpressionElimination {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for CommonSubexpressionElimination {
    fn name(&self) -> &str {
        "cse"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        // 多线程时，直接子 op 中隔离的（函数一类）先各自借出并行处理：进入隔离的 op 本来就换新表，互不影响；
        // 之后这里的遍历仍按原顺序判断它们是否 trivially dead，但不再进入
        // 单线程也同样先逐个借出处理（不看线程数），任何线程数产物逐字节相同
        let mut skip = IdSet::default();
        let children = isolated_children(cx.ctx(), ssa, op);
        if children.len() > 1 {
            run_each(self, cx, ssa, children.clone(), exec)?;
            skip.extend(children);
        }
        eliminate(cx.dialects(), cx.ctx(), ssa, op, &skip);
        Ok(())
    }

    /// 成组按函数跑完各函数之后：模块顶层再消除一遍，不进入各函数（顶层没人用的常量等）
    fn run_top<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let skip: IdSet<OpId> = isolated_children(cx.ctx(), ssa, op).into_iter().collect();
        eliminate(cx.dialects(), cx.ctx(), ssa, op, &skip);
        Ok(())
    }
}

/// 在 `op` 之下消除一遍（单线程，不进入 `skip` 里的 op）；有改动返回 `true`。规范化的 `cse-between-iterations` 也用它
pub(super) fn eliminate(effects: &Dialects, ctx: &Context, ssa: &mut SsaCfg<'_>, op: OpId, skip: &IdSet<OpId>) -> bool {
    let mut w = Walk { effects, ctx, skip, dead: Vec::new(), graph: false, changed: false, runs: 0 };
    w.regions(ssa, op, &mut Table::default());
    ssa.erase_ops(&w.dead);
    w.changed || !w.dead.is_empty()
}

/// 分作用域的表：键 → 先出现的 op；`log` 记录插入顺序，退出作用域时撤销
#[derive(Default)]
struct Table {
    map: IdMap<Key, SmallVec<[OpId; 1]>>,
    log: Vec<Key>,
}

/// 表的键：op 编号、所在的无写段（没有副作用的 op 为 0）、属性的散列与操作数。只读的 op 同段才可合并，段号进了键，前面各段的
/// 相同 op 就不必逐个比、也不必从候选一路走过来找有没有写（同一地址反复读写的长块里那是平方级的）（没有属性这一项时，不同的常量全在一个键下逐个比，常量多时是平方级的）。操作数多是一两个，放栈上（编译速度：原来每登记一个 op 分配三次——键、键的副本、候选表）
type Key = (u32, u32, u64, SmallVec<[ValueId; 4]>);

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

    fn push(&mut self, key: Key, op: OpId) {
        self.map.entry(key.clone()).or_default().push(op);
        self.log.push(key);
    }
}

struct Walk<'t> {
    effects: &'t Dialects,
    ctx: &'t Context,
    /// 已经各自处理过的隔离子 op：不再进入
    skip: &'t IdSet<OpId>,
    /// 要删的 op，走完一起删：长块里成千上万个用同一个值时，逐个摘掉使用是平方级的
    dead: Vec<OpId>,
    /// 在图 region 里：可以先用后定义，删掉使用者会让还没走到的定义变成没人用，所以当场删
    graph: bool,
    /// 当场删过 op
    changed: bool,
    /// 已开过的无写段数（见 [`Self::block`]）
    runs: u32,
}

impl Walk<'_> {
    /// `op` 的各个 region
    fn regions(&mut self, ssa: &mut SsaCfg<'_>, op: OpId, t: &mut Table) {
        let outer = self.graph;
        let has = |t| self.ctx.has_trait(ssa.op(op).data(), t);
        self.graph = has(Traits::HAS_ONLY_GRAPH_REGION) || outer && !has(Traits::IS_ISOLATED_FROM_ABOVE);
        for r in ssa.op(op).regions().to_vec() {
            self.region(ssa, r, t);
        }
        self.graph = outer;
    }

    /// 删 `o`（见 [`Self::dead`]）
    fn erase(&mut self, ssa: &mut SsaCfg<'_>, o: OpId) {
        if self.graph {
            ssa.op_mut(o).erase();
            self.changed = true;
        } else {
            self.dead.push(o);
        }
    }

    fn region(&mut self, ssa: &mut SsaCfg<'_>, r: RegionId, t: &mut Table) {
        let blocks = ssa.region(r).blocks().to_vec();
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
        // 块 → 序号（同一块出现多次时取第一次，同原来的线性 position）
        let mut index: IdMap<mlircontext::BlockId, usize> = IdMap::default();
        for (i, &b) in blocks.iter().enumerate() {
            index.entry(b).or_insert(i);
        }
        let succs: Vec<Vec<usize>> = blocks
            .iter()
            .map(|&b| ssa.block(b).last_op().map_or_else(Vec::new, |o| ssa.op(o).successors().iter().filter_map(|s| index.get(s).copied()).collect()))
            .collect();
        let tree = DomTree::new(&succs[..], 0);
        // 树可以很深（一长串块就是一长串父子），待走的块放在堆上；`marks[d]` 是当前路径上深度 `d` 的块进入前的记号，
        // 走到深度 `d` 的块时，先退掉上一个走完的同深度的块（连同它下面的）登记的
        let mut marks = Vec::new();
        let mut todo = vec![0];
        while let Some(i) = todo.pop() {
            let d = tree.depth(i).expect("支配树里的块都可达");
            if let Some(&m) = marks.get(d) {
                t.undo(m);
                marks.truncate(d);
            }
            marks.push(t.mark());
            self.block(ssa, blocks[i], t);
            todo.extend(tree.children(i).iter().rev());
        }
        t.undo(marks[0]);
    }

    /// 新开一个无写段，得它的编号（从 1 起，各不相同）
    fn new_run(&mut self) -> u32 {
        self.runs += 1;
        self.runs
    }

    fn block(&mut self, ssa: &mut SsaCfg<'_>, b: mlircontext::BlockId, t: &mut Table) {
        // 当前的无写段：本块里从上一个可能写内存的 op 之后算起。进内层 region 另开，出来仍接着这一段
        let mut run = self.new_run();
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for o in ops {
            if !ssa.op(o).exists() {
                continue;
            }
            if self.effects.trivially_dead(self.ctx, ssa, o) {
                self.erase(ssa, o);
                continue;
            }
            let nested = !ssa.op(o).regions().is_empty();
            if nested && !self.skip.contains(&o) {
                if self.ctx.has_trait(ssa.op(o).data(), Traits::IS_ISOLATED_FROM_ABOVE) {
                    self.regions(ssa, o, &mut Table::default());
                } else {
                    self.regions(ssa, o, t);
                }
            }
            let effects = self.effects.effects(self.ctx, ssa, o);
            if !effects.as_ref().is_some_and(|es| es.iter().all(|e| matches!(e.kind, AccessKind::Read | AccessKind::Alloc))) {
                run = self.new_run();
            }
            // 只读缺省内存的才能合并；易变状态（计数器等）的读每次都不同
            if let Some(es) = effects
                && !nested
                && es.iter().all(|e| e.is_memory_read())
            {
                self.simplify(ssa, o, t, if es.is_empty() { 0 } else { run });
            }
        }
    }

    /// 与表里相同的 op 合并，否则登记。`run` 为只读 op 所在的无写段，没有副作用的为 0
    fn simplify(&mut self, ssa: &mut SsaCfg<'_>, o: OpId, t: &mut Table, run: u32) {
        let op = ssa.op(o).data();
        let Some(kind) = op.kind() else { return };
        if ssa.op(o).results().is_empty() || !ssa.op(o).successors().is_empty() || self.ctx.has_trait(op, Traits::IS_TERMINATOR) {
            return;
        }
        // 结果在定死的寄存器里（条件标志、物理寄存器）：之间可能被别的 op 改写，不能合并
        if ssa.op(o).results().iter().any(|&r| super::fixed_register(ssa.value(r).ty())) {
            return;
        }
        // 可交换的 op 不看操作数顺序（同 MLIR `OperationEquivalence`：操作数排序后再比）
        let mut operands: SmallVec<[ValueId; 4]> = SmallVec::from_slice(ssa.op(o).operands());
        if self.ctx.has_trait(op, Traits::IS_COMMUTATIVE) {
            operands.sort_unstable();
        }
        let key = (kind, run, BuildHasherDefault::<IdHasher>::default().hash_one((op.props(), op.attrs())), operands);
        let found = t
            .map
            .get(&key)
            .and_then(|cs| cs.iter().rev().copied().find(|&c| same(ssa, c, o)));
        match found {
            Some(c) => {
                let (old, new): (SmallVec<[ValueId; 2]>, SmallVec<[ValueId; 2]>) = (SmallVec::from_slice(ssa.op(o).results()), SmallVec::from_slice(ssa.op(c).results()));
                for (a, b) in old.into_iter().zip(new) {
                    ssa.value_mut(a).replace_all_uses(b);
                }
                self.erase(ssa, o);
            }
            None => t.push(key, o),
        }
    }
}

/// 两个同种、同操作数的 op 其余部分也相同
fn same(ssa: &SsaCfg<'_>, a: OpId, b: OpId) -> bool {
    let (x, y) = (ssa.op(a).data(), ssa.op(b).data());
    x.same_attrs(y) && x.result_types() == y.result_types()
}

#[cfg(test)]
mod tests {
    use alloc::string::String;
    use alloc::vec::Vec;

    use mlircontext::Context;
    use mlirformat::dialects::{arith, builtin, cf, func};
    use mlirformat::{Dialect, Dialects};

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
        a.register_op::<arith::AddF>();
        a.register_op::<arith::MulI>();
        let mut c = cf::CfDialect::default();
        c.register_op::<cf::Br>();
        c.register_op::<cf::CondBr>();
        let mut d = Dialects::new();
        d.add(b);
        d.add(f);
        d.add(a);
        d.add(c);
        let mut ctx = Context::new();
        d.declare_traits(&mut ctx);
        (ctx, d)
    }

    fn run(pm: PassManager, src: &str) -> String {
        let (ctx, ds) = setup();
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        pm.run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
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

    /// 浮点常量按位比：正负零、位型不同的 NaN 都不合并，位型相同的才合并
    #[test]
    fn float_constants_by_bits() {
        let consts = |vs: &[&str]| {
            let lines: Vec<String> = vs.iter().enumerate().map(|(i, v)| alloc::format!("  %a{i} = arith.constant {v} : f32\n  %b{i} = arith.addf %arg0, %a{i} : f32\n  call @h(%b{i}) : (f32) -> ()\n")).collect();
            let out = run(PassManager::new().add(CommonSubexpressionElimination::new()), &alloc::format!("func.func private @h(f32)\nfunc.func @f(%arg0: f32) {{\n{}  return\n}}\n", lines.concat()));
            out.matches("arith.constant").count()
        };
        assert_eq!(consts(&["0.0", "-0.0", "0x7FC00000", "0x7FC00001", "0xFFC00000"]), 5);
        assert_eq!(consts(&["0.0", "0.0", "-0.0", "-0.0", "0x7FC00001", "0x7FC00001"]), 3);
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

    /// 沿支配树继承：祖先块算过的合并；兄弟子树各算各的，互相看不见（退回入口时要退掉两层）
    #[test]
    fn scopes_follow_the_dominator_tree() {
        let src = "func.func @f(%a: i32, %c: i1) -> i32 {
  %0 = arith.addi %a, %a : i32
  cf.cond_br %c, ^b1, ^b3
^b1:
  cf.br ^b2
^b2:
  %1 = arith.addi %a, %a : i32
  %2 = arith.muli %1, %a : i32
  cf.br ^b4(%2 : i32)
^b3:
  %3 = arith.addi %a, %a : i32
  %4 = arith.muli %3, %a : i32
  cf.br ^b4(%4 : i32)
^b4(%x: i32):
  %5 = arith.muli %0, %a : i32
  %6 = arith.addi %x, %5 : i32
  return %6 : i32
}
";
        let out = run(PassManager::on("func.func").add(CommonSubexpressionElimination::new()), src);
        assert_eq!((out.matches("arith.addi").count(), out.matches("arith.muli").count()), (2, 3), "{out}");
    }

    /// 一长串块（支配树深度就是块数）：在小栈的线程上也走得完，入口算过的在最后一块仍能合并
    #[test]
    #[cfg_attr(miri, ignore = "五万个块，Miri 太慢")]
    fn deep_dominator_tree_on_a_small_stack() {
        const N: usize = 50_000;
        let body: String = (1..=N).map(|i| alloc::format!("  cf.br ^b{i}\n^b{i}:\n")).collect();
        let src = alloc::format!("func.func @f(%a: i32) -> i32 {{\n  %0 = arith.addi %a, %a : i32\n{body}  %1 = arith.addi %a, %a : i32\n  %2 = arith.muli %0, %1 : i32\n  return %2 : i32\n}}\n");
        let (ctx, ds) = setup();
        let mut ssa = ds.parse(&ctx, &src, &crate::test_exec()).unwrap();
        let f = ssa.block(ssa.top()).first_op().unwrap();
        let cse = || eliminate(&ds, &ctx, &mut ssa, f, &IdSet::default());
        std::thread::scope(|s| std::thread::Builder::new().stack_size(256 << 10).spawn_scoped(s, cse).unwrap().join().unwrap());
        assert_eq!(ds.print(&ctx, &ssa, false, &crate::test_exec()).matches("arith.addi").count(), 1);
    }

    /// 菱形：入口支配全部，两个分支互不支配，汇合点由入口直接支配；入口与不可达的节点没有直接支配者
    #[test]
    fn dominators() {
        let succs = vec![vec![1, 2], vec![3], vec![3], vec![], vec![3]];
        let t = DomTree::new(&succs[..], 0);
        assert_eq!((0..5).map(|i| t.idom(i)).collect::<Vec<_>>(), vec![None, Some(0), Some(0), Some(0), None]);
        assert!(!t.reachable(4));
        // 循环：0 → 1 → 2 → 1，2 → 3
        let succs = vec![vec![1], vec![2], vec![1, 3], vec![]];
        let t = DomTree::new(&succs[..], 0);
        assert_eq!((0..4).map(|i| t.idom(i)).collect::<Vec<_>>(), vec![None, Some(0), Some(1), Some(2)]);
    }
}
