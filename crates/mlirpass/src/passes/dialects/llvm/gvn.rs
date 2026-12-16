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
use moremath::DomTree;
use crate::passes::manager::{isolated_children, run_each};
use super::loops::edge_operands;
use crate::alias::{clobbers, reaching, same_gep, AliasExp, AliasResult, Clobber, FuncAlias, MemLoc, PtrWidth, Reach, P64};
use crate::{BranchTable, Pass, PassCx, PassError};

/// 全局值编号：冗余读与分支条件传播
/// 指针宽度是类型参数（[`P64`] / [`P32`]）
pub struct GlobalValueNumbering<P = P64> {
    width: PhantomData<fn() -> P>,
    branches: BranchTable,
    /// 试验开关 MLIRUNO_EXP_LDSEL（见 [`Func::loads`]），建 pass 时读一次
    ldsel: bool,
    /// 试验开关 MLIRUNO_EXP_REACHJOIN2 / MLIRUNO_EXP_REACHPRE2（见 [`Func::join_forward`]），建 pass 时读一次
    reachjoin: bool,
    reachpre: bool,
    /// 诊断开关 MLIRUNO_EXP_RJDIAG：REACHJOIN2 放弃时往 stderr 打原因（不改产物）
    rjdiag: bool,
    /// 试验开关 MLIRUNO_EXP_REACHPREDOM：REACHPRE2 补读时地址只要支配补读处（不必在入口块里定义）
    predom: bool,
    /// 试验开关 MLIRUNO_EXP_PHITR：沿块参数的读做地址翻译（见 [`Func::phi_load_up`]）
    phitr: bool,
    /// 试验开关 MLIRUNO_EXP_SELPROP：已知的条件在被支配处换掉用它作条件的 select（见 [`Func::propagate`]）
    selprop: bool,
    /// 试验开关 MLIRUNO_EXP_STORESINK：存下沉（见 [`Func::sink_store`]）
    storesink: bool,
    /// 别名层的试验开关（[`AliasExp`]），建 pass 时读一次
    alias: AliasExp,
}

impl<P> Default for GlobalValueNumbering<P> {
    fn default() -> Self {
        let on = |n: &str| std::env::var_os(n).is_some();
        Self { width: PhantomData, branches: BranchTable::upstream(), ldsel: on("MLIRUNO_EXP_LDSEL"), reachjoin: on("MLIRUNO_EXP_REACHJOIN2"), reachpre: on("MLIRUNO_EXP_REACHPRE2"), rjdiag: on("MLIRUNO_EXP_RJDIAG"), predom: on("MLIRUNO_EXP_REACHPREDOM"), phitr: on("MLIRUNO_EXP_PHITR"), selprop: on("MLIRUNO_EXP_SELPROP"), storesink: on("MLIRUNO_EXP_STORESINK"), alias: AliasExp::read() }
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
            let mut f = Func { gvn: self, ctx, cx, bidx: mlircontext::IdMap::default() };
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
    /// 当前 region 的块 → 序号（[`Self::region`] 开头建；原来各处 blocks.iter().position 线性查）
    bidx: mlircontext::IdMap<BlockId, usize>,
}

impl<P: PtrWidth> Func<'_, '_, P> {
    fn region(&mut self, ssa: &mut SsaCfg<'_>, func: OpId, r: RegionId) {
        let blocks = ssa.region(r).blocks().to_vec();
        if blocks.is_empty() {
            return;
        }
        self.bidx = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        let bidx = &self.bidx;
        let index = |b: BlockId| bidx.get(&b).copied();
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
        let dom = DomTree::new(&succs[..], 0);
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
            for &c in dom.children(v).iter().rev() {
                stack.push((c, false));
            }
        }
        let tidx = self.bidx.clone();
        let tree = Tree { blocks: &blocks, idx: &tidx, pre, post };

        // 1. 分支条件传播
        for b in 0..n {
            if tree.pre[b] == usize::MAX || preds[b].len() != 1 || b == 0 {
                continue;
            }
            self.propagate(ssa, &tree, preds[b][0], b);
        }

        // 2. 冗余读
        let mem = FuncAlias::<P>::new(ssa, func, r, self.gvn.alias);
        let mut work = vec![(0usize, Vec::<Known>::new())];
        while let Some((b, mut known)) = work.pop() {
            self.loads(ssa, &mem, blocks[b], &mut known);
            for &c in dom.children(b) {
                let mut k = known.clone();
                if preds[c] != [b] && !k.is_empty() {
                    // 写的位置用到时现取：前面块里的读被换掉、删掉后，写的地址可能已改成替换的值（预先取的会指向删掉的值）。
                    // 已经什么都不知道了就不必再求路径、取写（大函数里每个多前驱的子块都要扫一遍路径上的块）
                    'paths: for p in paths_between(&preds, b, c) {
                        for cl in &self.block_clobbers(ssa, blocks[p]) {
                            forget(ssa, &mem, &mut k, cl);
                            if k.is_empty() {
                                break 'paths;
                            }
                        }
                    }
                }
                work.push((c, k));
            }
        }

        // 3. 沿块参数的读
        let mut budget = 4 * n;
        let mut memo = PhiMemo::new(n, !self.gvn.reachjoin);
        while budget > 0
            && (self.phi_load(ssa, &blocks, &preds, &mem, &mut memo) || {
                let up = self.phi_load_up(ssa, &blocks, &preds, &mem);
                // phi_load_up 改了哪些块不细记：记住的失败全部作废
                if up {
                    memo.forget_all();
                }
                up
            })
        {
            budget -= 1;
        }

        // 4. 存下沉（试验开关 MLIRUNO_EXP_STORESINK）
        if self.gvn.storesink {
            let allocas: Vec<ValueId> = blocks.iter().flat_map(|&b| ssa.block(b).ops().collect::<Vec<_>>()).filter(|&o| ssa.op(o).is::<llvm::AllocaOp>()).map(|o| ssa.op(o).result(0)).collect();
            for a in allocas {
                self.sink_store(ssa, &succs, &preds, &tree, a);
            }
        }
    }

    /// 存下沉（试验开关 MLIRUNO_EXP_STORESINK）：`alloca` `a` 除生存期标记外只有一个写 S（地址就是 `a`，非易变、非原子），
    /// 其余用处都是把地址 `a` 存走（捕获点 C）——没有读，槽里的值只有经捕获出去的指针才看得到。把 S 挪到每个 C 前面（照抄 S 补一个写），
    /// 删掉 S。regex epsilon_closure：EARLYESC 把读都转发掉以后，sid 等槽每圈仍存一次，捕获只在拼 panic 参数的冷块。
    /// 要求（每个 C）：S 支配 C（同块时 S 在前）；从 S 往后、不再进 S 所在块、走得到 C 的路上（[`on`]）既不重新定义写入的值（C 处的
    /// 值就是最后那次 S 写的），也没有 `a` 的生存期标记；从 C 走不回 S 所在块（之后不会再写，捕获出去的指针看到的一直是这个值）。
    /// 动了 IR 为真
    fn sink_store(&self, ssa: &mut SsaCfg<'_>, succs: &[Vec<usize>], preds: &[Vec<usize>], tree: &Tree<'_>, a: ValueId) -> bool {
        let mut store: Option<(OpId, llvm::StoreOp)> = None;
        let mut caps: Vec<OpId> = Vec::new();
        let mut lifetimes: Vec<OpId> = Vec::new();
        for u in ssa.value(a).uses() {
            let op = ssa.op(u.op);
            if op.is::<llvm::LifetimeStartOp>() || op.is::<llvm::LifetimeEndOp>() {
                lifetimes.push(u.op);
                continue;
            }
            let Some(st) = op.get::<llvm::StoreOp>() else { return false };
            if st.addr == a && st.value != a && !st.volatile_ && st.ordering.is_none() && store.is_none() {
                store = Some((u.op, st));
            } else if st.value == a && st.addr != a {
                if !caps.contains(&u.op) {
                    caps.push(u.op);
                }
            } else {
                return false;
            }
        }
        let Some((s, sv)) = store else { return false };
        if caps.is_empty() {
            return false;
        }
        let pos = |ssa: &SsaCfg<'_>, o: OpId| ssa.op(o).parent_block().and_then(|b| tree.index(b));
        let Some(sb) = pos(ssa, s) else { return false };
        let n = succs.len();
        // 从 S 所在块往后、不再进它能到的块
        let mut fwd = vec![false; n];
        let mut work: Vec<usize> = succs[sb].clone();
        while let Some(b) = work.pop() {
            if b == sb || fwd[b] {
                continue;
            }
            fwd[b] = true;
            work.extend(succs[b].iter().copied());
        }
        let def = match ssa.value(sv.value).def() {
            mlirformat::Def::Result(d, _) => pos(ssa, d),
            mlirformat::Def::Arg(b, _) => tree.index(b),
            mlirformat::Def::Forward => return false,
        };
        for &c in &caps {
            let Some(cb) = pos(ssa, c) else { return false };
            if cb == sb {
                if !ssa.op(s).is_before(c) {
                    return false;
                }
            } else if !(fwd[cb] && tree.dominates(sb, cb)) {
                return false;
            }
            // S 到 C 的路上的块：fwd 里倒着走得到 C 的（不含 S 所在块）
            let mut on = vec![false; n];
            let mut w = alloc::vec![cb];
            while let Some(b) = w.pop() {
                if b == sb || on[b] || !fwd[b] {
                    continue;
                }
                on[b] = true;
                w.extend(preds[b].iter().copied());
            }
            if def.is_some_and(|d| d != sb && on[d]) {
                return false;
            }
            for &l in &lifetimes {
                let Some(lb) = pos(ssa, l) else { return false };
                let between = (lb == sb && ssa.op(s).is_before(l) && (cb != sb || ssa.op(l).is_before(c))) || (lb == cb && cb != sb && ssa.op(l).is_before(c)) || (lb != cb && on[lb]);
                if between {
                    return false;
                }
            }
            // 从 C 走不回 S 所在块
            let mut seen = vec![false; n];
            let mut w: Vec<usize> = succs[cb].clone();
            while let Some(b) = w.pop() {
                if b == sb {
                    return false;
                }
                if seen[b] {
                    continue;
                }
                seen[b] = true;
                w.extend(succs[b].iter().copied());
            }
        }
        for &c in &caps {
            Build::new(ssa, self.cx.dialects()).op(&sv, At::Before(c));
        }
        ssa.op_mut(s).erase();
        true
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
        let (b, pr, stop) = cfg;
        reaching(self.ctx, self.cx.dialects(), ssa, p, same, ty, (b, pr, stop, &self.bidx), at, UP_BLOCKS).value()
    }

    /// 做一处沿块参数的读；做了返回 `true`
    fn phi_load(&self, ssa: &mut SsaCfg<'_>, blocks: &[BlockId], preds: &[Vec<usize>], mem: &FuncAlias<P>, memo: &mut PhiMemo) -> bool {
        /// 前驱的着落
        enum Src {
            Have(ValueId),
            Select(ValueId, ValueId, ValueId),
            Load(ValueId),
        }
        let branches = &self.gvn.branches;
        for (h, &hb) in blocks.iter().enumerate().skip(1) {
            let args: Vec<ValueId> = ssa.block(hb).args().to_vec();
            // REACHJOIN2 开着时没有块参数的合流块也看（地址在 H 外的读用不到 H 的块参数）
            let reachjoin = self.gvn.reachjoin;
            if (args.is_empty() && !reachjoin) || preds[h].is_empty() {
                continue;
            }
            // 上次整个头都没做成、它看得到的块之后都没改过：这次也做不成（编译速度：每成功一次都从头重扫，块数 × 成功次数）
            if memo.still_fails(h, preds) {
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
                // 验证中（MLIRUNO_EXP_REACHJOIN2）：地址在 H 外时穿过合流块找值——各前驱末尾往上找，碰到合流块就接着找
                // 它各前驱末尾的值，需要处加块参数（REACHPRE2 关时只转发、不补读：哪里碰到可能改到它的 op 就整个不做）。
                // 原 REACHJOIN（4a11436c7 删）：regex epsilon_closure；kern::map 插入环（配 LOADPTR：桶写不再算改到 map，
                // 只有冷路径上的 reserve_rehash 改得到，那条路补读）
                if outside
                    && reachjoin
                    && let Some(acc) = self.access(ssa, o)
                    && self.join_forward(ssa, blocks, preds, mem, h, o, &acc)
                {
                    return true;
                }
                let mut plan = Vec::new();
                let mut fresh = false;
                // 地址在 H 外时至多一个前驱补读（进循环的那条边：原本每次进 H 都要读，挪到那个前驱末尾读一次）。
                let mut reload = if outside { 1 } else { 0 };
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
                    // 地址在 H 外（各前驱读的都是 H 里这处）：按位置判断写
                    let acc = if outside { self.access(ssa, o) } else { None };
                    let at = acc.as_ref().map(|a| (a, mem));
                    let src = if let Some(x) = self.available(ssa, pb, v, ssa.interners().legacy_type(l.res), (blocks, preds, hb), at) {
                        Src::Have(x)
                    } else if let Some(s) = ssa.value(v).defining_op().and_then(|d| ssa.op(d).get::<llvm::SelectOp>())
                        && let (Some(a), Some(b)) = (self.available(ssa, pb, s.true_value, ssa.interners().legacy_type(l.res), (blocks, preds, hb), None), self.available(ssa, pb, s.false_value, ssa.interners().legacy_type(l.res), (blocks, preds, hb), None))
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
                let ty = ssa.interners().legacy_type(l.res).clone();
                let h_ty = ssa.interners().legacy_ty(&ty);
                let arg = ssa.block_mut(hb).add_arg(h_ty, None);
                for (pb, term, src) in plan {
                    let val = match src {
                        Src::Have(x) => x,
                        Src::Select(c, a, b) => {
                            let h_res = ssa.interners().legacy_ty(&ty);
                            Build::new(ssa, self.cx.dialects()).value(&llvm::SelectOp { condition: c, true_value: a, false_value: b, res: h_res, ..Default::default() }, At::Before(term))
                        }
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
                // 改到的块：这个头、各前驱（终结符的实参、补读 / select）、读的结果的使用者所在的块（往外找到本 region 的块）
                let mut touched: Vec<usize> = alloc::vec![h];
                touched.extend(preds[h].iter().copied());
                for u in ssa.value(res).uses() {
                    let mut x = Some(u.op);
                    while let Some(y) = x {
                        if let Some(&i) = ssa.op(y).parent_block().and_then(|b| self.bidx.get(&b)) {
                            touched.push(i);
                            break;
                        }
                        x = ssa.op(y).parent_op();
                    }
                }
                ssa.value_mut(res).replace_all_uses(arg);
                ssa.op_mut(o).erase();
                memo.changed(&touched);
                return true;
            }
            memo.failed(h);
        }
        false
    }

    /// [`Self::phi_load`] 的穿过合流块：头 `h` 里的读 `o`（地址在 H 外）换成 H 的块参数，各前驱末尾的值沿 CFG 往上找
    /// （[`reaching`]），碰到合流块 J 就在 J 加块参数、接着找 J 各前驱末尾的值。先算完整个计划（哪里找不到就整个不做），再改 IR
    #[allow(clippy::too_many_arguments)]
    fn join_forward(&self, ssa: &mut SsaCfg<'_>, blocks: &[BlockId], preds: &[Vec<usize>], mem: &FuncAlias<P>, h: usize, o: OpId, acc: &Access) -> bool {
        let Some(l) = ssa.op(o).get::<llvm::LoadOp>() else { return false };
        let (addr, ty) = (l.addr, ssa.interners().legacy_type(l.res).clone());
        let branches = &self.gvn.branches;
        // 块（下标）末尾的值：读写到的值，或某个合流块（下标）的块参数
        #[derive(Clone, Copy)]
        enum Node {
            Leaf(ValueId),
            Phi(usize),
            /// 验证中（MLIRUNO_EXP_REACHPRE2）：块末尾补读一次（往上先碰到了可能改到它的 op）
            Reload(usize),
        }
        // 补读的前提：地址证得出可访问（提前读不会出错），且在入口块定义 / 是函数参数（支配补读处）
        let pre_base = self.gvn.reachpre && mem.dereferenceable(&mem.loc(ssa, acc));
        let pre_ok = pre_base && ssa.value(addr).block().is_none_or(|b| b == blocks[0]);
        // 验证中（MLIRUNO_EXP_REACHPREDOM）：地址所在的块支配补读处即可（从入口出发绕开它走不到那里）。regex epsilon_closure
        // 的 stack.len / visited.len：地址 gep %arg[16] 在第二个块里算，原来一律不补读（RJDIAG：regex 4238 次放弃全是 pre_ok=false）
        let addr_blk = ssa.value(addr).block().and_then(|b| self.bidx.get(&b).copied());
        let mut dom_cache: Vec<Option<bool>> = alloc::vec![None; blocks.len()];
        let mut dominated = |b: usize| -> bool {
            let Some(ab) = addr_blk else { return true };
            if let Some(v) = dom_cache[b] {
                return v;
            }
            // 入口出发、不进 ab，走得到 b 就不被支配；succs 由 preds 反过来
            let mut seen = alloc::vec![false; blocks.len()];
            let mut work = vec![0usize];
            let mut hit = false;
            while let Some(x) = work.pop() {
                if x == ab || core::mem::replace(&mut seen[x], true) {
                    continue;
                }
                if x == b {
                    hit = true;
                    break;
                }
                for (y, ps) in preds.iter().enumerate() {
                    if ps.contains(&x) {
                        work.push(y);
                    }
                }
            }
            let v = b == ab || !hit;
            dom_cache[b] = Some(v);
            v
        };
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
                if self.gvn.rjdiag {
                    std::eprintln!("rj2 放弃：节点超过 {JOIN_NODES}（头 {h}，读 {o:?}）");
                }
                return false;
            }
            let n = match reaching(self.ctx, self.cx.dialects(), ssa, blocks[b], &same, &ty, (blocks, preds, blocks[0], &self.bidx), Some((acc, mem)), JOIN_UP) {
                Reach::Value(v) => Node::Leaf(v),
                Reach::Join(jb) => {
                    let Some(&j) = self.bidx.get(&jb) else { return false };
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
                Reach::Clobber if pre_ok || (self.gvn.predom && pre_base && dominated(b)) => Node::Reload(b),
                r => {
                    if self.gvn.rjdiag {
                        let why = match r {
                            Reach::Clobber => "碰到可能改到它的 op，不能补读（REACHPRE2 关 / 地址不可访问 / 地址不在入口块）",
                            _ => "往上找不到（链太长或走到入口）",
                        };
                        std::eprintln!("rj2 放弃：{why}；块 {b}，头 {h}，读 {o:?}，pre_ok={pre_ok}");
                    }
                    return false;
                }
            };
            end.push((b, n));
        }
        if !end.iter().any(|(_, n)| matches!(n, Node::Leaf(_))) {
            if self.gvn.rjdiag {
                std::eprintln!("rj2 放弃：没有现成的值（头 {h}，读 {o:?}）");
            }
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
        let args: Vec<(usize, ValueId)> = phis.iter().map(|&j| (j, { let h_ty = ssa.interners().legacy_ty(&ty); ssa.block_mut(blocks[j]).add_arg(h_ty, None) })).collect();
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

/// [`Func::join_forward`] 至多找多少个块的末尾值
const JOIN_NODES: usize = 256;

/// [`Func::join_forward`] 每次沿单前驱链往上至多走的块数
const JOIN_UP: usize = 32;

    /// 沿块参数的读的推广：读在只有一个前驱的块里、地址在外面定义时，沿唯一前驱往上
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
                        Some(g) if self.gvn.phitr && !in_chain(g.base) => {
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
                let mut plan: Vec<(BlockId, OpId, Option<ValueId>)> = Vec::new();
                let mut reload = 1;
                // 翻译的补读：（前驱，常量字节偏移）
                let mut trans_reload: Vec<(BlockId, i64)> = Vec::new();
                for &p in &preds[h] {
                    let pb = blocks[p];
                    let Some((term, _, ins)) = edge_operands(ssa, branches, pb, hb) else { break };
                    let found = match trans {
                        None => self.available(ssa, pb, l.addr, ssa.interners().legacy_type(l.res), (blocks, preds, hb), Some((&acc, mem))),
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
                            let konst = ssa.const_u64(v).map(|kv| (kv.wrapping_add(c) as i64).wrapping_mul(sz as i64));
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
                            let got = self.available_with(ssa, pb, &same, ssa.interners().legacy_type(l.res), (blocks, preds, hb), None);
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
                let arg_ty = ssa.interners().legacy_type(l.res).clone();
                let h_ty = ssa.interners().legacy_ty(&arg_ty);
                let arg = ssa.block_mut(hb).add_arg(h_ty, None);
                for (pb, term, v) in plan {
                    let val = match v {
                        Some(v) => v,
                        None if trans.is_some() => {
                            // 翻译的补读：gep base[常量字节] + 读
                            let (base, _, _, _) = trans.expect("checked");
                            let off = trans_reload.iter().find(|(b, _)| *b == pb).map_or(0, |&(_, o)| o);
                            let pty = ssa.value(base).ty_id();
                            let g = llvm::GEPOp {
                                base,
                                dynamic_indices: Vec::new(),
                                raw_constant_indices: Attribute::dense_array(32, &[off]),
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
        if self.gvn.selprop {
            let mut i = 0;
            while i < facts.len() {
                let (v, k) = facts[i];
                if let Some(x) = ssa.value(v).defining::<llvm::XOrOp>()
                    && ssa.value(v).ty().scalar_int_width() == Some(1)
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
                if ssa.value(v).ty().scalar_int_width() != Some(1) {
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
            let Some(w) = ty.scalar_int_width() else { continue };
            let dominated = |ssa: &SsaCfg<'_>, o: OpId| ssa.op(o).parent_block().and_then(|b| tree.index(b)).is_some_and(|b| tree.dominates(to, b));
            if !ssa.value(v).uses().iter().any(|u| dominated(ssa, u.op)) {
                continue;
            }
            let value = if w == 1 {
                Attribute::Bool(k & 1 == 1)
            } else {
                let k = if w >= 64 { k as i64 } else { ((k << (64 - w)) as i64) >> (64 - w) };
                Attribute::of_int(k as i128, mlircontext::IntoStatic::into_static(ty.clone()))
            };
            let mut b = Build::new(ssa, self.cx.dialects());
            let h_res = b.ssa.interners().legacy_ty(&mlircontext::IntoStatic::into_static(ty));
            let c = b.value(&llvm::ConstantOp { value, res: h_res, ..Default::default() }, At::Start(tb));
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
                let hit = known.iter().rev().find(|k| (k.ptr == l.addr || k.loc.same(&loc)) && ssa.value(k.val).ty_id() == l.res).map(|k| k.val);
                // 试验中（开关 MLIRUNO_EXP_LDSEL）：读 select(c, p, q)、p 与 q 处刚读过（中间没有改到它们的写）时，改成在两个读出的值
                // 之间选（同 LLVM InstCombine 两边都已读过的 load(select)）——sort bidirectional_merge 每步读 l、读 r、比较后
                // 选出指针再读一次，3 次读 → 2 次
                let hit = hit.or_else(|| {
                    if !self.gvn.ldsel {
                        return None;
                    }
                    let sel = ssa.value(l.addr).defining::<llvm::SelectOp>()?;
                    let val_of = |p: ValueId| known.iter().rev().find(|k| k.ptr == p && ssa.value(k.val).ty_id() == l.res).map(|k| k.val);
                    let (a, b) = (val_of(sel.true_value)?, val_of(sel.false_value)?);
                    let h_res = l.res;
                    Some(Build::new(ssa, self.cx.dialects()).value(&llvm::SelectOp { condition: sel.condition, true_value: a, false_value: b, res: h_res, ..Default::default() }, At::Before(o)))
                });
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

/// [`Func::phi_load`] 的"做不成"记忆（编译速度，产物不变）：头 h 上次整个扫完没做成时记下时刻；之后它看得到的块
/// （它自己、各前驱、各前驱往上的单前驱链至多 [`UP_BLOCKS`] 块——`available` 找值的范围）都没被改过，再扫也做不成。
/// 每次做成记下改到的块的时刻。REACHJOIN2 开着时 join_forward 看得更远，不用记忆
struct PhiMemo {
    on: bool,
    now: u64,
    /// 块最后被改的时刻
    ver: Vec<u64>,
    /// 头最后一次整个没做成的时刻（0：没有）
    fail: Vec<u64>,
}

impl PhiMemo {
    fn new(n: usize, on: bool) -> Self {
        Self { on, now: 1, ver: alloc::vec![0; n], fail: alloc::vec![0; n] }
    }

    fn failed(&mut self, h: usize) {
        if self.on {
            self.fail[h] = self.now;
        }
    }

    fn changed(&mut self, blocks: &[usize]) {
        self.now += 1;
        for &b in blocks {
            self.ver[b] = self.now;
        }
        self.now += 1;
    }

    fn forget_all(&mut self) {
        self.fail.iter_mut().for_each(|f| *f = 0);
    }

    /// 头 `h` 上次没做成、之后它看得到的块都没改过
    fn still_fails(&self, h: usize, preds: &[Vec<usize>]) -> bool {
        let t = self.fail[h];
        if !self.on || t == 0 || self.ver[h] >= t {
            return false;
        }
        for &p in &preds[h] {
            let mut b = p;
            for _ in 0..=UP_BLOCKS {
                if self.ver[b] >= t {
                    return false;
                }
                match preds[b].as_slice() {
                    [q] if *q != h => b = *q,
                    _ => break,
                }
            }
        }
        true
    }
}

/// 支配树（先序区间）
struct Tree<'b> {
    blocks: &'b [BlockId],
    /// 块 → 序号（[`Func::bidx`]）
    idx: &'b mlircontext::IdMap<BlockId, usize>,
    pre: Vec<usize>,
    post: Vec<usize>,
}

impl Tree<'_> {
    fn index(&self, b: BlockId) -> Option<usize> {
        self.idx.get(&b).copied()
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
    if known.is_empty() {
        return;
    }
    // 写的位置只算一次（原来对每个已知值各算一遍）
    let wloc = match cl {
        Clobber::Write(w, _) => Some(mem.loc(ssa, w)),
        Clobber::Escaped(_) => None,
    };
    known.retain(|k| match cl {
        Clobber::Write(w, o) => mem.alias_at(ssa, w, wloc.as_ref(), &k.acc) == AliasResult::No || (mem.early_escape() && mem.uncaptured_write(ssa, w, wloc.as_ref(), *o, &mem.loc(ssa, &k.acc))),
        // 只传给了不被捕获的参数的栈对象，没拿到它的调用改不到（见 FuncAlias::op_clobbers）
        // 调用那支不用"还没被捕获"（见 alias::reach 的 untouched）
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

    /// 存下沉（STORESINK）：环里每圈把计数器存进槽，槽只在冷块里被捕获（地址存走后调用）——存挪到捕获前，环里不再存
    #[test]
    fn sink_store_to_capture() {
        let src = r#"llvm.func @g(!llvm.ptr)
llvm.func @f(%n: i64, %out: !llvm.ptr) {
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %a = llvm.alloca %c1 x i64 : (i64) -> !llvm.ptr
  llvm.br ^bb1(%c0 : i64)
^bb1(%i: i64):
  llvm.store %i, %a : i64, !llvm.ptr
  %bad = llvm.icmp "ugt" %i, %n : i64
  llvm.cond_br %bad, ^bb3, ^bb2
^bb2:
  %j = llvm.add %i, %c1 : i64
  %done = llvm.icmp "eq" %j, %n : i64
  llvm.cond_br %done, ^bb4, ^bb1(%j : i64)
^bb3:
  llvm.store %a, %out : !llvm.ptr, !llvm.ptr
  llvm.call @g(%out) : (!llvm.ptr) -> ()
  llvm.unreachable
^bb4:
  llvm.return
}
"#;
        let mut ds = Dialects::new();
        ds.add(builtin::BuiltinDialect::all());
        ds.add(llvm::LlvmDialect::all());
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        let gvn = GlobalValueNumbering::<crate::alias::P64> { storesink: true, ..Default::default() };
        PassManager::new().add(gvn).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        let got = ds.print(&ctx, &ssa, false, &crate::test_exec());
        let lines: Vec<&str> = got.lines().collect();
        let head = lines.iter().position(|l| l.trim_start().starts_with("^bb1(")).expect("环头");
        let body: Vec<&&str> = lines[head + 1..].iter().take_while(|l| !l.trim_start().starts_with('^')).collect();
        assert!(!body.iter().any(|l| l.contains("llvm.store")), "{got}");
        assert_eq!(got.matches("llvm.store").count(), 2, "{got}");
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
    /// （头要有块参数——真实循环总有计数；phi_load 不看没有块参数的头，见 Func::phi_load 开头）
    #[test]
    fn loop_invariant_addr_load_forwarded() {
        let got = run(r#"llvm.func @f(%p: !llvm.ptr, %n: i64) -> i64 {
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.store %c1, %p : i64, !llvm.ptr
  llvm.br ^bb1(%c1 : i64)
^bb1(%k: i64):
  %i = llvm.load %p : !llvm.ptr -> i64
  %lt = llvm.icmp "ult" %i, %n : i64
  llvm.cond_br %lt, ^bb2, ^bb3
^bb2:
  %i1 = llvm.add %i, %c1 : i64
  llvm.store %i1, %p : i64, !llvm.ptr
  %k1 = llvm.add %k, %c1 : i64
  llvm.br ^bb1(%k1 : i64)
^bb3:
  %r = llvm.add %i, %k : i64
  llvm.return %r : i64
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
