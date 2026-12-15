//! `GlobalValueNumbering`（`gvn`）：llvm 方言函数里的冗余消除（LLVM GVN 的常用部分）。纯运算的跨块公共子表达式已由 `cse`
//! 沿支配树做，这里补它做不了的两件：
//!
//! 1. **冗余读**：沿支配树记下"某地址现在的值"——读过的（`llvm.load` 的结果）与写进去的（`llvm.store` 的值，写→读转发）；
//!    再读同一地址、同一类型时直接用记下的值，删掉这次读。遇到可能写到该地址的 op 就忘掉它：
//!    - 会不会改到由别名分析（`crate::alias`）判断：访存事实取 op 定义里声明的 `MemAccess`，没声明的取副作用；
//!    - volatile / 原子的读写、调用、访存不明的 op 改到所有逃逸了的内存（没逃逸的 `alloca` 除外）。
//!
//!    跨块：块 B 的直接支配者为 D 时，从 D 末尾到 B 开头的各条路径上经过的块（不含 D，B 在环里时含 B 自己）里的写都要算进去。
//! 2. **分支条件传播**：块 B 只有一个前驱、由条件跳转的一条边进入时，B 支配的范围里：条件为常量 `true` / `false`；
//!    `icmp eq x, C` 的真边（`icmp ne` 的假边）上 `x` 换成 `C`；`switch` 某个值专属的目标里，被比较的值换成该常量。
//!    同一对操作数的别的 `icmp` 被这次比较蕴含时（如 `ult a, b` 为真则 `ule a, b` 为真、`ugt a, b` 为假）也换成常量。
//!    换出来的常量交给之后的 `instcombine` 折叠掉分支与运算。
//! 3. **沿块参数的读（load PRE）**：块 H 开头（之前没有可能写内存的 op）读 H 的块参数 `p` 时，看每个前驱传给 `p` 的值 v：
//!    前驱末尾已经读过 v（之后没有写）就用读到的值；v 是 `select c, x, y` 而 x、y 都在前驱末尾读过时用 `select c, 读x, 读y`
//!    （LLVM GVN 把 load(select) 拆成 select(load, load)）；前驱以无条件 `br` 进 H 时在它末尾补一次读。每个前驱都有着落、
//!    且至少一个不用补读时，给 H 加一个块参数传读到的值，删掉 H 里的读。典型是循环里"读当前最优元素"的那次读，改成沿回边带过来。
//!
//! 指针宽度同 `llvm-sroa`，由选项 `ptr-bits` 给（缺省 64）。

use core::marker::PhantomData;
use alloc::vec;
use alloc::vec::Vec;

use crate::consts::ConstQuery;
use mlircontext::{ApInt, Attribute, BlockId, Context, OpId, RegionId, Str, Traits, Type, ValueId};
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlirformat::{Access, At, Exec, SsaCfg};

use super::super::super::conversions::{Build, case_values};
use super::super::super::transforms::Dominators;
use crate::passes::manager::{isolated_children, run_each};
use super::loops::edge_operands;
use crate::alias::{clobbers, reaching, same_gep, AliasResult, Clobber, FuncAlias, MemLoc, PtrWidth, Reach, P64};
use crate::{BranchTable, Pass, PassCx, PassError};

/// 全局值编号：冗余读与分支条件传播
/// 指针宽度是类型参数（[`P64`] / [`P32`]）
pub struct GlobalValueNumbering<P = P64> {
    width: PhantomData<fn() -> P>,
    branches: BranchTable,
}

impl<P> Default for GlobalValueNumbering<P> {
    fn default() -> Self {
        Self { width: PhantomData, branches: BranchTable::upstream() }
    }
}

impl<P> GlobalValueNumbering<P> {
    pub fn new() -> Self {
        Self::default()
    }
}

impl<P: PtrWidth> Pass for GlobalValueNumbering<P> {
    fn name(&self) -> &str {
        "gvn"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            // 模块一类：各函数分别处理（可并行）
            let children = isolated_children(ctx, ssa, op);
            return run_each(self, cx, ssa, children, exec);
        }
        for r in ssa.op(op).regions().to_vec() {
            let mut f = Func { gvn: self, ctx, cx };
            f.region(ssa, op, r);
        }
        Ok(())
    }
}

/// 记下的"地址 → 值"
#[derive(Debug, Clone)]
struct Known {
    ptr: ValueId,
    loc: MemLoc,
    /// 记下它的那次读写
    acc: Access,
    val: ValueId,
}

struct Func<'g, 'c, P> {
    gvn: &'g GlobalValueNumbering<P>,
    ctx: &'c Context,
    cx: PassCx<'c>,
}

impl<P: PtrWidth> Func<'_, '_, P> {
    fn region(&mut self, ssa: &mut SsaCfg<'_>, func: OpId, r: RegionId) {
        let blocks = ssa.region(r).blocks().to_vec();
        if blocks.is_empty() {
            return;
        }
        let index = |b: BlockId| blocks.iter().position(|&x| x == b);
        let succs: Vec<Vec<usize>> = blocks
            .iter()
            .map(|&b| ssa.block(b).last_op().map_or_else(Vec::new, |o| ssa.op(o).successors().iter().filter_map(|&s| index(s)).collect()))
            .collect();
        let mut preds = vec![Vec::new(); blocks.len()];
        for (v, ss) in succs.iter().enumerate() {
            for &s in ss {
                if !preds[s].contains(&v) {
                    preds[s].push(v);
                }
            }
        }
        let dom = Dominators::new(&succs);
        let children = dom.children();
        // 支配树先序区间：a 支配 b ⇔ pre[a] <= pre[b] < post[a]
        let n = blocks.len();
        let (mut pre, mut post) = (vec![usize::MAX; n], vec![0; n]);
        let mut t = 0;
        let mut stack = vec![(0usize, false)];
        while let Some((v, done)) = stack.pop() {
            if done {
                post[v] = t;
                continue;
            }
            pre[v] = t;
            t += 1;
            stack.push((v, true));
            for &c in children[v].iter().rev() {
                stack.push((c, false));
            }
        }
        let tree = Tree { blocks: &blocks, pre, post };

        // 1. 分支条件传播
        for b in 0..n {
            if tree.pre[b] == usize::MAX || preds[b].len() != 1 || b == 0 {
                continue;
            }
            self.propagate(ssa, &tree, preds[b][0], b);
        }

        // 2. 冗余读
        let mem = FuncAlias::<P>::new(ssa, func, r);
        let mut work = vec![(0usize, Vec::<Known>::new())];
        while let Some((b, mut known)) = work.pop() {
            self.loads(ssa, &mem, blocks[b], &mut known);
            for &c in &children[b] {
                let mut k = known.clone();
                if preds[c] != [b] {
                    // 写的位置用到时现取：前面块里的读被换掉、删掉后，写的地址可能已改成替换的值（预先取的会指向删掉的值）
                    for p in paths_between(&preds, b, c) {
                        for cl in &self.block_clobbers(ssa, blocks[p]) {
                            forget(ssa, &mem, &mut k, cl);
                        }
                    }
                }
                work.push((c, k));
            }
        }

        // 3. 沿块参数的读
        let mut budget = 4 * n;
        // phi_load_up：NOCAP（按位置判断写）或 PHITR（地址翻译）任一打开时做
        let nocap = std::env::var_os("MLIRUNO_EXP_NOCAP").is_some() || std::env::var_os("MLIRUNO_EXP_PHITR").is_some();
        while budget > 0 && (self.phi_load(ssa, &blocks, &preds, &mem) || nocap && self.phi_load_up(ssa, &blocks, &preds, &mem)) {
            budget -= 1;
        }

        // 4. 读提到改不到它的写之前（试验中：开关 MLIRUNO_EXP_LDUP）
        if std::env::var_os("MLIRUNO_EXP_LDUP").is_some() {
            let mem = FuncAlias::<P>::new(ssa, func, r);
            for &b in &blocks {
                self.hoist_loads(ssa, &mem, b);
            }
        }
    }

    /// 块 `b` 里写之后、下一个可能写内存的 op 之前的读：别名层判定这次写改不到它时提到写之前（地址若是写之后才算的
    /// `getelementptr`、操作数都在写之前，连它一起提）。同 LLVM 选指令按别名把读排在不相干的写前面：切片迭代器
    /// `self.ptr = p + 1; *p`（hex BytesToHexChars::next）读挪到写回之前，选指令才能合成后变址 `ldrb w, [x], #1`
    fn hoist_loads(&self, ssa: &mut SsaCfg<'_>, mem: &FuncAlias<P>, b: BlockId) {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for (i, &st) in ops.iter().enumerate() {
            let Some(s) = ssa.op(st).get::<llvm::StoreOp>() else { continue };
            if s.volatile_ || s.ordering.is_some() {
                continue;
            }
            // 只做写回的是 `p` 加常量、后面读 `p` 本身的（切片迭代器前进）：提了读，选指令才能把加法并成后变址；
            // 别的读提前只是拉长活跃区间（regex epsilon_closure 溢出变多）
            let Some(p) = ssa.value(s.value).defining::<llvm::GEPOp>().filter(|g| g.dynamic_indices.is_empty()).map(|g| g.base) else { continue };
            let cls = self.clobber(ssa, st);
            if cls.is_empty() || cls.iter().any(|c| matches!(c, Clobber::Escaped(_))) {
                continue;
            }
            let between = |ssa: &SsaCfg<'_>, v: ValueId, upto: usize| {
                ssa.value(v).defining_op().and_then(|d| ops[i + 1..upto].iter().position(|&x| x == d))
            };
            for j in i + 1..ops.len() {
                let o = ops[j];
                if !ssa.op(o).exists() || ssa.op(o).parent_block() != Some(b) {
                    break;
                }
                let Some(l) = ssa.op(o).get::<llvm::LoadOp>() else {
                    if !self.clobber(ssa, o).is_empty() || !ssa.op(o).regions().is_empty() || ssa.op(o).successors().len() > 0 {
                        break;
                    }
                    continue;
                };
                if l.volatile_ || l.ordering.is_some() {
                    break;
                }
                if l.addr != p {
                    continue;
                }
                // 地址在写之后才算：只认操作数都在写之前的 gep
                let gep = match between(ssa, l.addr, j) {
                    None => None,
                    Some(_) => {
                        let Some(d) = ssa.value(l.addr).defining_op() else { continue };
                        if !ssa.op(d).is::<llvm::GEPOp>() || ssa.op(d).operands().iter().any(|&x| between(ssa, x, j).is_some()) {
                            continue;
                        }
                        Some(d)
                    }
                };
                let Some(acc) = self.access(ssa, o) else { continue };
                if !mem.untouched(ssa, &cls, &acc) {
                    continue;
                }
                if let Some(g) = gep {
                    ssa.op_mut(g).move_to(At::Before(st));
                }
                ssa.op_mut(o).move_to(At::Before(st));
            }
        }
    }

    /// 前驱块 `p` 末尾读 `addr`（类型 `ty`）已经得到的值：自下而上找同址同型的读，或同址、写入值同型的写（写→读转发），
    /// 先碰到可能写内存的 op 就算没有。走到块头还没有着落、块只有一个前驱（不是 `stop`）时接着往上找，至多 [`UP_BLOCKS`] 块
    /// （单前驱链上的值支配 `p` 的末尾）。同址：同一个值，或同一个基址、同样下标的 gep（CSE 之前同一个字段的地址每处各算一次）
    /// `at`：给了时（读的那处访存与别名分析），可能写内存的 op 按位置判断：改不到这处的不算
    fn available(&self, ssa: &SsaCfg<'_>, p: BlockId, addr: ValueId, ty: &Type<'_>, cfg: (&[BlockId], &[Vec<usize>], BlockId), at: Option<(&Access, &FuncAlias<P>)>) -> Option<ValueId> {
        self.available_with(ssa, p, &|a: ValueId| a == addr || same_gep(ssa, a, addr), ty, cfg, at)
    }

    /// 同 [`Self::available`]，"同址"由 `same` 判断（地址翻译到前驱后按形状比）
    fn available_with(&self, ssa: &SsaCfg<'_>, p: BlockId, same: &dyn Fn(ValueId) -> bool, ty: &Type<'_>, cfg: (&[BlockId], &[Vec<usize>], BlockId), at: Option<(&Access, &FuncAlias<P>)>) -> Option<ValueId> {
        reaching(self.ctx, self.cx.dialects(), ssa, p, same, ty, cfg, at, UP_BLOCKS).value()
    }

    /// 做一处沿块参数的读；做了返回 `true`
    fn phi_load(&self, ssa: &mut SsaCfg<'_>, blocks: &[BlockId], preds: &[Vec<usize>], mem: &FuncAlias<P>) -> bool {
        /// 前驱的着落
        enum Src {
            Have(ValueId),
            Select(ValueId, ValueId, ValueId),
            Load(ValueId),
        }
        let branches = &self.gvn.branches;
        for (h, &hb) in blocks.iter().enumerate().skip(1) {
            let args: Vec<ValueId> = ssa.block(hb).args().to_vec();
            // REACHJOIN 开着时没有块参数的合流块也看（地址在 H 外的读用不到 H 的块参数）
            let reachjoin = std::env::var_os("MLIRUNO_EXP_REACHJOIN").is_some() && std::env::var_os("MLIRUNO_EXP_NOCAP").is_some();
            if (args.is_empty() && !reachjoin) || preds[h].is_empty() {
                continue;
            }
            let ops: Vec<OpId> = ssa.block(hb).ops().collect();
            for &o in &ops {
                let Some(l) = ssa.op(o).get::<llvm::LoadOp>() else {
                    if self.clobber(ssa, o).is_empty() {
                        continue;
                    }
                    break;
                };
                if l.volatile_ || l.ordering.is_some() {
                    break;
                }
                // 地址是 H 的块参数：各前驱传进来的值；在 H 之外定义（支配 H，也就支配每个前驱的末尾）：各前驱都用它本身
                // （循环里读写同一个不变地址：json 的读位置每圈写回、下一圈头里又读出来，改成沿回边带过来）
                let k = args.iter().position(|&a| a == l.addr);
                let outside = k.is_none() && ssa.value(l.addr).defining_op().map_or_else(|| !args.contains(&l.addr), |d| ssa.op(d).parent_block() != Some(hb));
                if k.is_none() && !outside {
                    continue;
                }
                // 验证中（MLIRUNO_EXP_REACHJOIN，要 NOCAP）：地址在 H 外时穿过合流块找值——各前驱末尾往上找，碰到合流块就接着找
                // 它各前驱末尾的值，需要处加块参数（只转发、不补读：哪里碰到可能改到它的 op 就整个不做）。regex epsilon_closure：
                // 循环头 24 个前驱、21 个是 cond_br，stack.len 写在支配它们的块里
                if outside
                    && std::env::var_os("MLIRUNO_EXP_REACHJOIN").is_some()
                    && std::env::var_os("MLIRUNO_EXP_NOCAP").is_some()
                    && let Some(acc) = self.access(ssa, o)
                    && self.join_forward(ssa, blocks, preds, mem, h, o, &acc)
                {
                    return true;
                }
                let mut plan = Vec::new();
                let mut fresh = false;
                // 地址在 H 外时至多一个前驱补读（进循环的那条边：原本每次进 H 都要读，挪到那个前驱末尾读一次）。
                // 试验中：开关 MLIRUNO_EXP_NOCAP（关时地址在 H 外不补读）
                let mut reload = if outside && std::env::var_os("MLIRUNO_EXP_NOCAP").is_some() { 1 } else { 0 };
                for &p in &preds[h] {
                    let pb = blocks[p];
                    let Some((term, _, ins)) = edge_operands(ssa, branches, pb, hb) else { break };
                    let v = match k {
                        Some(k) => match ins.get(k) {
                            Some(&v) => v,
                            None => break,
                        },
                        None => l.addr,
                    };
                    // 地址在 H 外（各前驱读的都是 H 里这处）：按位置判断写。试验中：开关 MLIRUNO_EXP_NOCAP
                    let acc = if outside && std::env::var_os("MLIRUNO_EXP_NOCAP").is_some() { self.access(ssa, o) } else { None };
                    let at = acc.as_ref().map(|a| (a, mem));
                    let src = if let Some(x) = self.available(ssa, pb, v, &l.res, (blocks, preds, hb), at) {
                        Src::Have(x)
                    } else if let Some(s) = ssa.value(v).defining_op().and_then(|d| ssa.op(d).get::<llvm::SelectOp>())
                        && let (Some(a), Some(b)) = (self.available(ssa, pb, s.true_value, &l.res, (blocks, preds, hb), None), self.available(ssa, pb, s.false_value, &l.res, (blocks, preds, hb), None))
                    {
                        Src::Select(s.condition, a, b)
                    } else if ssa.op(term).is::<llvm::BrOp>() && (!outside || reload > 0) {
                        // 地址在 H 外的不随便补读：每个前驱都补读多半只是把读挪到各前驱、读的次数变多
                        if outside {
                            reload -= 1;
                        }
                        Src::Load(v)
                    } else {
                        break;
                    };
                    fresh |= !matches!(src, Src::Load(_));
                    plan.push((pb, term, src));
                }
                if plan.len() != preds[h].len() || !fresh {
                    continue;
                }
                let ty = l.res.clone();
                let arg = ssa.block_mut(hb).add_arg(ty.clone(), None);
                for (pb, term, src) in plan {
                    let val = match src {
                        Src::Have(x) => x,
                        Src::Select(c, a, b) => Build::new(ssa, self.cx.dialects()).value(&llvm::SelectOp { condition: c, true_value: a, false_value: b, res: ty.clone(), ..Default::default() }, At::Before(term)),
                        Src::Load(v) => {
                            let copy = ssa.op_mut(o).clone_op(&mut mlirformat::Mapping::new());
                            ssa.op_mut(copy).insert(At::Before(term));
                            ssa.op_mut(copy).set_operand(0, v);
                            ssa.op(copy).result(0)
                        }
                    };
                    let (_, i, mut ins) = edge_operands(ssa, branches, pb, hb).expect("checked");
                    ins.push(val);
                    branches.get(ssa.op(term).data().name()).expect("checked").set_operands(ssa, term, i, ins);
                }
                let res = ssa.op(o).result(0);
                ssa.value_mut(res).replace_all_uses(arg);
                ssa.op_mut(o).erase();
                return true;
            }
        }
        false
    }

    /// [`Self::phi_load`] 的穿过合流块：头 `h` 里的读 `o`（地址在 H 外）换成 H 的块参数，各前驱末尾的值沿 CFG 往上找
    /// （[`reaching`]），碰到合流块 J 就在 J 加块参数、接着找 J 各前驱末尾的值。先算完整个计划（哪里找不到就整个不做），再改 IR
    #[allow(clippy::too_many_arguments)]
    fn join_forward(&self, ssa: &mut SsaCfg<'_>, blocks: &[BlockId], preds: &[Vec<usize>], mem: &FuncAlias<P>, h: usize, o: OpId, acc: &Access) -> bool {
        let Some(l) = ssa.op(o).get::<llvm::LoadOp>() else { return false };
        let (addr, ty) = (l.addr, l.res.clone());
        let branches = &self.gvn.branches;
        // 块（下标）末尾的值：读写到的值，或某个合流块（下标）的块参数
        #[derive(Clone, Copy)]
        enum Node {
            Leaf(ValueId),
            Phi(usize),
            /// 验证中（MLIRUNO_EXP_REACHPRE）：块末尾补读一次（往上先碰到了可能改到它的 op）
            Reload(usize),
        }
        // 补读的前提：地址证得出可访问（提前读不会出错），且在入口块定义 / 是函数参数（支配补读处）
        let pre_ok = std::env::var_os("MLIRUNO_EXP_REACHPRE").is_some()
            && mem.dereferenceable(&mem.loc(ssa, acc))
            && ssa.value(addr).block().is_none_or(|b| b == blocks[0]);
        let mut end: Vec<(usize, Node)> = Vec::new();
        let mut phis: Vec<usize> = alloc::vec![h];
        let mut work: Vec<usize> = preds[h].clone();
        for &q in &preds[h] {
            if edge_operands(ssa, branches, blocks[q], blocks[h]).is_none() {
                return false;
            }
        }
        let same = |a: ValueId| a == addr || same_gep(ssa, a, addr);
        while let Some(b) = work.pop() {
            if end.iter().any(|(x, _)| *x == b) {
                continue;
            }
            if end.len() >= JOIN_NODES {
                return false;
            }
            let n = match reaching(self.ctx, self.cx.dialects(), ssa, blocks[b], &same, &ty, (blocks, preds, blocks[0]), Some((acc, mem)), JOIN_UP) {
                Reach::Value(v) => Node::Leaf(v),
                Reach::Join(jb) => {
                    let Some(j) = blocks.iter().position(|&x| x == jb) else { return false };
                    if !phis.contains(&j) {
                        for &q in &preds[j] {
                            if edge_operands(ssa, branches, blocks[q], jb).is_none() {
                                return false;
                            }
                            work.push(q);
                        }
                        phis.push(j);
                    }
                    Node::Phi(j)
                }
                Reach::Clobber if pre_ok => Node::Reload(b),
                _ => return false,
            };
            end.push((b, n));
        }
        if !end.iter().any(|(_, n)| matches!(n, Node::Leaf(_))) {
            return false;
        }
        // 补读：各块末尾（终结符前）复制一份这次读
        let mut reloads: Vec<(usize, ValueId)> = Vec::new();
        for &(b, n) in &end {
            if let Node::Reload(_) = n {
                let Some(term) = ssa.block(blocks[b]).last_op() else { return false };
                let copy = ssa.op_mut(o).clone_op(&mut mlirformat::Mapping::new());
                ssa.op_mut(copy).insert(At::Before(term));
                reloads.push((b, ssa.op(copy).result(0)));
            }
        }
        let args: Vec<(usize, ValueId)> = phis.iter().map(|&j| (j, ssa.block_mut(blocks[j]).add_arg(ty.clone(), None))).collect();
        let arg_of = |j: usize| args.iter().find(|(x, _)| *x == j).map(|&(_, a)| a);
        for &j in &phis {
            for &q in &preds[j] {
                let Some(&(_, n)) = end.iter().find(|(x, _)| *x == q) else { continue };
                let v = match n {
                    Node::Leaf(v) => v,
                    Node::Phi(k) => match arg_of(k) {
                        Some(a) => a,
                        None => continue,
                    },
                    Node::Reload(rb) => match reloads.iter().find(|(x, _)| *x == rb) {
                        Some(&(_, r)) => r,
                        None => continue,
                    },
                };
                let Some((term, i, mut ins)) = edge_operands(ssa, branches, blocks[q], blocks[j]) else { continue };
                ins.push(v);
                if let Some(hd) = branches.get(ssa.op(term).data().name()) {
                    hd.set_operands(ssa, term, i, ins);
                }
            }
        }
        let Some(ha) = arg_of(h) else { return false };
        let res = ssa.op(o).result(0);
        ssa.value_mut(res).replace_all_uses(ha);
        ssa.op_mut(o).erase();
        true
    }

    /// 沿块参数的读的推广（试验中：开关 MLIRUNO_EXP_NOCAP）：读在只有一个前驱的块里、地址在外面定义时，沿唯一前驱往上
    /// 走到第一个有多个前驱的块 H（途中的写按位置判断改不到它），在 H 上加块参数接各前驱末尾已有的值（至多一个前驱
    /// 以 `br` 进 H 时补读）。没转过的循环：头里先调用、下一块再读的循环变量（hex encode 里 String 的 len 跨过 next 的调用）
    fn phi_load_up(&self, ssa: &mut SsaCfg<'_>, blocks: &[BlockId], preds: &[Vec<usize>], mem: &FuncAlias<P>) -> bool {
        let branches = &self.gvn.branches;
        for (x, &xb) in blocks.iter().enumerate().skip(1) {
            if preds[x].len() != 1 {
                continue;
            }
            let ops: Vec<OpId> = ssa.block(xb).ops().collect();
            let mut before: Vec<Clobber> = Vec::new();
            for &o in &ops {
                let Some(l) = ssa.op(o).get::<llvm::LoadOp>() else {
                    before.extend(self.clobber(ssa, o));
                    continue;
                };
                if l.volatile_ || l.ordering.is_some() {
                    before.extend(self.clobber(ssa, o));
                    continue;
                }
                let Some(acc) = self.access(ssa, o) else { continue };
                if !mem.untouched(ssa, &before, &acc) {
                    continue;
                }
                // 往上走到合流块 H
                let mut chain = alloc::vec![x];
                let mut h = None;
                let mut cur = x;
                for _ in 0..UP_BLOCKS {
                    let [q] = preds[cur].as_slice() else { break };
                    let q = *q;
                    if chain.contains(&q) || q == 0 && preds[q].is_empty() {
                        break;
                    }
                    let cls: Vec<Clobber> = ssa.block(blocks[q]).ops().flat_map(|y| self.clobber(ssa, y)).collect();
                    if !mem.untouched(ssa, &cls, &acc) {
                        break;
                    }
                    chain.push(q);
                    if preds[q].len() >= 2 {
                        h = Some(q);
                        break;
                    }
                    cur = q;
                }
                let Some(h) = h else { continue };
                let hb = blocks[h];
                // 地址在这条链外定义（支配 H、也就支配 H 的每个前驱）；或是链里现算的 gep、基址与动态下标都在链外
                // （前驱里按同址 gep 比较；补读时把 gep 一起复制过去）
                let in_chain = |v: ValueId| match ssa.value(v).defining_op() {
                    Some(d) => ssa.op(d).parent_block().is_some_and(|db| chain.iter().any(|&c| blocks[c] == db)),
                    None => chain.iter().any(|&c| ssa.block(blocks[c]).args().contains(&v)),
                };
                // 地址翻译（试验中：开关 MLIRUNO_EXP_PHITR）：地址是 gep base[a + c]（base 在链外、a 是 H 的块参数、c 常量）时，
                // 各前驱里按"a 换成传进来的值"找读过的同址值——循环里读 v[i - 1] 沿回边就是上一圈读过的 v[i]（同 LLVM GVN 的
                // PHI 翻译；core::slice::sort drift::create_run 找升序段）
                let mut trans: Option<(ValueId, usize, u64, u64)> = None;
                let gep_copy = if in_chain(l.addr) {
                    match ssa.value(l.addr).defining::<llvm::GEPOp>() {
                        Some(g) if !in_chain(g.base) && !g.dynamic_indices.iter().any(|&d| in_chain(d)) => ssa.value(l.addr).defining_op(),
                        Some(g) if std::env::var_os("MLIRUNO_EXP_PHITR").is_some() && !in_chain(g.base) => {
                            let hargs = ssa.block(hb).args().to_vec();
                            let size = match &g.elem_type {
                                Attribute::Type(t) => crate::alias::size_of(&crate::alias::LlvmLayout::<P>::new(), t),
                                _ => None,
                            };
                            let found = match (g.dynamic_indices.as_slice(), size) {
                                ([idx], Some(sz)) => hargs.iter().enumerate().find_map(|(k, &a)| super::loops::offset_from(ssa, *idx, a).map(|c| (g.base, k, c, sz))),
                                _ => None,
                            };
                            let Some(t) = found else { continue };
                            trans = Some(t);
                            None
                        }
                        _ => continue,
                    }
                } else {
                    None
                };
                // 只开 PHITR（NOCAP 没开）时只做地址翻译这一种
                if trans.is_none() && std::env::var_os("MLIRUNO_EXP_NOCAP").is_none() {
                    continue;
                }
                let mut plan: Vec<(BlockId, OpId, Option<ValueId>)> = Vec::new();
                let mut reload = 1;
                // 翻译的补读：（前驱，常量字节偏移）
                let mut trans_reload: Vec<(BlockId, i64)> = Vec::new();
                for &p in &preds[h] {
                    let pb = blocks[p];
                    let Some((term, _, ins)) = edge_operands(ssa, branches, pb, hb) else { break };
                    let found = match trans {
                        None => self.available(ssa, pb, l.addr, &l.res, (blocks, preds, hb), Some((&acc, mem))),
                        Some((base, k, c, sz)) => {
                            let Some(&v) = ins.get(k) else { break };
                            // 传进来的值可能是只有一个前驱的块的块参数：追到那条边上传进来的值（常量才能按字节偏移比、补读）
                            let mut v = v;
                            for _ in 0..4 {
                                let mlirformat::Def::Arg(blk, n) = ssa.value(v).def() else { break };
                                let [pu] = ssa.block(blk).preds() else { break };
                                let Some(qb) = ssa.op(pu.op).parent_block() else { break };
                                let Some((_, _, qi)) = edge_operands(ssa, branches, qb, blk) else { break };
                                let Some(&w) = qi.get(n as usize) else { break };
                                v = w;
                            }
                            let konst = super::instcombine::cint(ssa, v).map(|kv| (kv.wrapping_add(c) as i64).wrapping_mul(sz as i64));
                            let same = |a: ValueId| {
                                if let Some(g2) = ssa.value(a).defining::<llvm::GEPOp>()
                                    && g2.base == base
                                    && let [j] = g2.dynamic_indices.as_slice()
                                    && matches!(&g2.elem_type, Attribute::Type(t) if crate::alias::size_of(&crate::alias::LlvmLayout::<P>::new(), t) == Some(sz))
                                    && (super::loops::offset_from(ssa, *j, v) == Some(c) || super::loops::offset_from(ssa, v, *j) == Some(c.wrapping_neg()))
                                {
                                    return true;
                                }
                                konst.is_some_and(|off| super::loops::ptr_offset(ssa, a, base) == Some(off))
                            };
                            let got = self.available_with(ssa, pb, &same, &l.res, (blocks, preds, hb), None);
                            if got.is_none() && reload > 0 && ssa.op(term).is::<llvm::BrOp>() && let Some(off) = konst {
                                reload -= 1;
                                trans_reload.push((pb, off));
                                plan.push((pb, term, None));
                                continue;
                            }
                            if got.is_none() {
                                break;
                            }
                            got
                        }
                    };
                    if let Some(v) = found {
                        plan.push((pb, term, Some(v)));
                    } else if trans.is_none() && reload > 0 && ssa.op(term).is::<llvm::BrOp>() {
                        reload -= 1;
                        plan.push((pb, term, None));
                    } else {
                        break;
                    }
                }
                if plan.len() != preds[h].len() || plan.iter().all(|(_, _, v)| v.is_none()) {
                    continue;
                }
                let arg = ssa.block_mut(hb).add_arg(l.res.clone(), None);
                for (pb, term, v) in plan {
                    let val = match v {
                        Some(v) => v,
                        None if trans.is_some() => {
                            // 翻译的补读：gep base[常量字节] + 读
                            let (base, _, _, _) = trans.expect("checked");
                            let off = trans_reload.iter().find(|(b, _)| *b == pb).map_or(0, |&(_, o)| o);
                            let pty = mlircontext::IntoStatic::into_static(ssa.value(base).ty().clone());
                            let g = llvm::GEPOp {
                                base,
                                dynamic_indices: Vec::new(),
                                raw_constant_indices: Attribute::DenseArray { ty: Type::int(32), values: alloc::vec![Str::from(alloc::format!("{off}"))].into_boxed_slice() },
                                elem_type: Attribute::Type(Type::int(8)),
                                res: pty,
                                ..Default::default()
                            };
                            let ga = Build::new(ssa, self.cx.dialects()).value(&g, At::Before(term));
                            let copy = ssa.op_mut(o).clone_op(&mut mlirformat::Mapping::new());
                            ssa.op_mut(copy).insert(At::Before(term));
                            ssa.op_mut(copy).set_operand(0, ga);
                            ssa.op(copy).result(0)
                        }
                        None => {
                            let copy = ssa.op_mut(o).clone_op(&mut mlirformat::Mapping::new());
                            ssa.op_mut(copy).insert(At::Before(term));
                            if let Some(g) = gep_copy {
                                let gc = ssa.op_mut(g).clone_op(&mut mlirformat::Mapping::new());
                                ssa.op_mut(gc).insert(At::Before(copy));
                                let ga = ssa.op(gc).result(0);
                                ssa.op_mut(copy).set_operand(0, ga);
                            }
                            ssa.op(copy).result(0)
                        }
                    };
                    let (_, i, mut ins) = edge_operands(ssa, branches, pb, hb).expect("checked");
                    ins.push(val);
                    branches.get(ssa.op(term).data().name()).expect("checked").set_operands(ssa, term, i, ins);
                }
                let res = ssa.op(o).result(0);
                ssa.value_mut(res).replace_all_uses(arg);
                ssa.op_mut(o).erase();
                return true;
            }
        }
        false
    }

    /// 由 `from` 的终结符进入 `to`（`to` 只有这一个前驱）：把能确定的值换成常量
    fn propagate(&mut self, ssa: &mut SsaCfg<'_>, tree: &Tree<'_>, from: usize, to: usize) {
        let (pb, tb) = (tree.blocks[from], tree.blocks[to]);
        let Some(term) = ssa.block(pb).last_op() else { return };
        let mut facts: Vec<(ValueId, u64)> = Vec::new();
        if let Some(c) = ssa.op(term).get::<llvm::CondBrOp>() {
            if c.true_dest == c.false_dest {
                return;
            }
            let taken = c.true_dest == tb;
            facts.push((c.condition, u64::from(taken)));
            if let Some(i) = ssa.value(c.condition).defining::<llvm::ICmpOp>() {
                // 同一对操作数的别的比较：结果被这次比较蕴含时是常量
                let known = orderings(i.predicate);
                let known = (known.0, if taken { known.1 } else { !known.1 & 7 });
                for u in ssa.value(i.lhs).uses() {
                    let Some(j) = ssa.op(u.op).get::<llvm::ICmpOp>() else { continue };
                    let r = ssa.op(u.op).result(0);
                    if r == c.condition {
                        continue;
                    }
                    let q = orderings(j.predicate);
                    let q = if (j.lhs, j.rhs) == (i.lhs, i.rhs) {
                        q
                    } else if (j.lhs, j.rhs) == (i.rhs, i.lhs) {
                        (q.0, mirror(q.1))
                    } else {
                        continue;
                    };
                    if known.0 != q.0 && known.0 != Domain::Any && q.0 != Domain::Any {
                        continue;
                    }
                    if known.1 & !q.1 == 0 {
                        facts.push((r, 1));
                    } else if known.1 & q.1 == 0 {
                        facts.push((r, 0));
                    }
                }
                let eq = match i.predicate {
                    ICmpPredicate::Eq => taken,
                    ICmpPredicate::Ne => !taken,
                    _ => false,
                };
                if eq {
                    if let Some(k) = ssa.const_int(i.rhs).and_then(ApInt::as_u64) {
                        facts.push((i.lhs, k));
                    } else if let Some(k) = ssa.const_int(i.lhs).and_then(ApInt::as_u64) {
                        facts.push((i.rhs, k));
                    }
                }
            }
        } else if let Some(s) = ssa.op(term).get::<llvm::SwitchOp>() {
            if s.default_destination == tb {
                return;
            }
            let Some(values) = case_values(&s.case_values) else { return };
            let mut hit = s.case_destinations.iter().zip(&values).filter(|(d, _)| **d == tb).map(|(_, v)| *v);
            if let (Some(k), None) = (hit.next(), hit.next()) {
                facts.push((s.value, k as u64));
            }
        } else {
            return;
        }
        // 验证中（MLIRUNO_EXP_SELPROP）：已知的 i1 是 `xor x, true` 时 x 也已知；用已知 i1 作条件的 select 在 `to` 支配的地方换成
        // 选中的那一边（同 LLVM GVN propagateEquality + InstCombine 的支配条件 select）。base64 internal_decode：
        // `chunks_exact(32).next()` 的 (ptr, len) 是 `select some, 32, 0`，进了 Some 分支之后切片长度检查 `len >= 16` 仍按 select 算
        if std::env::var_os("MLIRUNO_EXP_SELPROP").is_some() {
            let mut i = 0;
            while i < facts.len() {
                let (v, k) = facts[i];
                if let Some(x) = ssa.value(v).defining::<llvm::XOrOp>()
                    && width(ssa.value(v).ty()) == Some(1)
                {
                    let t = |w: ValueId| ssa.const_int(w).and_then(ApInt::as_u64) == Some(1);
                    let other = if t(x.rhs) { Some(x.lhs) } else if t(x.lhs) { Some(x.rhs) } else { None };
                    if let Some(o) = other
                        && !facts.iter().any(|f| f.0 == o)
                    {
                        facts.push((o, k ^ 1));
                    }
                }
                i += 1;
            }
            let dominated = |ssa: &SsaCfg<'_>, o: OpId| ssa.op(o).parent_block().and_then(|b| tree.index(b)).is_some_and(|b| tree.dominates(to, b));
            for &(v, k) in &facts {
                if width(ssa.value(v).ty()) != Some(1) {
                    continue;
                }
                let sels: Vec<OpId> = ssa.value(v).uses().iter().map(|u| u.op).filter(|&o| ssa.op(o).get::<llvm::SelectOp>().is_some_and(|s| s.condition == v)).collect();
                for so in sels {
                    let Some(sel) = ssa.op(so).get::<llvm::SelectOp>() else { continue };
                    let arm = if k & 1 == 1 { sel.true_value } else { sel.false_value };
                    let r = ssa.op(so).result(0);
                    let uses: Vec<OpId> = ssa.value(r).uses().iter().map(|u| u.op).filter(|&o| dominated(ssa, o)).collect();
                    if !uses.is_empty() {
                        ssa.value_mut(r).replace_uses_if(arm, |u| uses.contains(&u.op));
                    }
                }
            }
        }
        for (v, k) in facts {
            if ssa.const_int(v).is_some() {
                continue;
            }
            let ty = ssa.value(v).ty().clone();
            let Some(w) = width(&ty) else { continue };
            let dominated = |ssa: &SsaCfg<'_>, o: OpId| ssa.op(o).parent_block().and_then(|b| tree.index(b)).is_some_and(|b| tree.dominates(to, b));
            if !ssa.value(v).uses().iter().any(|u| dominated(ssa, u.op)) {
                continue;
            }
            let value = if w == 1 {
                Attribute::Bool(k & 1 == 1)
            } else {
                let k = if w >= 64 { k as i64 } else { ((k << (64 - w)) as i64) >> (64 - w) };
                Attribute::Int { lit: Str::from(alloc::format!("{k}")), ty: Some(mlircontext::IntoStatic::into_static(ty.clone())) }
            };
            let mut b = Build::new(ssa, self.cx.dialects());
            let c = b.value(&llvm::ConstantOp { value, res: mlircontext::IntoStatic::into_static(ty), ..Default::default() }, At::Start(tb));
            let at = |ssa: &SsaCfg<'_>, o: OpId| o != ssa.value(c).defining_op().expect("constant") && dominated(ssa, o);
            let uses: Vec<_> = ssa.value(v).uses().iter().map(|u| u.op).filter(|&o| at(ssa, o)).collect();
            ssa.value_mut(v).replace_uses_if(c, |u| uses.contains(&u.op));
        }
    }

    /// op 的写（不写为空），见 [`clobbers`]
    fn clobber(&self, ssa: &SsaCfg<'_>, o: OpId) -> Vec<Clobber> {
        clobbers(self.ctx, self.cx.dialects(), ssa, o)
    }

    /// 读写 op `o`（`llvm.load` / `llvm.store`）声明的那一处访存
    fn access(&self, ssa: &SsaCfg<'_>, o: OpId) -> Option<Access> {
        let mut acc = self.cx.dialects().mem_access(self.ctx, ssa, o)?;
        (acc.len() == 1).then(|| acc.remove(0))
    }

    fn block_clobbers(&self, ssa: &SsaCfg<'_>, b: BlockId) -> Vec<Clobber> {
        ssa.block(b).ops().flat_map(|o| self.clobber(ssa, o)).collect()
    }

    /// 块里自上而下：删冗余读、记下读写的值
    fn loads(&self, ssa: &mut SsaCfg<'_>, mem: &FuncAlias<P>, b: BlockId, known: &mut Vec<Known>) {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for o in ops {
            if let Some(l) = ssa.op(o).get::<llvm::LoadOp>()
                && !l.volatile_
                && l.ordering.is_none()
            {
                let Some(acc) = self.access(ssa, o) else { continue };
                let loc = mem.loc(ssa, &acc);
                let res = ssa.op(o).result(0);
                let hit = known.iter().rev().find(|k| (k.ptr == l.addr || k.loc.same(&loc)) && ssa.value(k.val).ty() == &l.res).map(|k| k.val);
                match hit {
                    Some(v) => {
                        ssa.value_mut(res).replace_all_uses(v);
                        ssa.op_mut(o).erase();
                    }
                    None => known.push(Known { ptr: l.addr, loc, acc, val: res }),
                }
                continue;
            }
            for cl in self.clobber(ssa, o) {
                forget(ssa, mem, known, &cl);
            }
            if let Some(s) = ssa.op(o).get::<llvm::StoreOp>()
                && !s.volatile_
                && s.ordering.is_none()
                && let Some(acc) = self.access(ssa, o)
            {
                let loc = mem.loc(ssa, &acc);
                known.push(Known { ptr: s.addr, loc, acc, val: s.value });
            }
        }
    }
}

/// [`Func::available`] 沿单前驱链往上找的块数上限
const UP_BLOCKS: usize = 4;

/// [`Func::join_forward`] 至多找多少个块的末尾值
const JOIN_NODES: usize = 256;

/// [`Func::join_forward`] 每次沿单前驱链往上至多走的块数
const JOIN_UP: usize = 32;

/// 支配树（先序区间）
struct Tree<'b> {
    blocks: &'b [BlockId],
    pre: Vec<usize>,
    post: Vec<usize>,
}

impl Tree<'_> {
    fn index(&self, b: BlockId) -> Option<usize> {
        self.blocks.iter().position(|&x| x == b)
    }

    fn dominates(&self, a: usize, b: usize) -> bool {
        self.pre[a] != usize::MAX && self.pre[b] != usize::MAX && self.pre[a] <= self.pre[b] && self.pre[b] < self.post[a]
    }
}

/// 从 `d` 末尾到 `b` 开头的路径上经过的块（不含 `d`；`b` 在不经过 `d` 的环里时含 `b`）
fn paths_between(preds: &[Vec<usize>], d: usize, b: usize) -> Vec<usize> {
    let mut seen = vec![false; preds.len()];
    let mut out = Vec::new();
    let mut work: Vec<usize> = preds[b].clone();
    while let Some(p) = work.pop() {
        if p == d || seen[p] {
            continue;
        }
        seen[p] = true;
        out.push(p);
        work.extend(preds[p].iter().copied());
    }
    out
}

/// 写 `cl` 之后忘掉可能被改的值
fn forget<P: PtrWidth>(ssa: &SsaCfg<'_>, mem: &FuncAlias<P>, known: &mut Vec<Known>, cl: &Clobber) {
    known.retain(|k| match cl {
        Clobber::Write(w) => mem.alias(ssa, w, &k.acc) == AliasResult::No,
        // 只传给了不被捕获的参数的栈对象，没拿到它的调用改不到（见 FuncAlias::op_clobbers）
        Clobber::Escaped(o) => !mem.op_clobbers(ssa, *o, &k.loc),
    });
}

/// 比较的取值域
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Domain {
    /// `eq` / `ne`：两种都适用
    Any,
    Signed,
    Unsigned,
}

/// 两个操作数的大小关系：小于 1、等于 2、大于 4
const LT: u8 = 1;
const EQ: u8 = 2;
const GT: u8 = 4;

/// 比较为真时 `lhs` 与 `rhs` 可能的大小关系
fn orderings(p: ICmpPredicate) -> (Domain, u8) {
    match p {
        ICmpPredicate::Eq => (Domain::Any, EQ),
        ICmpPredicate::Ne => (Domain::Any, LT | GT),
        ICmpPredicate::Slt => (Domain::Signed, LT),
        ICmpPredicate::Sle => (Domain::Signed, LT | EQ),
        ICmpPredicate::Sgt => (Domain::Signed, GT),
        ICmpPredicate::Sge => (Domain::Signed, GT | EQ),
        ICmpPredicate::Ult => (Domain::Unsigned, LT),
        ICmpPredicate::Ule => (Domain::Unsigned, LT | EQ),
        ICmpPredicate::Ugt => (Domain::Unsigned, GT),
        ICmpPredicate::Uge => (Domain::Unsigned, GT | EQ),
    }
}

/// 操作数互换后的大小关系
const fn mirror(o: u8) -> u8 {
    (o & EQ) | ((o & LT) << 2) | ((o & GT) >> 2)
}

/// 不超过 64 位的整数类型的位宽
fn width(t: &Type<'_>) -> Option<u32> {
    match t {
        Type::Integer { width, .. } if (1..=64).contains(width) => Some(*width),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::Dialects;
    use mlirformat::dialects::{builtin, llvm};

    use super::*;
    use crate::{InstCombine, PassManager};

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(builtin::BuiltinDialect::all());
        ds.add(llvm::LlvmDialect::all());
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(GlobalValueNumbering::<crate::alias::P64>::new()).add(InstCombine::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 同块的两个游标参数：进来时是 p+8 / p+16，回边上是 r+8 / r+16，每条边上都差 8 字节——经 g 的写改不到 r 处，
    /// r 处的第二次读合并（sort 的 lomuto 分区循环）；改成回边上 r+8 / r+8 时两个游标会重合，不合并
    #[test]
    fn block_arg_cursors_disjoint() {
        let f = |back: &str| {
            alloc::format!(
                r#"llvm.func @f(%p: !llvm.ptr, %n: !llvm.ptr) -> i64 {{
  %g0 = llvm.getelementptr %p[8] : (!llvm.ptr) -> !llvm.ptr, i8
  %r0 = llvm.getelementptr %p[16] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%g0, %r0 : !llvm.ptr, !llvm.ptr)
^bb1(%g: !llvm.ptr, %r: !llvm.ptr):
  %c = llvm.icmp "ult" %r, %n : !llvm.ptr
  llvm.cond_br %c, ^bb2, ^bb3
^bb2:
  %x = llvm.load %r : !llvm.ptr -> i64
  llvm.store %x, %g : i64, !llvm.ptr
  %y = llvm.load %r : !llvm.ptr -> i64
  %g2 = llvm.getelementptr %r[8] : (!llvm.ptr) -> !llvm.ptr, i8
  %r2 = llvm.getelementptr %r[{back}] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.store %y, %r2 : i64, !llvm.ptr
  llvm.br ^bb1(%g2, %r2 : !llvm.ptr, !llvm.ptr)
^bb3:
  llvm.return %c0 : i64
}}
"#
            )
            .replace("llvm.return %c0", "%z = llvm.load %g : !llvm.ptr -> i64\n  llvm.return %z")
        };
        let out = run(&f("16"));
        assert_eq!(out.matches("llvm.load").count(), 2, "{out}");
        let out = run(&f("8"));
        assert_eq!(out.matches("llvm.load").count(), 3, "{out}");
    }

    /// 写→读转发、重复读合并；调用改不到没逃逸的槽，但会改到参数指向的内存
    /// 循环里读写同一个不变地址：前置块写过、回边上也写过，头里的读改成块参数沿边带过来（json 的读位置）
    #[test]
    fn loop_invariant_addr_load_forwarded() {
        let got = run(r#"llvm.func @f(%p: !llvm.ptr, %n: i64) -> i64 {
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.store %c1, %p : i64, !llvm.ptr
  llvm.br ^bb1
^bb1:
  %i = llvm.load %p : !llvm.ptr -> i64
  %lt = llvm.icmp "ult" %i, %n : i64
  llvm.cond_br %lt, ^bb2, ^bb3
^bb2:
  %i1 = llvm.add %i, %c1 : i64
  llvm.store %i1, %p : i64, !llvm.ptr
  llvm.br ^bb1
^bb3:
  llvm.return %i : i64
}
"#);
        assert_eq!(got.matches("llvm.load").count(), 0, "头里的读沿边带过来：{got}");
        assert_eq!(got.matches("llvm.store").count(), 2, "写都留着：{got}");
    }

    #[test]
    fn redundant_loads() {
        let src = "llvm.func @g()
llvm.func @f(%p: !llvm.ptr, %x: i32) -> i32 {
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %a = llvm.alloca %c1 x i32 : (i64) -> !llvm.ptr
  llvm.store %x, %a : i32, !llvm.ptr
  %0 = llvm.load %p : !llvm.ptr -> i32
  %1 = llvm.load %p : !llvm.ptr -> i32
  llvm.call @g() : () -> ()
  %2 = llvm.load %a : !llvm.ptr -> i32
  %3 = llvm.load %p : !llvm.ptr -> i32
  %4 = llvm.add %0, %1 : i32
  %5 = llvm.add %4, %2 : i32
  %6 = llvm.add %5, %3 : i32
  llvm.return %6 : i32
}
";
        let out = run(src);
        assert_eq!(out.matches("llvm.load").count(), 2, "{out}");
        assert!(out.contains("llvm.add %0, %0"), "{out}");
        assert!(out.contains(", %arg1 : i32"), "{out}");
    }

    /// 跨块：路径上有写就不转发
    #[test]
    fn clobber_on_path() {
        let src = "llvm.func @f(%p: !llvm.ptr, %q: !llvm.ptr, %c: i1) -> i32 {
  %0 = llvm.load %p : !llvm.ptr -> i32
  llvm.cond_br %c, ^bb1, ^bb2
^bb1:
  %k = llvm.mlir.constant(7 : i32) : i32
  llvm.store %k, %q : i32, !llvm.ptr
  llvm.br ^bb2
^bb2:
  %1 = llvm.load %p : !llvm.ptr -> i32
  %2 = llvm.add %0, %1 : i32
  llvm.return %2 : i32
}
";
        let out = run(src);
        assert_eq!(out.matches("llvm.load").count(), 2, "{out}");
    }

    /// 分支条件传播：`icmp eq x, 3` 的真边里 `x` 是 3，蕴含的比较与同一条件的分支折掉
    #[test]
    fn branch_facts() {
        let src = "llvm.func @f(%x: i64, %y: i64) -> i64 {
  %c3 = llvm.mlir.constant(3 : i64) : i64
  %0 = llvm.icmp \"eq\" %x, %c3 : i64
  llvm.cond_br %0, ^bb1, ^bb2
^bb1:
  %1 = llvm.mul %x, %y : i64
  llvm.return %1 : i64
^bb2:
  %2 = llvm.icmp \"ult\" %x, %y : i64
  llvm.cond_br %2, ^bb3, ^bb4
^bb3:
  %3 = llvm.icmp \"ule\" %x, %y : i64
  %4 = llvm.zext %3 : i1 to i64
  llvm.return %4 : i64
^bb4:
  llvm.return %y : i64
}
";
        let out = run(src);
        assert!(out.contains("llvm.mul %arg1, %"), "{out}");
        assert!(!out.contains("\"ule\""), "{out}");
    }

    /// 求最大元素：`load p`（p 是循环头的块参数，回边传 `select c, p, q`）沿块参数带过来，每圈只读一次；入口补读
    #[test]
    fn load_through_select_phi() {
        let src = r#"llvm.func @f(%base: !llvm.ptr, %n: i64) -> i32 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.br ^bb1(%base, %c0 : !llvm.ptr, i64)
^bb1(%best: !llvm.ptr, %i: i64):
  %q = llvm.getelementptr %base[%i] : (!llvm.ptr, i64) -> !llvm.ptr, i32
  %x = llvm.load %q : !llvm.ptr -> i32
  %m = llvm.load %best : !llvm.ptr -> i32
  %lt = llvm.icmp "ult" %x, %m : i32
  %nb = llvm.select %lt, %best, %q : i1, !llvm.ptr
  %ni = llvm.add %i, %c1 : i64
  %go = llvm.icmp "ult" %ni, %n : i64
  llvm.cond_br %go, ^bb1(%nb, %ni : !llvm.ptr, i64), ^bb2
^bb2:
  %r = llvm.load %nb : !llvm.ptr -> i32
  llvm.return %r : i32
}
"#;
        let out = run(src);
        let body = out.split("\n^bb1(").nth(1).unwrap().split("^bb2:").next().unwrap();
        assert_eq!(body.matches("llvm.load").count(), 1, "{out}");
        assert_eq!(out.split("\n^bb1(").next().unwrap().matches("llvm.load").count(), 1, "{out}");
    }

    /// 别名层：没逃逸的 noalias 参数指向的内存不会被经别的指针的写改到；没有 noalias 时要重读
    #[test]
    fn noalias_argument() {
        let f = |attr: &str| {
            alloc::format!(
                "llvm.func @f(%p: !llvm.ptr{attr}, %q: !llvm.ptr) -> i32 {{
  %c = llvm.mlir.constant(7 : i32) : i32
  %a = llvm.load %p : !llvm.ptr -> i32
  llvm.store %c, %q : i32, !llvm.ptr
  %b = llvm.load %p : !llvm.ptr -> i32
  %s = llvm.add %a, %b : i32
  llvm.return %s : i32
}}
"
            )
        };
        let got = run(&f(" {llvm.noalias}"));
        assert_eq!(got.matches("llvm.load").count(), 1, "{got}");
        let got = run(&f(""));
        assert_eq!(got.matches("llvm.load").count(), 2, "{got}");
    }
}
