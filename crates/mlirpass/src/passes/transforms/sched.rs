//! 指令调度的通用部分，不是 pass：寄存器分配之前，每个基本块里按延迟做表调度（list scheduling），同 LLVM 的
//! MachineScheduler（`GenericScheduler`，自顶向下）。各目标（`riscv_sched.rs`、`aarch64_sched.rs`）给调度表 [`Model`]：
//!
//! - 每个 op 登记一项 [`Sched`]：类别（[`Kind`]）与结果的延迟（拍）。延迟照 LLVM 里 rustc 缺省 CPU 的调度模型。
//!   延迟只看 op 名的直接登记（[`Model::pure`] 等）；要看字段的由 op 实现 [`SchedOp`]（[`Model::typed`]）。
//! - **没登记的 op 报错**（不当屏障悄悄放过）。
//!
//! 依赖（都在块内）：
//! - 数据：operand 由块内的 op 定义，边权是定义者的延迟；
//! - 内存：读在之前可能与它重叠的写之后，写在之前可能与它重叠的读写之后（访存事实 + 别名层 [`FuncAlias`]；
//!   访存事实不明的按什么都可能重叠）；
//! - 屏障（调用、跳转、原子、fence 等）：前面的都在它之前，后面的都在它之后；
//! - 唯一的资源：类型是物理寄存器（实参、返回值、`sp` 等）或不参与分配的寄存器（如 aarch64 的 `nzcv`）的值，
//!   同一个资源的定义在之前的定义与使用之后、使用在之前的定义之后——重排后这些值的活跃区间不交叠；
//! - 块的最后一条（终结符）留在最后。
//!
//! 调度：自底向上的表调度（同 LLVM GenericScheduler 的自底向上一半）：从块末往上按拍排，每拍至多 [`Model::width`] 条；
//! 某类活跃的虚拟寄存器到了 [`Model::pressure`] 时先挑让它降得最多的，否则先挑从块首起路径（按延迟）最长的，再按原次序。
//! 定义贴着使用放，活跃区间短。

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, IdMap, IdSet, Op, OpId, RegionId, Type, ValueId};
use mlirformat::{Access, AccessKind, At, Def, Entry, OpRef, SsaCfg, Table, Typed};
use unoalloc::RegClass;

use crate::alias::{AliasExp, AliasResult, FuncAlias, MemEffects, MemLoc, P64};
use super::machine::Roles;
use crate::PassCx;

/// op 的类别
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// 只读写寄存器
    Pure,
    /// 读内存
    Load,
    /// 写内存
    Store,
    /// 前后都不越过（调用、跳转、原子、fence、系统指令）
    Barrier,
}

/// 一个 op 的调度信息
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Sched {
    pub(super) kind: Kind,
    /// 结果可用前的拍数
    pub(super) latency: u32,
}

/// 延迟看字段的 op 实现：给出这条指令的调度信息
pub(super) trait SchedOp<'a>: Op<'a> {
    fn sched(&self) -> Sched;
}

/// [`Model`] 的表项
trait SchedEntry: Send + Sync {
    fn sched(&self, op: OpRef<&SsaCfg<'_>>) -> Option<Sched>;
}

/// 只看 op 名的一项
struct Fixed(Sched);

impl SchedEntry for Fixed {
    fn sched(&self, _op: OpRef<&SsaCfg<'_>>) -> Option<Sched> {
        Some(self.0)
    }
}

impl<T: for<'a> SchedOp<'a>> SchedEntry for Typed<T> {
    fn sched(&self, op: OpRef<&SsaCfg<'_>>) -> Option<Sched> {
        op.get::<T>().map(|t| t.sched())
    }
}

impl<T: for<'a> SchedOp<'a> + 'static> Entry<T> for dyn SchedEntry {
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

/// 一个目标的调度表与机器参数
pub(super) struct Model {
    table: Table<dyn SchedEntry>,
    /// 每拍至多发射几条
    width: u32,
    /// 每类寄存器（整数、浮点）活跃的虚拟寄存器到多少时先顾寄存器压力
    pressure: [usize; 2],
    /// 试验开关 MLIRUNO_EXP_LDCLUSTER（见 [`schedule`]）：建模型（即建 pass）时读一次
    cluster: bool,
    /// 别名层的试验开关（[`AliasExp`]），建模型时读一次
    alias: AliasExp,
    /// 乱序执行的核（x86）：延迟由硬件藏，调度不按延迟排（可排时机不看延迟、不比关键路径），只做 biasPhysReg、超压减压、
    /// CopyConstrain 与源次序（同 LLVM：调度模型有 MicroOpBufferSize 的乱序核，GenericScheduler 基本不按延迟重排）
    out_of_order: bool,
}

impl Model {
    pub(super) fn new(width: u32, pressure: [usize; 2]) -> Self {
        Self { table: Table::new(), width, pressure, cluster: std::env::var_os("MLIRUNO_EXP_LDCLUSTER").is_some(), alias: AliasExp::read(), out_of_order: false }
    }

    /// 标成乱序执行的核（见 [`Model::out_of_order`] 字段）
    pub(super) fn out_of_order(&mut self) -> &mut Self {
        self.out_of_order = true;
        self
    }

    /// 登记 `T`；登记过的换掉（一个 op 一项，后登记的算数：宿主可以改登记目标表里的 op）
    fn fixed<T: Op<'static>>(&mut self, kind: Kind, latency: u32) -> &mut Self {
        let list = self.table.list_mut(Typed::<T>::name());
        list.clear();
        list.push(Box::new(Fixed(Sched { kind, latency })));
        self
    }

    /// 只读写寄存器的 op，结果延迟 `latency`
    pub(super) fn pure<T: Op<'static>>(&mut self, latency: u32) -> &mut Self {
        self.fixed::<T>(Kind::Pure, latency)
    }

    /// 读内存的 op
    pub(super) fn load<T: Op<'static>>(&mut self, latency: u32) -> &mut Self {
        self.fixed::<T>(Kind::Load, latency)
    }

    /// 写内存的 op
    pub(super) fn store<T: Op<'static>>(&mut self) -> &mut Self {
        self.fixed::<T>(Kind::Store, 1)
    }

    /// 屏障（结果延迟 `latency`，如调用的返回值）
    pub(super) fn barrier<T: Op<'static>>(&mut self, latency: u32) -> &mut Self {
        self.fixed::<T>(Kind::Barrier, latency)
    }

    /// 延迟看字段的 op
    pub(super) fn typed<T: for<'a> SchedOp<'a> + 'static>(&mut self) -> &mut Self {
        self.table.add::<T>();
        self
    }

    fn sched(&self, ssa: &SsaCfg<'_>, op: OpId) -> Result<Sched, String> {
        let name = ssa.op(op).name();
        if let Some(s) = self.table.get(name).and_then(|h| h.sched(ssa.op(op))) {
            return Ok(s);
        }
        Err(format!("指令调度：调度表里没有登记 `{name}`"))
    }
}

/// 目标：调度表与寄存器类型
pub(super) trait Target {
    fn model(&self) -> &Model;
    /// 值的寄存器：类与物理编号（`None` 为虚拟）；不是寄存器为 `None`
    fn reg_of(&self, t: &Type<'_>) -> Option<(RegClass, Option<u8>)>;
    /// 认拷贝的事实表（[`Roles::copy_src`]），给 biasPhysReg 用；表里是 `dyn`、不跨线程，每次调度现建
    fn copy_roles(&self) -> Roles;
}

/// 唯一的资源：物理寄存器，或不参与分配的寄存器类型（按类型名）
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Res {
    Phys(u8, u8),
    Other(String),
}

/// 值占的唯一资源；虚拟寄存器为 `None`
fn resource(t: &dyn Target, ty: &Type<'_>) -> Option<Res> {
    match t.reg_of(ty) {
        Some((_, None)) => None,
        Some((c, Some(n))) => Some(Res::Phys(c.index() as u8, n)),
        None => Some(Res::Other(format!("{ty}"))),
    }
}

/// 虚拟寄存器的类（0 整数，1 浮点）；不是虚拟寄存器为 `None`
fn vclass(t: &dyn Target, ty: &Type<'_>) -> Option<usize> {
    match t.reg_of(ty)? {
        (RegClass::Int, None) => Some(0),
        (RegClass::Float, None) => Some(1),
        _ => None,
    }
}

/// 调度 `root` 里每个 `func.func` 的每个块
pub(super) fn run(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, t: &dyn Target) -> Result<(), String> {
    let cluster = t.model().cluster;
    let branches = crate::BranchTable::machine();
    let roles = t.copy_roles();
    let funcs: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).collect();
    for f in funcs {
        let Some(&region) = ssa.op(f).regions().first() else { continue };
        let through = live_through(ssa, t, region);
        let fa = FuncAlias::<P64>::new(ssa, f, region, t.model().alias);
        for b in ssa.region(region).blocks().to_vec() {
            let ops: Vec<OpId> = ssa.block(b).ops().collect();
            let mem: Vec<Option<Vec<Access>>> = ops.iter().map(|&o| cx.dialects().effects(cx.ctx(), ssa, o).filter(|a| !a.is_empty())).collect();
            let order = schedule(ssa, t, &ops, through.get(&b).copied().unwrap_or_default(), &fa, &mem, cluster, &loop_carried(ssa, &branches, b), &roles)?;
            if order != ops {
                let term = *ops.last().expect("块非空");
                for &o in &order[..order.len() - 1] {
                    ssa.op_mut(o).move_to(At::Before(term));
                }
            }
        }
    }
    Ok(())
}

/// 依赖图的一条边：前驱、拍数
struct Edge {
    from: usize,
    lat: u32,
}

/// 一个块里 op 的新次序
/// 每个块里穿过而不用的虚拟寄存器各类的个数（块进口活跃、块内没有使用）：占着寄存器，算进压力的底数
fn live_through(ssa: &SsaCfg<'_>, t: &dyn Target, region: RegionId) -> IdMap<BlockId, [usize; 2]> {
    let mut count: IdMap<BlockId, [usize; 2]> = IdMap::default();
    let block_of = |o: OpId| ssa.op(o).parent_block();
    for &b in ssa.region(region).blocks() {
        let defs = ssa.block(b).args().iter().copied().chain(ssa.block(b).ops().flat_map(|o| ssa.op(o).results().iter().copied()));
        for v in defs.collect::<Vec<ValueId>>() {
            let Some(c) = vclass(t, ssa.value(v).ty()) else { continue };
            let used: IdSet<BlockId> = ssa.value(v).uses().iter().filter_map(|u| block_of(u.op)).collect();
            // 从使用的块往前驱回溯到定义块：途经的块进口都活跃
            let mut seen: IdSet<BlockId> = IdSet::default();
            let mut work: Vec<BlockId> = used.iter().copied().filter(|&u| u != b).collect();
            while let Some(x) = work.pop() {
                if x == b || !seen.insert(x) {
                    continue;
                }
                if !used.contains(&x) {
                    count.entry(x).or_default()[c] += 1;
                }
                work.extend(ssa.block(x).preds().iter().filter_map(|u| block_of(u.op)));
            }
        }
    }
    count
}

/// 一个块里 op 的新次序；`base`：穿过这个块的虚拟寄存器数
/// 块 `b` 的终结符传给各后继的（后继的块参数，实参）：实参进到块参数（如环的回边：新值替换旧值进下一圈）
fn loop_carried(ssa: &SsaCfg<'_>, branches: &crate::BranchTable, b: BlockId) -> Vec<(ValueId, ValueId)> {
    let Some(t) = ssa.block(b).ops().last() else { return Vec::new() };
    let mut out = Vec::new();
    for (k, &s) in ssa.op(t).successors().iter().enumerate() {
        let Some(args) = branches.operands(ssa, t, k) else { continue };
        for (p, v) in ssa.block(s).args().iter().copied().zip(args) {
            if p != v {
                out.push((p, v));
            }
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn schedule(ssa: &SsaCfg<'_>, t: &dyn Target, ops: &[OpId], base: [usize; 2], fa: &FuncAlias<P64>, mem: &[Option<Vec<Access>>], cluster: bool, carried: &[(ValueId, ValueId)], roles: &Roles) -> Result<Vec<OpId>, String> {
    let model = t.model();
    let n = ops.len();
    let info: Vec<Sched> = ops.iter().map(|&o| model.sched(ssa, o)).collect::<Result<_, _>>()?;
    if n < 3 {
        return Ok(ops.to_vec());
    }
    let index: IdMap<OpId, usize> = ops.iter().enumerate().map(|(i, &o)| (o, i)).collect();
    let mut preds: Vec<Vec<Edge>> = (0..n).map(|_| Vec::new()).collect();
    // 上一个屏障之后的读写；两条访存要排序：至少一边写，且可能重叠（访存事实不明的都算）
    let mut accesses: Vec<usize> = Vec::new();
    let overlap = |i: usize, j: usize| match (&mem[i], &mem[j]) {
        (Some(a), Some(b)) => a.iter().any(|x| b.iter().any(|y| (x.kind == AccessKind::Write || y.kind == AccessKind::Write) && fa.alias(ssa, x, y) != AliasResult::No)),
        _ => true,
    };
    let mut last_barrier: Option<usize> = None;
    let mut since_barrier: Vec<usize> = Vec::new();
    let mut res_def: BTreeMap<Res, usize> = BTreeMap::new();
    let mut res_uses: BTreeMap<Res, Vec<usize>> = BTreeMap::new();
    for (i, &o) in ops.iter().enumerate() {
        let p = &mut preds[i];
        for &v in ssa.op(o).operands() {
            if let Def::Result(d, _) = ssa.value(v).def() {
                if let Some(&j) = index.get(&d) {
                    p.push(Edge { from: j, lat: info[j].latency });
                }
            }
        }
        if let Some(b) = last_barrier {
            p.push(Edge { from: b, lat: 0 });
        }
        match info[i].kind {
            Kind::Pure => {}
            Kind::Load | Kind::Store => {
                let load = info[i].kind == Kind::Load;
                p.extend(accesses.iter().filter(|&&j| !(load && info[j].kind == Kind::Load) && overlap(i, j)).map(|&j| Edge { from: j, lat: 0 }));
                accesses.push(i);
            }
            Kind::Barrier => {
                p.extend(since_barrier.iter().map(|&j| Edge { from: j, lat: 0 }));
                last_barrier = Some(i);
                since_barrier.clear();
                accesses.clear();
            }
        }
        if info[i].kind != Kind::Barrier {
            since_barrier.push(i);
        }
        // 唯一的资源：先记使用，再记定义
        for &v in ssa.op(o).operands() {
            let Some(r) = resource(t, ssa.value(v).ty()) else { continue };
            if let Some(&d) = res_def.get(&r) {
                p.push(Edge { from: d, lat: 0 });
            }
            res_uses.entry(r).or_default().push(i);
        }
        for &v in ssa.op(o).results() {
            let Some(r) = resource(t, ssa.value(v).ty()) else { continue };
            if let Some(&d) = res_def.get(&r) {
                p.push(Edge { from: d, lat: 0 });
            }
            p.extend(res_uses.remove(&r).unwrap_or_default().into_iter().filter(|&j| j != i).map(|j| Edge { from: j, lat: 0 }));
            res_def.insert(r, i);
        }
    }
    // 终结符留在最后
    let last = n - 1;
    preds[last].extend((0..last).map(|j| Edge { from: j, lat: 0 }));
    // CopyConstrain（同 LLVM GenericScheduler）：传给后继块参数的实参若在本块定义，它的定义排在那个块参数（环里即旧值）在本块的
    // 所有其它用处之后（环头 + 环体两块的回边也算），
    // 旧值死在新值定义处、两者能合成一个寄存器，回边上不用拷贝；加边会成环（某个用处依赖新值）就不加。原来自底向上按源次序
    // 会把旧值的用处排到新值定义之下（cg-r30 quicksort 搬运 3.2 → 74.7M）
    for &(p, v) in carried {
        let Some(&d) = ssa.value(v).defining_op().and_then(|d| index.get(&d)) else { continue };
        let users: Vec<usize> = ssa.value(p).uses().iter().filter_map(|u| index.get(&top_in(ssa, u.op, &index)).copied()).filter(|&u| u != d && u != last).collect();
        for u in users {
            // d 能走到 u（u 依赖 d）就不加，否则成环
            let mut seen = vec![false; n];
            let mut work = vec![u];
            let mut reaches = false;
            while let Some(x) = work.pop() {
                if x == d {
                    reaches = true;
                    break;
                }
                if seen[x] {
                    continue;
                }
                seen[x] = true;
                work.extend(preds[x].iter().map(|e| e.from).filter(|&f| f != x));
            }
            if !reaches && !preds[d].iter().any(|e| e.from == u) {
                preds[d].push(Edge { from: u, lat: 0 });
            }
        }
    }

    // 后继（自底向上排：一个 op 的后继都排好了才能排它）
    let mut succs: Vec<Vec<(usize, u32)>> = (0..n).map(|_| Vec::new()).collect();
    for (i, p) in preds.iter().enumerate() {
        for e in p {
            if e.from != i {
                succs[e.from].push((i, e.lat));
            }
        }
    }
    // 从块首到这里的最长路径（按延迟）：自底向上时它越长越在关键路径上，先排（越靠下）
    let mut depth = vec![0u32; n];
    for i in 0..n {
        depth[i] = preds[i].iter().filter(|e| e.from != i).map(|e| depth[e.from] + e.lat).max().unwrap_or(0);
    }
    // 到块尾的路径（按延迟，LLVM 的 SUnit height；CopyConstrain 的边可能指向前面的 op，按后继反复松弛到不动）与关键路径
    // （LLVM Rem.CriticalPath：depth + height 的最大值）
    let mut height = vec![0u32; n];
    loop {
        let mut changed = false;
        for i in (0..n).rev() {
            let h = succs[i].iter().map(|&(s, l)| height[s] + l).max().unwrap_or(0);
            if h > height[i] {
                height[i] = h;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let critical = (0..n).map(|i| depth[i] + height[i]).max().unwrap_or(0);

    // 虚拟寄存器的活跃（自底向上）：块末活跃的（块外有用处的块内定义、块外定义的块外也用的不算——它们在 base 里）一开始就活跃；
    // 自底向上遇到一个值的第一次（即最靠下的）使用时它变活跃，排到它的定义时死
    let mut class: IdMap<ValueId, usize> = IdMap::default();
    let mut live: IdSet<ValueId> = IdSet::default();
    let mut count = base;
    for &o in ops {
        for &v in ssa.op(o).results() {
            let Some(c) = vclass(t, ssa.value(v).ty()) else { continue };
            class.insert(v, c);
            if ssa.value(v).uses().iter().any(|u| !index.contains_key(&top_in(ssa, u.op, &index))) && live.insert(v) {
                count[c] += 1;
            }
        }
        for &v in ssa.op(o).operands() {
            let Some(c) = vclass(t, ssa.value(v).ty()) else { continue };
            class.insert(v, c);
            // 块外定义、块外也还要用的（活出块）：块末就活着
            let outside_def = match ssa.value(v).def() {
                Def::Result(d, _) => !index.contains_key(&top_in(ssa, d, &index)),
                _ => true,
            };
            if outside_def && ssa.value(v).uses().iter().any(|u| !index.contains_key(&top_in(ssa, u.op, &index))) && live.insert(v) {
                count[c] += 1;
            }
        }
    }
    let over = |count: &[usize; 2], c: usize| count[c] >= model.pressure[c];
    // 排 `i`（自底向上）后各类活跃数的变化：它的结果在这之上不再活跃（减一），没活跃过的 operand 从这里起活跃（加一）
    let delta = |live: &IdSet<ValueId>, i: usize| -> [i64; 2] {
        let mut d = [0i64; 2];
        for &v in ssa.op(ops[i]).results() {
            if let Some(&c) = class.get(&v)
                && live.contains(&v)
            {
                d[c] -= 1;
            }
        }
        let operands = ssa.op(ops[i]).operands();
        for (k, &v) in operands.iter().enumerate() {
            if operands[..k].contains(&v) || live.contains(&v) {
                continue;
            }
            if let Some(&c) = class.get(&v) {
                d[c] += 1;
            }
        }
        d
    };

    // 试验开关（验证中，默认关，MLIRUNO_EXP_LDCLUSTER）：上一条排的是读时，就绪的读里有同基址、偏移紧挨着的先排
    // （同 LLVM MachineScheduler 的读聚拢，好让分配后配成 ldp）
    let near: Vec<Option<(u64, [MemLoc; 3])>> = if cluster {
        (0..n)
            .map(|i| {
                let acc = mem.get(i)?.as_ref()?;
                let [a] = acc.as_slice() else { return None };
                let mlirformat::AccessSize::Fixed(Some(sz)) = &a.size else { return None };
                if a.kind != AccessKind::Read || a.ordered || a.addr.is_none() {
                    return None;
                }
                let at = |d: i64| {
                    let mut b = a.clone();
                    b.offset += d;
                    fa.loc(ssa, &b)
                };
                let k = i64::try_from(*sz).ok()?;
                Some((*sz, [at(0), at(-k), at(k)]))
            })
            .collect()
    } else {
        Vec::new()
    };

    // 自底向上的表调度（同 LLVM GenericScheduler 的自底向上那一半）：按拍从块末往上排，每拍至多 width 条；一个 op 的后继
    // 都排好、且离它们的延迟够了才可排。挑选次序：
    // 0. biasPhysReg：拷进物理寄存器的先排，从物理寄存器拷出的后排（见 `bias`）；
    // 1. 有类超压时，先挑让超压类活跃数降得最多的（RegExcess）；有可排的不加压的在等延迟、而这一拍能排的都加压时空等一拍；
    // 2. 延迟（LLVM tryLatency，自底向上；只在 ReduceLatency 策略下比，见下）：到块尾的路径（height）超过已排延迟的、会停顿的，
    //    height 小的先排；再按从块首起的路径（depth）长的先排。延迟不是瓶颈时不比——按延迟一路排会把各路运算交错开，
    //    活跃的值变多（riscv xxh3 digest_mid_sized_128：不调度栈写 15，旧的"depth 超过拍数就比 depth"42，不比 depth 25）；
    // 3. 原次序靠后的（保持源次序）。
    // 终结符是所有 op 的后继，第一个排。定义贴着使用放，活跃区间短（kern::ops::sext_zext 环里 16 个累加器加扩展值，
    // 原来自顶向下按到块末的路径把扩展全提前，同时活 37 个、溢出）
    // biasPhysReg（同 LLVM GenericScheduler，挑选的第一项）：拷进物理寄存器的（调用实参、返回值）自底向上先排、贴着调用 / 返回；
    // 从物理寄存器拷出的（入口形参、调用结果）后排、靠块顶 / 紧跟调用。物理寄存器的活跃区间因此最短，分配器少为它们让路
    let phys = |v: ValueId| t.reg_of(ssa.value(v).ty()).is_some_and(|(_, n)| n.is_some());
    let bias: Vec<i8> = ops
        .iter()
        .map(|&o| match roles.copy_src(ssa, o) {
            Some(_) if ssa.op(o).results().first().is_some_and(|&d| phys(d)) => 1,
            Some(src) if phys(src) => -1,
            _ => 0,
        })
        .collect();
    let mut done = vec![false; n];
    let mut at_cycle = vec![0u32; n];
    let mut picked: Vec<usize> = Vec::with_capacity(n);
    let mut cycle = 0u32;
    // 已排部分的延迟（LLVM getScheduledLatency 自底向上：已排 op 的 height 最大值与拍数取大）
    let mut sched_latency = 0u32;
    let mut in_cycle = 0u32;
    let mut last_load: Option<usize> = None;
    while picked.len() < n {
        let ready: Vec<usize> = (0..n).filter(|&i| !done[i] && succs[i].iter().all(|&(s, _)| done[s])).collect();
        let earliest = |i: usize| if model.out_of_order { 0 } else { succs[i].iter().map(|&(s, l)| at_cycle[s] + l).max().unwrap_or(0) };
        let now: Vec<usize> = ready.iter().copied().filter(|&i| earliest(i) <= cycle).collect();
        if now.is_empty() || in_cycle >= model.width {
            let next = ready.iter().map(|&i| earliest(i)).min().unwrap_or(cycle + 1);
            cycle = if now.is_empty() { next.max(cycle + 1) } else { cycle + 1 };
            in_cycle = 0;
            continue;
        }
        let any_over = (0..2).any(|c| over(&count, c));
        // LLVM GenericScheduler 的 ReduceLatency 策略（shouldReduceLatency，自底向上）：已排的拍数超过关键路径，或者剩下的
        // 最长路径（可排的 depth 最大值）加已排的拍数超过关键路径时，才按延迟挑；否则延迟不是瓶颈，只看压力与原次序
        let rem_latency = ready.iter().map(|&i| depth[i]).max().unwrap_or(0);
        let reduce_latency = !model.out_of_order && (cycle > critical || (cycle > 0 && rem_latency + cycle > critical));
        let excess = |i: usize| -> i64 {
            let d = delta(&live, i);
            (0..2).filter(|&c| over(&count, c)).map(|c| d[c]).sum()
        };
        if any_over && now.iter().all(|&i| excess(i) > 0) && ready.iter().any(|&i| excess(i) <= 0) {
            cycle += 1;
            in_cycle = 0;
            continue;
        }
        let partner = if cluster {
            last_load.and_then(|l| near[l].as_ref()).and_then(|(sz, [_, before, after])| {
                now.iter().copied().find(|&i| excess(i) <= 0 && near[i].as_ref().is_some_and(|(s2, [here, ..])| s2 == sz && (here.same(before) || here.same(after))))
            })
        } else {
            None
        };
        let pick = partner.unwrap_or_else(|| {
            *now.iter()
                .max_by_key(|&&i| (bias[i], if any_over { -excess(i) } else { 0 }, -if reduce_latency { i64::from(height[i].max(sched_latency.max(cycle))) } else { 0 }, if reduce_latency { depth[i] } else { 0 }, i))
                .expect("非空")
        });
        if cluster {
            if near[pick].is_some() {
                last_load = Some(pick);
            } else if mem.get(pick).is_none_or(|m| m.as_ref().is_none_or(|a| !a.is_empty())) {
                last_load = None;
            }
        }
        let d = delta(&live, pick);
        for c in 0..2 {
            count[c] = (count[c] as i64 + d[c]).max(0) as usize;
        }
        for &v in ssa.op(ops[pick]).results() {
            live.remove(&v);
        }
        for &v in ssa.op(ops[pick]).operands() {
            if class.contains_key(&v) {
                live.insert(v);
            }
        }
        done[pick] = true;
        at_cycle[pick] = cycle;
        sched_latency = sched_latency.max(height[pick]);
        picked.push(pick);
        in_cycle += 1;
    }
    picked.reverse();
    let order: Vec<OpId> = picked.into_iter().map(|i| ops[i]).collect();
    Ok(order)
}

/// `op` 所在的、属于 `index` 的块顶层 op（嵌套的取祖先）；都不是时返回 `op`
fn top_in(ssa: &SsaCfg<'_>, op: OpId, index: &IdMap<OpId, usize>) -> OpId {
    if index.contains_key(&op) {
        return op;
    }
    ssa.op(op).ancestors().find(|a| index.contains_key(a)).unwrap_or(op)
}

#[cfg(test)]
mod tests {
    use mlircontext::{Context, OpId};
    use mlirformat::{dialect, Dialects};

    use super::*;
    use super::super::Aarch64Sched;
    use crate::{PassCx, PassManager};

    /// 汇编 `asm` 建成函数 `@f` 的体（先用后定义的寄存器成为入口块参数），跑 aarch64 的调度（Aarch64Sched，经 sched::run），再打印回汇编
    fn run(asm: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Func));
        ds.add(mlirformat::dialects::aarch64::Aarch64::default());
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, "module {\n  func.func private @f()\n}\n", &crate::test_exec()).unwrap();
        let tops: alloc::vec::Vec<OpId> = ssa.block(ssa.top()).ops().collect();
        let f = tops.iter().flat_map(|&t| ssa.op(t).preorder().collect::<alloc::vec::Vec<_>>()).find(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).unwrap();
        let region = ssa.op(f).region(0);
        ds.parse_asm("aarch64", &ctx, &mut ssa, region, asm).unwrap();
        PassManager::new().add(Aarch64Sched::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print_asm(&ctx, &ssa, region).unwrap()
    }

    /// 取数有延迟：后面与它无关的取数提到用它结果的 add 之前（自顶向下按延迟排）
    #[test]
    fn hoists_independent_load_over_dependent_use() {
        let out = run("ldr x0, [x1]\nadd x2, x0, #1\nldr x3, [x4]\nret\n");
        let at = |s: &str| out.find(s).unwrap_or_else(|| panic!("{s} 不在\n{out}"));
        assert!(at("ldr x3") < at("add x2"), "{out}");
        assert!(at("ldr x0") < at("add x2"), "{out}");
    }

    /// 数据依赖不被打乱：用结果的在定义之后，跳转（屏障）留在最后
    #[test]
    fn keeps_dependences_and_terminator() {
        let out = run("ldr x0, [x1]\nadd x2, x0, #1\nadd x3, x2, #2\nret\n");
        let at = |s: &str| out.find(s).unwrap_or_else(|| panic!("{s} 不在\n{out}"));
        assert!(at("ldr x0") < at("add x2") && at("add x2") < at("add x3") && at("add x3") < at("ret"), "{out}");
    }
}
