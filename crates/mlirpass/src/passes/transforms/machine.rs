//! 机器层（寄存器分配前后）共用的改写：拷贝传播、删多余的读写栈槽。op 的角色见 [`Roles`]，栈槽上的读写见分析层的
//! [`Accesses`]。


use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, IdMap, OpId, RegionId, Ty, ValueId};
use crate::analysis::{overlaps, Accesses, Cells, Kept, LiveBytes, Slot, SlotIds, SlotValues, Slots, SpAddrs};
use crate::behaviors::{same_kind, Roles};
use crate::PassRewriter;
use unoalloc::RegClass;
use mlircontext::StaticSingleAssignment;
use mlirformat::{AccessKind, AccessSize, Const};

/// 分配后的块内复制传播（同 LLVM `MachineCopyPropagation`）：拷贝 `b ← a` 之后、`a` 与 `b` 的寄存器都没被改写前，
/// `plain` 认可的 op（operand 寄存器可任意换）读 `b` 的改读 `a`；拷贝没人用了就删。调用之后全部作废
/// （调用者保存的寄存器被破坏）。`reg`：值的物理寄存器；编号为 `sp` 的寄存器（sp / 零寄存器）不碰
pub(super) fn copy_prop(
    rw: &mut PassRewriter<'_, '_>,
    region: RegionId,
    roles: Roles<'_>,
    reg: impl Fn(Ty) -> Option<(RegClass, u8)>,
    plain: impl Fn(&StaticSingleAssignment<'_>, OpId) -> bool,
    sp: u8,
    saved: impl Fn((RegClass, u8)) -> bool,
) {
    let ctx = rw.ctx();
    let phys = |ssa: &StaticSingleAssignment<'_>, v: ValueId| reg(ssa.value(v).ty());
    let blocks = rw.ssa().region(region).blocks().to_vec();
    let mut copies: Vec<OpId> = Vec::new();
    for b in blocks {
        // 生效中的拷贝：（目标寄存器的值，源值）
        let mut live: Vec<(ValueId, ValueId)> = Vec::new();
        let ops: Vec<OpId> = rw.ssa().block(b).ops().collect();
        for o in ops {
            if plain(rw.ssa(), o) {
                let tied = roles.tied(rw.ssa(), o);
                let operands = rw.ssa().op(o).operands().to_vec();
                for (i, x) in operands.into_iter().enumerate() {
                    if Some(i) == tied {
                        continue;
                    }
                    if let Some(&(_, src)) = live.iter().find(|(dst, _)| *dst == x) {
                        rw.set_operand(o, i, src);
                    }
                }
            }
            if roles.is_call(rw.ssa(), o) {
                live.clear();
                continue;
            }
            // 本 op 写的寄存器：以它为源或目标的拷贝作废
            let defs: Vec<(RegClass, u8)> = rw.ssa().op(o).results().iter().filter_map(|&r| phys(rw.ssa(), r)).collect();
            live.retain(|&(dst, src)| {
                let (d, s) = (phys(rw.ssa(), dst), phys(rw.ssa(), src));
                !defs.iter().any(|r| Some(*r) == d || Some(*r) == s)
            });
            if let Some(src) = roles.copy_src(rw.ssa(), o) {
                let dst = rw.ssa().op(o).results()[0];
                let (Some(d), Some(s)) = (phys(rw.ssa(), dst), phys(rw.ssa(), src)) else { continue };
                // 两端须是同一种寄存器（同宽）：aarch64 的 w / x 是同一个寄存器编号，但 w 的拷贝清高 32 位，把源当 x 读就错了
                if d.0 == s.0 && d.1 != sp && s.1 != sp && d != s && same_kind(ctx, rw.ssa().value(dst).ty(), rw.ssa().value(src).ty()) {
                    live.push((dst, src));
                    copies.push(o);
                }
            }
        }
    }
    // 分配后的值可以不经 SSA 使用、经物理寄存器流到汇合块（汇合块读的是另一个前驱里同一寄存器的名字），
    // 所以没人用的拷贝还要目标寄存器在块末已死才删
    for o in copies {
        if rw.ssa().op(o).exists() && !rw.ssa().value(rw.ssa().op(o).results()[0]).has_uses() && phys(rw.ssa(), rw.ssa().op(o).results()[0]).is_some_and(|d| dead_at_end(rw.ssa(), roles, o, d, &phys, &saved)) {
            rw.erase(o);
        }
    }
    // 后向：`s = op ..; d ← s`，`s` 只给这次拷贝用、两者之间 `d` 的寄存器没被读写、没有调用时，让 op 直接写 `d` 的寄存器，
    // 删掉拷贝（同 LLVM `MachineCopyPropagation` 的后向传播）；传播后两端同一个寄存器的拷贝也删掉
    for b in rw.ssa().region(region).blocks().to_vec() {
        let ops: Vec<OpId> = rw.ssa().block(b).ops().collect();
        for (i, &c) in ops.iter().enumerate() {
            if !rw.ssa().op(c).exists() {
                continue;
            }
            let Some(src) = roles.copy_src(rw.ssa(), c) else { continue };
            let dst = rw.ssa().op(c).results()[0];
            let (Some(d), Some(s)) = (phys(rw.ssa(), dst), phys(rw.ssa(), src)) else { continue };
            if d.0 != s.0 || d.1 == sp || s.1 == sp || !same_kind(ctx, rw.ssa().value(dst).ty(), rw.ssa().value(src).ty()) {
                continue;
            }
            if d == s {
                rw.replace_all_uses(dst, src);
                rw.erase(c);
                continue;
            }
            let Some(o) = rw.ssa().value(src).defining_op() else { continue };
            let Some(j) = ops[..i].iter().position(|&x| x == o) else { continue };
            // `s` 的寄存器也可能经汇合块流出去（同上），改写 op 的目标前要它在拷贝之后到块末已死
            if rw.ssa().value(src).uses().len() != 1 || rw.ssa().op(o).results().len() != 1 || !plain(rw.ssa(), o) || roles.tied(rw.ssa(), o).is_some() || !dead_at_end(rw.ssa(), roles, c, s, &phys, &saved) {
                continue;
            }
            let touches = |x: OpId| {
                roles.is_call(rw.ssa(), x)
                    || rw.ssa().op(x).operands().iter().chain(rw.ssa().op(x).results()).any(|&v| phys(rw.ssa(), v) == Some(d))
            };
            if ops[j + 1..i].iter().any(|&x| rw.ssa().op(x).exists() && touches(x)) {
                continue;
            }
            let ty = rw.ssa().value(dst).ty();
            rw.set_type(src, ty);
            rw.replace_all_uses(dst, src);
            rw.erase(c);
        }
    }
}

/// 物理寄存器 `r` 在 op `at` 之后已死：块里之后有 op 重写它，或块以返回结束（没有后继）；块末还没重写时沿后继往下看，
/// 每条路径上都先被重写（结果落在 `r`；块参数落在 `r` 是读入值、算活）、遇到返回、或遇到会破坏 `r` 的调用（`saved(r)` 为假：调用者保存的寄存器），
/// 之前没有 op 读 `r`，才算死（同 LLVM 按寄存器活跃性删死拷贝：epsilon_closure 入口 `add x30, x6, #0` / `add x1, x7, #0`
/// 拷完就溢出，存栈改读源寄存器后，目标寄存器下一次写在后继块里，块内看不到，每次调用白搬两条，cg-r21 共 7.4M）。
/// `at` 所在块里之后的读都是 SSA 使用，由调用方另看
fn dead_at_end(
    ssa: &StaticSingleAssignment<'_>,
    roles: Roles<'_>,
    at: OpId,
    r: (RegClass, u8),
    phys: &impl Fn(&StaticSingleAssignment<'_>, ValueId) -> Option<(RegClass, u8)>,
    saved: &impl Fn((RegClass, u8)) -> bool,
) -> bool {
    let mut next = ssa.op(at).next();
    let mut last = at;
    while let Some(x) = next {
        // 被重写，或被（不保存它的）调用破坏：regex search 调用前 `add x18, x8, #0`，x18 没人读就被 bl 破坏（cg-r21 2.1M）
        if ssa.op(x).results().iter().any(|&v| phys(ssa, v) == Some(r)) || (roles.is_call(ssa, x) && !saved(r)) {
            return true;
        }
        last = x;
        next = ssa.op(x).next();
    }
    if roles.is_ret(ssa, last) && !roles.jumps_away(ssa, last) {
        return true;
    }
    // 没有后继又不是返回的终结符（尾调用、陷入）：不知道谁读，算活（同块内版本）
    if ssa.op(last).successors().is_empty() {
        return false;
    }
    let mut seen: Vec<BlockId> = Vec::new();
    let mut work: Vec<BlockId> = ssa.op(last).successors().to_vec();
    'blocks: while let Some(b) = work.pop() {
        if seen.contains(&b) {
            continue;
        }
        seen.push(b);
        // 块参数落在 `r`：分配后块参数不经 SSA 实参、就是从前驱的同一个寄存器带进来的，是读不是写（第二十三轮 crate 单测：
        // landing pad 里 `add x19, x0` 拷完跳去清理块，清理块的块参数在 x19、之后 `_Unwind_Resume(x19)`，当成重写删了拷贝，
        // 展开拿到坏的异常对象）
        if ssa.block(b).args().iter().any(|&v| phys(ssa, v) == Some(r)) {
            return false;
        }
        let mut end = None;
        for x in ssa.block(b).ops() {
            if ssa.op(x).operands().iter().any(|&v| phys(ssa, v) == Some(r)) {
                return false;
            }
            if ssa.op(x).results().iter().any(|&v| phys(ssa, v) == Some(r)) {
                continue 'blocks;
            }
            // 调用可以就是终结符（invoke：正常后继与 landing pad），先记下再看是否破坏 `r`
            end = Some(x);
            if roles.is_call(ssa, x) && !saved(r) {
                continue 'blocks;
            }
        }
        let Some(t) = end else { return false };
        if roles.is_ret(ssa, t) && !roles.jumps_away(ssa, t) {
            continue;
        }
        if ssa.op(t).successors().is_empty() {
            return false;
        }
        work.extend(ssa.op(t).successors().iter().copied());
    }
    true
}

/// 分配建帧时挂在函数 op 上的可丢弃属性：[出参区的字节数（帧底起）, 保存区的起点]，以序言之后的 sp 为基址，见 [`dead_slot_stores`]
pub(super) const OUTGOING_ARGS: &str = "outgoing_args";

/// 删掉 [`OUTGOING_ARGS`]：看栈槽的几步都跑完之后
pub(super) fn drop_outgoing_args(rw: &mut PassRewriter<'_, '_>, region: RegionId) {
    if let Some(f) = rw.ssa().region(region).parent() {
        rw.edit_op(f, |o, ctx| o.remove_attr(ctx.sym(OUTGOING_ARGS)));
    }
}

/// 分配器挂在函数上的 [`OUTGOING_ARGS`]：（出参区的字节数，保存区的起点）
fn outgoing_args(ssa: &StaticSingleAssignment<'_>, region: RegionId) -> Option<(i64, i64)> {
    let ctx = ssa.ctx();
    let f = ssa.region(region).parent()?;
    match Const::ints_of(ctx, ssa.op(f).data().attr(ssa.ctx(), OUTGOING_ARGS)?)?[..] {
        [a, b] => Some((a, b)),
        _ => None,
    }
}

/// 分配后删掉多余的写栈槽：写进去的值正是这个槽此刻一定装着的（典型的是寄存器分配在拆分处把刚读出来的值原样存回）。
/// 前向必然数据流：读 `[sp, #k]` 之后槽 k 装着结果，写之后装着写的值、与它重叠的作废；调用、访存不明的 op 全部作废
/// （被调函数可以改写栈上传给它的实参区）；块入口取各前驱的交。只看以 `is_sp` 为真的值为基址的定长读写：
/// 溢出槽的地址从不外泄，别的指针写不到它
///
/// `narrow`：寄存器类型只写低几个字节、其余位清零时（该字节数，寄存器全宽字节数）：aarch64 的 `b` / `h` / `s` / `d` 为
/// （1 / 2 / 4 / 8，16），`w` 为（4，8）；`q` 与 `x` 为 `None`。一个槽的写全是全宽写窄值（溢出一律写满槽，见 `Isa::spill`）时，
/// 槽的高位一定是 0：窄着读出来的值按全宽存回也是原样（循环里读回 `ldr d` / `ldr w`、回边上存回 `str q` / `str x`）
pub(super) fn redundant_slot_stores(
    rw: &mut PassRewriter<'_, '_>,
    region: RegionId,
    roles: Roles<'_>,
    accesses: &Accesses,
    narrow: impl Fn(Ty) -> Option<(u64, u64)>,
) {
    /// 一条 op 对栈槽做什么；槽用编号
    enum Step {
        /// 哪个槽装着什么都不知道了
        Forget,
        /// 只有溢出槽还作数
        ForgetObjects,
        /// 读槽：结果就是槽里的值；窄着读高位为 0 的槽时也就是那个全宽的槽
        Read(usize, ValueId, Option<usize>),
        /// 写槽；写的是哪个值认不出时为 `None`
        Write(OpId, usize, Option<ValueId>),
    }
    let ssa = rw.ssa();
    let blocks = ssa.region(region).blocks().to_vec();
    let addrs = SpAddrs::new(ssa, roles, accesses, outgoing_args(ssa, region));
    // 下面要反复走，认一条 op 的访存比走一步贵得多：先认一遍
    type Found = (OpId, Option<(Slot, bool)>);
    let found: Vec<Vec<Found>> = blocks
        .iter()
        .map(|&b| {
            let ops = ssa.block(b).ops().map(|o| (o, if roles.is_call(ssa, o) { None } else { addrs.access(ssa, o) }));
            ops.filter(|&(o, k)| k.is_some() || roles.is_call(ssa, o) || addrs.after_write(o) != Kept::All).collect()
        })
        .collect();
    let known = || found.iter().flatten().filter_map(|&(o, k)| Some((o, k?)));
    if !known().any(|(_, (_, read))| !read) {
        return;
    }
    let slots = SlotIds::new(known().map(|(_, (k, _))| k));
    // 高位一定是 0 的槽：所有与它重叠的写都正好是这个槽的全宽写窄值
    let (mut wide, mut other) = (vec![false; slots.len()], vec![false; slots.len()]);
    for (o, (k, read)) in known() {
        if !read {
            let zeroes = roles.stored_value(ssa, o).is_some_and(|v| narrow(ssa.value(v).ty()).is_some_and(|(n, full)| n < full && k.2 == full));
            (if zeroes { &mut wide } else { &mut other })[slots.of(&k)] = true;
        }
    }
    let zero_upper = |i: usize| wide[i] && !slots.overlapping(i).iter().any(|&j| other[j] || (j != i && wide[j]));
    let steps: Vec<Vec<Step>> = found
        .iter()
        .map(|ops| {
            let step = |&(o, k): &Found| match k {
                Some((k, true)) => {
                    let (i, r) = (slots.of(&k), ssa.op(o).results()[0]);
                    // 读出的寄存器（其余位清零）也就是整个槽
                    let whole = narrow(ssa.value(r).ty()).filter(|&(n, full)| n == k.2 && n < full);
                    let whole = whole.and_then(|(_, full)| slots.overlapping(i).iter().copied().find(|&j| slots.slot(j) == (k.0, k.1, full) && zero_upper(j)));
                    Step::Read(i, r, whole)
                }
                Some((k, false)) => Step::Write(o, slots.of(&k), roles.stored_value(ssa, o)),
                None if !roles.is_call(ssa, o) && addrs.after_write(o) == Kept::Spills => Step::ForgetObjects,
                None => Step::Forget,
            };
            ops.iter().map(step).collect()
        })
        .collect();
    // 一个块从入口状态走到出口；`dead` 收集多余的写
    let walk = |steps: &[Step], st: &mut SlotValues, dead: &mut Vec<OpId>| {
        for s in steps {
            match *s {
                Step::Forget => st.clear(),
                Step::ForgetObjects => st.retain(|i| addrs.is_spill(&slots.slot(i))),
                Step::Read(i, r, whole) => {
                    st.forget(slots.overlapping(i));
                    st.set(i, r);
                    whole.into_iter().for_each(|j| st.set(j, r));
                }
                Step::Write(o, i, Some(v)) if st.get(i) == Some(v) => dead.push(o),
                Step::Write(_, i, v) => {
                    st.forget(slots.overlapping(i));
                    v.into_iter().for_each(|v| st.set(i, v));
                }
            }
        }
    };
    let index: IdMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
    let preds: Vec<Vec<usize>> = blocks.iter().map(|&b| ssa.block(b).preds().iter().filter_map(|u| ssa.op(u.op).parent_block().and_then(|p| index.get(&p).copied())).collect()).collect();
    // 各块出口的（槽，值），按槽排；`None` 为还没算
    type Out = Option<Vec<(usize, ValueId)>>;
    // 入口状态：各前驱出口的交；还没算的前驱当全集（先按已算的走，下一轮再收紧），一个都没算为 `None`
    let entry = |out: &[Out], i: usize| -> Out {
        if i == 0 || preds[i].is_empty() {
            return Some(Vec::new());
        }
        let mut known = preds[i].iter().filter_map(|&p| out[p].as_ref());
        let mut st = known.next()?.clone();
        for o in known {
            let mut rest = o.iter().peekable();
            st.retain(|e| {
                while rest.next_if(|x| x.0 < e.0).is_some() {}
                rest.peek() == Some(&e)
            });
        }
        Some(st)
    };
    let mut out: Vec<Out> = vec![None; blocks.len()];
    let mut st = SlotValues::new(slots.len());
    // 块要重算的：有前驱的出口变了
    let mut stale = vec![true; blocks.len()];
    let succs: Vec<Vec<usize>> = {
        let mut s = vec![Vec::new(); blocks.len()];
        preds.iter().enumerate().for_each(|(i, ps)| ps.iter().for_each(|&p| s[p].push(i)));
        s
    };
    let mut converged = false;
    for _ in 0..64 {
        let mut changed = false;
        for i in 0..blocks.len() {
            if !stale[i] {
                continue;
            }
            let Some(at) = entry(&out, i) else { continue };
            stale[i] = false;
            // 全忘掉之后与入口无关
            let from = steps[i].iter().rposition(|s| matches!(s, Step::Forget));
            if from.is_some() && out[i].is_some() {
                continue;
            }
            st.load(if from.is_some() { &[] } else { &at });
            walk(&steps[i][from.unwrap_or(0)..], &mut st, &mut Vec::new());
            let now = st.take();
            if out[i].as_ref() != Some(&now) {
                out[i] = Some(now);
                succs[i].iter().for_each(|&s| stale[s] = true);
                changed = true;
            }
        }
        if !changed {
            converged = true;
            break;
        }
    }
    // 不动点之后按各块入口状态收集多余的写（没收敛就什么也不删）
    if !converged || out.iter().any(Option::is_none) {
        return;
    }
    let mut dead = Vec::new();
    for (i, steps) in steps.iter().enumerate() {
        if steps.iter().any(|s| matches!(s, Step::Write(..))) {
            st.load(&entry(&out, i).unwrap_or_default());
            walk(steps, &mut st, &mut dead);
            st.clear();
        }
    }
    rw.erase_ops(&dead);
}

/// 分配后删掉多余的读栈槽：读 `[sp, #k]` 进寄存器 `r` 时，`r` 此刻一定还装着槽 k 的内容（之前从槽 k 读进 `r`，或把 `r` 存进
/// 槽 k，之后 `r` 没被改写、槽没被写、没有调用），这条读删掉，用处改用之前那个值（同 LLVM 不会生成这种重装；寄存器分配
/// 拆段时两段各自从同一个槽重装同一个寄存器：regex search `ldr x22, [sp, #0x38]; add x17, x22, x28; b.eq;
/// ldr x22, [sp, #0x38]`，cg-r23 每条 2.15M）。只沿本块与唯一前驱链往下传，之前那个值一定支配这里。
/// 只看以 `is_sp` 为真的值为基址的定长读写；读写宽度与寄存器种类须一致
pub(super) fn redundant_slot_loads(
    rw: &mut PassRewriter<'_, '_>,
    region: RegionId,
    roles: Roles<'_>,
    accesses: &Accesses,
    phys: impl Fn(Ty) -> Option<(RegClass, u8)>,
    scratch: &[(RegClass, u8)],
    plain: impl Fn(&StaticSingleAssignment<'_>, OpId) -> bool,
    saved: impl Fn((RegClass, u8)) -> bool,
) {
    let ssa = rw.ssa();
    let ctx = rw.ctx();
    let physv = |ssa: &StaticSingleAssignment<'_>, v: ValueId| phys(ssa.value(v).ty());
    let blocks = ssa.region(region).blocks().to_vec();
    let addrs = SpAddrs::new(ssa, roles, accesses, outgoing_args(ssa, region));
    // 各块出口状态：（槽，此刻装着槽内容、寄存器还没被改写的值）
    let mut out: Vec<(BlockId, Slots)> = Vec::new();
    let mut dead: Vec<(OpId, ValueId)> = Vec::new();
    // 读出的值改用另一个寄存器里的同一个值：（读，那个值）
    let mut forward: Vec<(OpId, ValueId)> = Vec::new();
    // 要删的读的结果 → 顶替它的值：它再被存进别的槽时，槽里记顶替的那个（记它自己的话，后面的读会换成已经删掉的值）
    let mut instead: IdMap<ValueId, ValueId> = IdMap::default();
    for (i, &b) in blocks.iter().enumerate() {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        let preds: Vec<BlockId> = ssa.block(b).preds().iter().filter_map(|u| ssa.op(u.op).parent_block()).collect();
        let mut st: Slots = match preds[..] {
            [p] if i > 0 => out.iter().find(|(x, _)| *x == p).map(|(_, s)| s.clone()).unwrap_or_default(),
            _ => Vec::new(),
        };
        for o in ssa.block(b).ops() {
            if roles.is_call(ssa, o) {
                st.clear();
                continue;
            }
            match addrs.access(ssa, o) {
                Some((k, true)) => {
                    let r = ssa.op(o).results()[0];
                    let rt = ssa.value(r).ty();
                    // 只读基址一个 operand 的（x86 8 / 16 位读并入旧值、带变址的不算）
                    if ssa.op(o).operands().len() == 1
                        && let Some(&(_, v)) = st.iter().find(|&&(x, v)| x == k && phys(ssa.value(v).ty()) == phys(rt) && phys(rt).is_some() && ssa.value(v).ty() == rt) {
                        dead.push((o, v));
                        instead.insert(r, v);
                        continue;
                    }
                    // 槽里的值此刻还在另一个同种寄存器里：读出的值只在本块、之后被 operand 寄存器可任意换的 op 用（不是绑定的那个），
                    // 到最后一次用之前那个寄存器没被改写、中间没有调用，读出的寄存器在最后一次用之后已死时，用处改读那个寄存器、删掉这条读
                    // （regex epsilon_closure 调 memcpy 前 `str x16, [sp, #0x78]; ldr x24, [sp, #0x78]; add x2, x24, #0`，cg-r26 3.96M）
                    if ssa.op(o).operands().len() == 1
                        && let Some(at) = ops.iter().position(|&x| x == o)
                        && let Some(&(_, v)) = st.iter().find(|&&(x, v)| {
                            x == k && same_kind(ctx, ssa.value(v).ty(), rt) && physv(ssa, v).zip(phys(rt)).is_some_and(|(a, c)| a.0 == c.0 && a != c)
                        })
                    {
                        let uses: Vec<OpId> = ssa.value(r).uses().iter().map(|u| u.op).collect();
                        let pos: Vec<Option<usize>> = uses.iter().map(|&u| ops.iter().position(|&x| x == u)).collect();
                        let ok_uses = !uses.is_empty()
                            && pos.iter().all(|p| p.is_some_and(|j| j > at))
                            && uses.iter().all(|&u| plain(ssa, u) && roles.tied(ssa, u).is_none_or(|t| ssa.op(u).operands().get(t) != Some(&r)));
                        if ok_uses {
                            let last = pos.iter().flatten().copied().max().unwrap_or(at);
                            let vr = physv(ssa, v);
                            let clobbered = ops[at + 1..last].iter().any(|&x| roles.is_call(ssa, x) || ssa.op(x).results().iter().any(|&w| physv(ssa, w) == vr));
                            if !clobbered && phys(rt).is_some_and(|rr| dead_at_end(ssa, roles, ops[last], rr, &physv, &saved)) {
                                forward.push((o, v));
                                instead.insert(r, v);
                                continue;
                            }
                        }
                    }
                    st.retain(|(x, _)| !overlaps(x, &k));
                    st.push((k, r));
                }
                Some((k, false)) => {
                    st.retain(|(x, _)| !overlaps(x, &k));
                    if let Some(v) = roles.stored_value(ssa, o)
                        && phys(ssa.value(v).ty()).is_some()
                    {
                        st.push((k, instead.get(&v).copied().unwrap_or(v)));
                    }
                }
                None => match addrs.after_write(o) {
                    Kept::All => {}
                    Kept::Spills => st.retain(|(k, _)| addrs.is_spill(k)),
                    Kept::None => st.clear(),
                },
            }
            // 本 op 写的寄存器：装在里面的值作废
            let defs: Vec<(RegClass, u8)> = ssa.op(o).results().iter().filter_map(|&r| phys(ssa.value(r).ty())).collect();
            let keep = |v: ValueId| ssa.op(o).results().contains(&v) && addrs.access(ssa, o).is_some_and(|(_, rd)| rd);
            st.retain(|&(_, v)| keep(v) || !phys(ssa.value(v).ty()).is_some_and(|r| defs.contains(&r)));
        }
        // 终结符可能暗改的寄存器（aarch64 跳转表展开用 x16 / x17，不在结果里）：不往后继传
        st.retain(|&(_, v)| !phys(ssa.value(v).ty()).is_some_and(|r| scratch.contains(&r)));
        out.push((b, st));
    }
    dead.extend(forward);
    for &(o, v) in &dead {
        let r = rw.ssa().op(o).results()[0];
        rw.replace_all_uses(r, v);
    }
    rw.erase_ops(&dead.into_iter().map(|(o, _)| o).collect::<Vec<_>>());
}

/// 一条 op 对栈槽做什么
enum SlotUse {
    /// 可能读到任何一个槽
    ReadAll,
    Read((ValueId, i64, i64)),
    Write(OpId, (ValueId, i64, i64)),
}

/// 分配后删掉死的写栈槽：写进槽的值在任何路径上都不会再被读
/// （下一次读之前槽已被整个改写，或走到返回）。寄存器分配复用溢出槽时，一个值溢出进去、却在寄存器里用完了，
/// 这条写就白做了（sha512 的展开轮里 253 条写溢出槽有 130 条这样）。
/// 后向活跃性：块出口活跃 = 各后继入口之并；读 `[sp, #k]` 使这段字节活跃，写把它覆盖的活跃段作废，写的时候与任何活跃段都不重叠
/// 则是死写。调用（被调者可读栈上实参区）、访存不明的 op、没有后继又不是返回的终结符（`brk`、尾调用）处一切都活跃；
/// 返回处什么都不活跃。只看以 `is_sp` 为真的值为基址的定长读写：溢出槽的地址从不外泄，别的指针读不到它
pub(super) fn dead_slot_stores(rw: &mut PassRewriter<'_, '_>, region: RegionId, roles: Roles<'_>, accesses: &Accesses) {
    let ssa = rw.ssa();
    // 访存用到的 sp 只能有一个值（同一处内存经两个 sp 值、不同偏移访问时按值比对不上），一个都没有就没有栈槽。
    // 终结符不算（x86 的 `ret` 读尾声 `lea rsp, [rsp + n]` 之后那个 sp 上的返回地址；走查里终结符本来就单独处理：
    // 返回处什么都不活跃）。原来它让 x86 上这一步整个放弃，div32_const 入口把常数存进槽的死写都留着
    let [sp] = accesses.bases[..] else { return };
    // 分配器记下的栈上出参区：调用只读这一段；没有记录时调用照旧算"一切都活跃"
    // （出参区的字节数，保存区的起点）：调用 / 陷入读这两段
    let outgoing = outgoing_args(ssa, region);
    // 调用 / 陷入之后活跃的：出参区与保存区（保存区往上到帧顶，取一个足够大的上界）
    let call_reads = || -> Vec<(ValueId, i64, i64)> {
        let (n, save) = outgoing.unwrap_or((0, 0));
        let mut v = alloc::vec![(sp, save, i64::MAX / 4)];
        if n > 0 {
            v.push((sp, 0, n));
        }
        v
    };
    // `None` 为一切都活跃
    type Live = Option<LiveBytes>;
    let blocks = ssa.region(region).blocks().to_vec();
    let index: IdMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
    let succs: Vec<Vec<usize>> = blocks.iter().map(|&b| ssa.block(b).ops().last().map(|t| ssa.op(t).successors().iter().filter_map(|s| index.get(s).copied()).collect()).unwrap_or_default()).collect();
    // 由 sp 算出的值只当读写的基址用（帧指针 `add x29, sp, #n` 之后只经 `[x29, #-k]` 访存）不算外泄；再被别的 op 用到
    // （帧对象地址算出来当实参传走）才算，那时经别的基址的读也可能读到帧对象
    let addrs = SpAddrs::new(ssa, roles, accesses, outgoing);
    let leaks = addrs.leaks;
    let slot_of = |ssa: &StaticSingleAssignment<'_>, o: OpId| -> Option<((ValueId, i64, i64), bool)> {
        let ((base, off, n), read) = addrs.access(ssa, o)?;
        // 地址外泄了的（帧对象）：写不当死写删
        let escaped = accesses.get(o)?.iter().any(|a| a.addr.is_some_and(|p| addrs.escaped.contains(&p)));
        (read || !escaped).then_some(((base, off, off + n as i64), read))
    };
    // 调用读栈上出参区（调用前写、给被调者读）；栈地址外泄或不知道出参区时一切都活跃
    // 外泄的只能是帧对象的地址（溢出槽的地址从不外泄），帧对象在保存区之上、已含在 call_reads 里，所以有记录时
    // 不必再看 leaks
    let frame = |out: &mut Vec<SlotUse>| match outgoing {
        Some(_) => out.extend(call_reads().into_iter().map(SlotUse::Read)),
        None => out.push(SlotUse::ReadAll),
    };
    // 每块里与栈槽有关的读写，按程序序：下面要反复走，认一条 op 的访存比走一步贵得多
    let uses: Vec<Vec<SlotUse>> = blocks
        .iter()
        .map(|&b| {
            let mut out = Vec::new();
            let last = ssa.block(b).last_op();
            for o in ssa.block(b).ops() {
                if roles.is_call(ssa, o) {
                    frame(&mut out);
                    continue;
                }
                // 终结符：出口状态由 exit_of 按它给出（返回什么都不活跃；陷入、尾调用只读出参区与保存区）；跳转不读写内存
                // 块的最后一条就是终结符（不看 trait：aarch64 的 `brk` 没带终结符 trait，原来被当成没有访存事实的 op、打成一切都活跃，
                // quicksort 82 块里 77 块入口全活，入口常量的三条死写因此删不掉）
                if last == Some(o) {
                    continue;
                }
                match slot_of(ssa, o) {
                    Some((k, true)) => out.push(SlotUse::Read(k)),
                    Some((k, false)) => out.push(SlotUse::Write(o, k)),
                    None => match accesses.get(o) {
                        None => out.push(SlotUse::ReadAll),
                        Some(acc) => {
                            // 成对读写（`ldp` / `stp`）等多段的：以 sp 为基址的定长读各段都活跃，写的不删也不作废（保守）；
                            // 读别处不影响栈槽；其余读（基址不明、不定长）一切都活跃
                            for a in acc {
                                if a.kind == AccessKind::Write {
                                    continue;
                                }
                                let based = a.addr.and_then(|p| addrs.slot(p, a.offset));
                                match (a.addr, based, &a.size) {
                                    // 由 sp 算出、认不出偏移的地址：可能读到任何一个槽
                                    (Some(p), None, _) if addrs.vague.contains(&p) => out.push(SlotUse::ReadAll),
                                    // 经别的指针读：栈地址外泄时可能读到帧对象（有记录时它们在 call_reads 那一段里），否则读不到栈槽
                                    (Some(_), None, _) => {
                                        if leaks {
                                            frame(&mut out);
                                        }
                                    }
                                    (Some(_), Some((p, off)), AccessSize::Fixed(Some(n))) if !a.ordered => out.push(SlotUse::Read((p, off, off + *n as i64))),
                                    // 变址、不定长地读帧对象：帧对象都在 call_reads 那一段里
                                    (Some(p), Some(_), _) if !a.ordered && addrs.in_object(p) => out.extend(call_reads().into_iter().map(SlotUse::Read)),
                                    _ => out.push(SlotUse::ReadAll),
                                }
                            }
                        }
                    },
                }
            }
            out
        })
        .collect();
    // 没有写栈槽的（没溢出的小函数都是）没有可删的
    if !uses.iter().flatten().any(|u| matches!(u, SlotUse::Write(..))) {
        return;
    }
    // 槽都以 `sp` 为基址，只看字节段
    let spans = uses.iter().flatten().filter_map(|u| match u {
        SlotUse::ReadAll => None,
        SlotUse::Read(k) | SlotUse::Write(_, k) => Some((k.1, k.2)),
    });
    let left: Vec<(i64, i64)> = outgoing.map(|_| call_reads().into_iter().map(|k| (k.1, k.2)).collect()).unwrap_or_default();
    let cells = Cells::new(spans.chain(left.iter().copied()));
    let of = |k: (ValueId, i64, i64)| cells.of((k.1, k.2));
    // 一个块从出口走到入口；`dead` 收集死写
    let walk = |i: usize, live: Live, dead: &mut Vec<OpId>| -> Live {
        let mut live = live?;
        // 一切都活跃的读之前（更靠入口处）没有死写
        for u in uses[i].iter().rev() {
            match *u {
                SlotUse::ReadAll => return None,
                SlotUse::Read(k) => live.add(of(k)),
                SlotUse::Write(o, k) if !live.overlaps(of(k)) => dead.push(o),
                SlotUse::Write(_, k) => live.kill(of(k)),
            }
        }
        Some(live)
    };
    // 块出口状态：后继入口之并；没有后继的块按终结符给
    let exit_of = |ssa: &StaticSingleAssignment<'_>, i: usize, ins: &[Option<Live>]| -> Option<Live> {
        let b = blocks[i];
        if succs[i].is_empty() {
            let t = ssa.block(b).ops().last();
            // 返回：什么都不活跃。陷入（`brk`，越界 panic 的路径）、尾调用：陷入之后没人读栈槽；尾调用之前帧已拆（只在没有
            // 栈上实参时做），至多读出参区——栈地址没外泄、知道出参区时只把它当活（原来一律"一切都活跃"，任何能走到 panic
            // 的路径都让入口的死写活着，quicksort 入口常量的三条溢出存储因此删不掉）
            if t.is_some_and(|t| roles.is_ret(ssa, t) && !roles.jumps_away(ssa, t)) {
                return Some(Some(cells.none()));
            }
            return Some(outgoing.map(|_| {
                let mut live = cells.none();
                left.iter().for_each(|&x| live.add(cells.of(x)));
                live
            }));
        }
        let mut out = cells.none();
        for &s in &succs[i] {
            match &ins[s] {
                // 后继还没算：当什么都不活跃（乐观起点，迭代到不动点）
                None => {}
                Some(None) => return Some(None),
                Some(Some(l)) => out.join(l),
            }
        }
        Some(Some(out))
    };
    let mut ins: Vec<Option<Live>> = vec![None; blocks.len()];
    let mut converged = false;
    for _ in 0..64 {
        let mut changed = false;
        for i in (0..blocks.len()).rev() {
            let Some(exit) = exit_of(ssa, i, &ins) else { continue };
            let mut scratch = Vec::new();
            let st = walk(i, exit, &mut scratch);
            if ins[i].as_ref() != Some(&st) {
                ins[i] = Some(st);
                changed = true;
            }
        }
        if !changed {
            converged = true;
            break;
        }
    }
    if !converged || ins.iter().any(Option::is_none) {
        return;
    }
    let mut dead = Vec::new();
    for i in 0..blocks.len() {
        if let Some(exit) = exit_of(ssa, i, &ins) {
            let _ = walk(i, exit, &mut dead);
        }
    }
    rw.erase_ops(&dead);
}

#[cfg(all(test, feature = "dialect-aarch64"))]
mod tests {
    use mlircontext::StaticSingleAssignment;
    use mlircontext::{Context, OpId};
    use mlirformat::{dialect, Dialects};

    
    use crate::passes::transforms::Aarch64PostRa;
    use crate::{Behaviors, PassManager};

    /// 汇编 `asm` 建成函数 `@f` 的体（先用后定义的寄存器成为入口块参数），跑 aarch64-post-ra，再打印回汇编
    fn run(asm: &str) -> String {
        run_with(asm, None)
    }

    /// 同 [`run`]；`outgoing`：分配器记的（出参区字节数，保存区起点）
    fn run_with(asm: &str, outgoing: Option<[i64; 2]>) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Func));
        ds.add(mlirformat::dialects::aarch64::Aarch64::default());
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), "module {\n  func.func private @f()\n}\n").unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let tops: alloc::vec::Vec<OpId> = ssa.block(ssa.cfg().top()).ops().collect();
        let f = tops.iter().flat_map(|&t| ssa.op(t).preorder().collect::<alloc::vec::Vec<_>>()).find(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).unwrap();
        let region = ssa.op(f).regions()[0];
        ds.parse_asm("aarch64", &ctx, &mut ssa, region, asm).unwrap();
        if let Some(v) = outgoing {
            let a = crate::consts::CtxBuild::dense_array(&ctx, 64, &v);
            ssa.op_mut(f).edit(|o, ctx| o.set_attr(ctx.sym(super::OUTGOING_ARGS), a));
        }
        PassManager::new().add(Aarch64PostRa::new()).run(&crate::test_exec(), &ds, &Behaviors::upstream(&ds), &mut ssa).unwrap();
        ds.print_asm(&ctx, &ssa, region).unwrap()
    }

    /// 同一个值连着两次写进同一个栈槽：第二次多余，删掉（redundant_slot_stores）。之后读一次槽，免得被当死写删掉
    #[test]
    fn drops_repeated_slot_store() {
        let out = run("str x0, [sp, #16]\nstr x0, [sp, #16]\nldr x3, [sp, #16]\nret\n");
        assert_eq!(out.matches("str ").count(), 1, "{out}");
    }

    /// 写进同一个栈槽的是不同的值、每次写后都读：两次都留
    #[test]
    fn keeps_store_of_different_value() {
        let out = run("str x0, [sp, #16]\nldr x3, [sp, #16]\nstr x2, [sp, #16]\nldr x4, [sp, #16]\nret\n");
        assert_eq!(out.matches("str ").count(), 2, "{out}");
    }

    /// 写进栈槽后任何路径都不再读（下一次写整个覆盖它，或走到返回）：死写，删掉（dead_slot_stores，750c0ae2f 转默认）
    #[test]
    fn drops_dead_slot_stores() {
        let out = run("str x0, [sp, #16]\nstr x2, [sp, #16]\nldr x4, [sp, #16]\nstr x5, [sp, #24]\nret\n");
        assert_eq!(out.matches("str ").count(), 1, "{out}");
        assert!(out.contains("x2"), "{out}");
    }

    /// 远处的槽（32 位读放不下偏移）要两条 `add` 才算出地址：经它读的槽写不能删（j8 JIT 两千多个局部变量的函数曾因此算错）
    #[test]
    fn keeps_store_read_through_add_chain() {
        let out = run_with("str x0, [sp, #16392]\nadd x14, sp, #4, lsl #12\nadd x14, x14, #8\nldr w3, [x14]\nadd x0, x3, #1\nret\n", Some([0, 32768]));
        assert_eq!(out.matches("str ").count(), 1, "{out}");
    }

    /// 同样的两条 `add`，读的是另一个槽：照样删
    #[test]
    fn drops_store_beside_add_chain_read() {
        let out = run_with("str x0, [sp, #16400]\nstr x1, [sp, #16392]\nadd x14, sp, #4, lsl #12\nadd x14, x14, #8\nldr w3, [x14]\nadd x0, x3, #1\nret\n", Some([0, 32768]));
        assert_eq!(out.matches("str ").count(), 1, "{out}");
        assert!(out.contains("str x1"), "{out}");
    }

    /// sp 加寄存器，认不出是哪个槽：经它读时哪个槽的写都不能删
    #[test]
    fn keeps_stores_when_sp_address_is_unknown() {
        let out = run_with("str x0, [sp, #16]\nadd x14, sp, x9\nldr x3, [x14]\nadd x0, x3, #1\nret\n", Some([0, 32768]));
        assert_eq!(out.matches("str ").count(), 1, "{out}");
    }

    /// 经算出来的地址改写了槽：之后从 sp 读这个槽不能沿用旧值，再写旧值也不是多余的
    #[test]
    fn write_through_add_chain_invalidates_slot() {
        let out = run("str x0, [sp, #16]\nadd x14, sp, #8\nadd x14, x14, #8\nstr x1, [x14]\nldr x0, [sp, #16]\nstr x0, [sp, #24]\nldr x2, [sp, #24]\nret\n");
        assert!(out.contains("str x1, [sp, #24]"), "{out}");
    }

    /// 帧对象的地址外泄之后，经别的指针的写可能改到它：之后从 sp 读要重新读；溢出槽（保存区之下）不受影响
    #[test]
    fn foreign_write_invalidates_only_frame_objects() {
        let f = |off: u32| {
            let asm = alloc::format!("add x9, sp, #64\nstr x9, [x5]\nstr x0, [sp, #{off}]\nstr x1, [x6]\nldr x0, [sp, #{off}]\nadd x0, x0, #1\nret\n");
            run_with(&asm, Some([0, 48]))
        };
        let (object, spill) = (f(64), f(16));
        assert!(object.contains("ldr x0, [sp, #64]"), "{object}");
        assert!(!spill.contains("ldr"), "{spill}");
    }
}
