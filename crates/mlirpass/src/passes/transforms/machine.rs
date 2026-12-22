//! 机器指令事实表（机器层各 pass 共用）：机器方言 op 的"角色"——拷贝、读改写绑定、调用、返回、落空、条件跳转取反、
//! 相对 sp 的偏移、可重做的常量、加常量。由具体 op 结构体实现 [`MachineOp`]，各目标把自己的 op 登记进 [`Roles`]；
//! 寄存器分配、调度与分配前后的机器层 pass 都查这一张表。op 定义只声明事实，分析与改写在各 pass 里。

use alloc::boxed::Box;
use alloc::collections::BTreeSet;

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, Context, IdMap, Op, OpId, RegionId, Type, ValueId};
use unoalloc::RegClass;
use mlirformat::{AccessKind, AccessSize, Dialects, Entry, OpRef, SsaCfg, Table, Typed};

/// op 在寄存器分配里的角色：由具体 op 结构体实现，登记进 [`Roles`]
pub(super) trait MachineOp<'a>: Op<'a> {
    /// 寄存器拷贝的源
    fn copy_src(&self) -> Option<ValueId> {
        None
    }
    /// 第 0 个结果与第几个 operand 必须同一个寄存器（读改写，如 aarch64 `movk`）
    fn tied(&self) -> Option<usize> {
        None
    }
    /// 所有必须同一个寄存器的（结果下标, operand 下标）：默认就是 [`MachineOp::tied`] 的第 0 个结果；多个结果里有
    /// 读改写的（如 aarch64 后变址取数回写的基址是第 1 个结果）覆写这个
    fn tied_defs(&self) -> Vec<(usize, usize)> {
        self.tied().map(|o| vec![(0, o)]).unwrap_or_default()
    }
    fn is_call(&self) -> bool {
        false
    }
    /// 返回：有返回地址寄存器时第 [`ra_operand`](Self::ra_operand) 个 operand 是返回地址
    fn is_ret(&self) -> bool {
        false
    }
    /// 返回地址是第几个 operand
    fn ra_operand(&self) -> usize {
        0
    }
    /// 是返回，但跳去别的函数（保证的尾调用）：还读实参寄存器，前面的调用不能和它合成尾调用
    fn jumps_away(&self) -> bool {
        false
    }
    /// 落空的后继（必须紧跟在本块之后）
    fn fall(&self) -> Option<usize> {
        None
    }
    /// 条件跳转：条件取反、跳转目标与落空目标对调后的同一条指令；不是条件跳转为 `None`
    fn inverted(&self) -> Option<Self>
    where
        Self: Sized,
    {
        None
    }
    /// 用到 `sp`（值 `sp`）的访存 / 加法相对 `sp` 的常量偏移；不认识为 `None`
    fn sp_offset(&self, _ssa: &SsaCfg<'_>, _sp: ValueId) -> Option<i64> {
        None
    }
    /// 只装常量、可以在用处重做（rematerialize）：没有 operand，或 operand 也是这样的、且只给它用
    fn remat(&self) -> bool {
        false
    }
    /// 结果 = 唯一的寄存器 operand 加一个常量（`add` / `sub` 立即数），没有别的作用：以帧指针为 operand 时
    /// 是栈上地址，可以在用处重做（见 寄存器分配的 `remat_frame_addrs`）
    fn adds_const(&self) -> bool {
        false
    }
    /// 各 operand 的寄存器可任意换（编码里随便填：没有固定寄存器、寄存器对之类的要求），分配后的复制传播只改这类 op
    fn plain_operands(&self) -> bool {
        false
    }
    /// 存数：存进内存的值（地址、大小见访存事实）
    fn stored_value(&self) -> Option<ValueId> {
        None
    }
}

/// [`Roles`] 的表项：知道具体类型
pub(super) trait Role {
    fn copy_src(&self, op: OpRef<&SsaCfg<'_>>) -> Option<ValueId>;
    fn tied_defs(&self, op: OpRef<&SsaCfg<'_>>) -> Vec<(usize, usize)>;
    fn is_call(&self, op: OpRef<&SsaCfg<'_>>) -> bool;
    fn is_ret(&self, op: OpRef<&SsaCfg<'_>>) -> bool;
    fn ra_operand(&self, op: OpRef<&SsaCfg<'_>>) -> usize;
    fn jumps_away(&self, op: OpRef<&SsaCfg<'_>>) -> bool;
    fn fall(&self, op: OpRef<&SsaCfg<'_>>) -> Option<usize>;
    fn invert(&self, ssa: &mut SsaCfg<'_>, op: OpId) -> bool;
    fn sp_offset(&self, ssa: &SsaCfg<'_>, op: OpId, sp: ValueId) -> Option<i64>;
    fn remat(&self, op: OpRef<&SsaCfg<'_>>) -> bool;
    fn adds_const(&self, op: OpRef<&SsaCfg<'_>>) -> bool;
    fn plain_operands(&self, op: OpRef<&SsaCfg<'_>>) -> bool;
    fn stored_value(&self, op: OpRef<&SsaCfg<'_>>) -> Option<ValueId>;
}

impl<T: for<'a> MachineOp<'a>> Role for Typed<T> {
    fn copy_src(&self, op: OpRef<&SsaCfg<'_>>) -> Option<ValueId> {
        op.get::<T>()?.copy_src()
    }

    fn tied_defs(&self, op: OpRef<&SsaCfg<'_>>) -> Vec<(usize, usize)> {
        op.get::<T>().map(|t| t.tied_defs()).unwrap_or_default()
    }

    fn is_call(&self, op: OpRef<&SsaCfg<'_>>) -> bool {
        op.get::<T>().is_some_and(|t| t.is_call())
    }

    fn is_ret(&self, op: OpRef<&SsaCfg<'_>>) -> bool {
        op.get::<T>().is_some_and(|t| t.is_ret())
    }

    fn ra_operand(&self, op: OpRef<&SsaCfg<'_>>) -> usize {
        op.get::<T>().map_or(0, |t| t.ra_operand())
    }

    fn jumps_away(&self, op: OpRef<&SsaCfg<'_>>) -> bool {
        op.get::<T>().is_some_and(|t| t.jumps_away())
    }

    fn fall(&self, op: OpRef<&SsaCfg<'_>>) -> Option<usize> {
        op.get::<T>()?.fall()
    }

    fn invert(&self, ssa: &mut SsaCfg<'_>, op: OpId) -> bool {
        let Some(t) = ssa.op(op).get::<T>().and_then(|t| t.inverted()) else { return false };
        ssa.op_mut(op).update(&t).is_ok()
    }

    fn sp_offset(&self, ssa: &SsaCfg<'_>, op: OpId, sp: ValueId) -> Option<i64> {
        ssa.op(op).get::<T>()?.sp_offset(ssa, sp)
    }

    fn remat(&self, op: OpRef<&SsaCfg<'_>>) -> bool {
        op.get::<T>().is_some_and(|t| t.remat())
    }

    fn adds_const(&self, op: OpRef<&SsaCfg<'_>>) -> bool {
        op.get::<T>().is_some_and(|t| t.adds_const())
    }

    fn plain_operands(&self, op: OpRef<&SsaCfg<'_>>) -> bool {
        op.get::<T>().is_some_and(|t| t.plain_operands())
    }

    fn stored_value(&self, op: OpRef<&SsaCfg<'_>>) -> Option<ValueId> {
        op.get::<T>()?.stored_value()
    }
}

impl<T: for<'a> MachineOp<'a> + 'static> Entry<T> for dyn Role {
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

/// op 角色表：完整 op 名 → 实现；没登记的 op 是普通指令
#[derive(Default)]
pub(super) struct Roles {
    table: Table<dyn Role>,
}

impl Roles {
    /// 登记 op `T`
    pub(super) fn add<T: for<'a> MachineOp<'a> + 'static>(&mut self) -> &mut Self {
        self.table.add::<T>();
        self
    }

    pub(super) fn copy_src(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<ValueId> {
        self.table.handler(ssa, op)?.copy_src(ssa.op(op))
    }

    /// 第 0 个结果 tied 到的 operand（[`Roles::tied_defs`] 里结果下标为 0 的那对）
    pub(super) fn tied(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<usize> {
        self.tied_defs(ssa, op).into_iter().find(|&(r, _)| r == 0).map(|(_, o)| o)
    }

    /// （结果下标, operand 下标）必须同一个寄存器的各对，见 [`MachineOp::tied_defs`]
    pub(super) fn tied_defs(&self, ssa: &SsaCfg<'_>, op: OpId) -> Vec<(usize, usize)> {
        self.table.handler(ssa, op).map(|h| h.tied_defs(ssa.op(op))).unwrap_or_default()
    }

    pub(super) fn is_call(&self, ssa: &SsaCfg<'_>, op: OpId) -> bool {
        self.table.handler(ssa, op).is_some_and(|h| h.is_call(ssa.op(op)))
    }

    pub(super) fn is_ret(&self, ssa: &SsaCfg<'_>, op: OpId) -> bool {
        self.table.handler(ssa, op).is_some_and(|h| h.is_ret(ssa.op(op)))
    }

    /// 返回 `op` 的返回地址是第几个 operand
    pub(super) fn ra_operand(&self, ssa: &SsaCfg<'_>, op: OpId) -> usize {
        self.table.handler(ssa, op).map_or(0, |h| h.ra_operand(ssa.op(op)))
    }

    /// 见 [`MachineOp::jumps_away`]
    pub(super) fn jumps_away(&self, ssa: &SsaCfg<'_>, op: OpId) -> bool {
        self.table.handler(ssa, op).is_some_and(|h| h.jumps_away(ssa.op(op)))
    }

    pub(super) fn fall(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<usize> {
        self.table.handler(ssa, op)?.fall(ssa.op(op))
    }

    /// 条件跳转取反、两个目标对调（见 [`MachineOp::inverted`]）；不是条件跳转时什么也不做、为 `false`
    pub(super) fn invert(&self, ssa: &mut SsaCfg<'_>, op: OpId) -> bool {
        match self.table.handler(ssa, op) {
            Some(h) => h.invert(ssa, op),
            None => false,
        }
    }

    pub(super) fn sp_offset(&self, ssa: &SsaCfg<'_>, op: OpId, sp: ValueId) -> Option<i64> {
        self.table.handler(ssa, op)?.sp_offset(ssa, op, sp)
    }

    /// 存数 `op` 存进内存的值（见 [`MachineOp::stored_value`]）
    pub(super) fn stored_value(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<ValueId> {
        self.table.handler(ssa, op)?.stored_value(ssa.op(op))
    }

    /// `op` 的 operand 寄存器可任意换（见 [`MachineOp::plain_operands`]）
    pub(super) fn plain_operands(&self, ssa: &SsaCfg<'_>, op: OpId) -> bool {
        self.table.handler(ssa, op).is_some_and(|h| h.plain_operands(ssa.op(op)))
    }

    pub(super) fn adds_const(&self, ssa: &SsaCfg<'_>, op: OpId) -> bool {
        self.table.handler(ssa, op).is_some_and(|h| h.adds_const(ssa.op(op)))
    }

    /// `op` 只装常量：它自己可重做，operand 都由可重做、只给它用的 op 定义
    pub(super) fn remat(&self, ssa: &SsaCfg<'_>, op: OpId) -> bool {
        if !self.table.handler(ssa, op).is_some_and(|h| h.remat(ssa.op(op))) || ssa.op(op).results().len() != 1 {
            return false;
        }
        ssa.op(op).operands().iter().all(|&v| {
            let value = ssa.value(v);
            value.uses().len() == 1 && value.defining_op().is_some_and(|d| self.remat(ssa, d))
        })
    }
}

/// 值的类型是定死的寄存器：条件标志（aarch64 `nzcv`、x86 `eflags`）或带编号的物理寄存器。这样的值只在写它之后、
/// 下一个写同一寄存器的 op 之前有效，不是普通的 SSA 值：定义它的 op 不能合并（CSE）也不能挪动（LICM）
pub(crate) fn fixed_register(t: &Type<'_>) -> bool {
    #[cfg(feature = "dialect-aarch64")]
    {
        use mlirformat::dialects::aarch64::{Fpr, Gpr, Nzcv};
        if Nzcv::try_from(t).is_ok() || Gpr::try_from(t).is_ok_and(|g| g.num.is_some()) || Fpr::try_from(t).is_ok_and(|f| f.num.is_some()) {
            return true;
        }
    }
    #[cfg(feature = "dialect-x86")]
    {
        use mlirformat::dialects::x86::{Eflags, Gpr};
        if Eflags::try_from(t).is_ok() || Gpr::try_from(t).is_ok_and(|g| g.num.is_some()) {
            return true;
        }
    }
    #[cfg(feature = "dialect-riscv")]
    {
        use mlirformat::dialects::riscv::{Fpr, Gpr};
        if Gpr::try_from(t).is_ok_and(|g| g.num.is_some()) || Fpr::try_from(t).is_ok_and(|f| f.num.is_some()) {
            return true;
        }
    }
    false
}

/// 分配后的块内复制传播（同 LLVM `MachineCopyPropagation`）：拷贝 `b ← a` 之后、`a` 与 `b` 的寄存器都没被改写前，
/// `plain` 认可的 op（operand 寄存器可任意换）读 `b` 的改读 `a`；拷贝没人用了就删。调用之后全部作废
/// （调用者保存的寄存器被破坏）。`reg`：值的物理寄存器；编号为 `sp` 的寄存器（sp / 零寄存器）不碰
pub(super) fn copy_prop(
    ssa: &mut SsaCfg<'_>,
    region: RegionId,
    roles: &Roles,
    reg: impl Fn(&Type<'_>) -> Option<(RegClass, u8)>,
    plain: impl Fn(&SsaCfg<'_>, OpId) -> bool,
    sp: u8,
    saved: impl Fn((RegClass, u8)) -> bool,
) {
    let phys = |ssa: &SsaCfg<'_>, v: ValueId| reg(ssa.value(v).ty());
    let blocks = ssa.region(region).blocks().to_vec();
    let mut copies: Vec<OpId> = Vec::new();
    for b in blocks {
        // 生效中的拷贝：（目标寄存器的值，源值）
        let mut live: Vec<(ValueId, ValueId)> = Vec::new();
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for o in ops {
            if plain(ssa, o) {
                let tied = roles.tied(ssa, o);
                let operands = ssa.op(o).operands().to_vec();
                for (i, x) in operands.into_iter().enumerate() {
                    if Some(i) == tied {
                        continue;
                    }
                    if let Some(&(_, src)) = live.iter().find(|(dst, _)| *dst == x) {
                        ssa.op_mut(o).set_operand(i, src);
                    }
                }
            }
            if roles.is_call(ssa, o) {
                live.clear();
                continue;
            }
            // 本 op 写的寄存器：以它为源或目标的拷贝作废
            let defs: Vec<(RegClass, u8)> = ssa.op(o).results().iter().filter_map(|&r| phys(ssa, r)).collect();
            live.retain(|&(dst, src)| {
                let (d, s) = (phys(ssa, dst), phys(ssa, src));
                !defs.iter().any(|r| Some(*r) == d || Some(*r) == s)
            });
            if let Some(src) = roles.copy_src(ssa, o) {
                let dst = ssa.op(o).result(0);
                let (Some(d), Some(s)) = (phys(ssa, dst), phys(ssa, src)) else { continue };
                // 两端须是同一种寄存器（同宽）：aarch64 的 w / x 是同一个寄存器编号，但 w 的拷贝清高 32 位，把源当 x 读就错了
                if d.0 == s.0 && d.1 != sp && s.1 != sp && d != s && same_kind(ssa.value(dst).ty(), ssa.value(src).ty()) {
                    live.push((dst, src));
                    copies.push(o);
                }
            }
        }
    }
    // 分配后的值可以不经 SSA 使用、经物理寄存器流到汇合块（汇合块读的是另一个前驱里同一寄存器的名字），
    // 所以没人用的拷贝还要目标寄存器在块末已死才删
    for o in copies {
        if ssa.op(o).exists() && !ssa.value(ssa.op(o).result(0)).has_uses() && phys(ssa, ssa.op(o).result(0)).is_some_and(|d| dead_at_end(ssa, roles, o, d, &phys, &saved)) {
            ssa.op_mut(o).erase();
        }
    }
    // 后向：`s = op ..; d ← s`，`s` 只给这次拷贝用、两者之间 `d` 的寄存器没被读写、没有调用时，让 op 直接写 `d` 的寄存器，
    // 删掉拷贝（同 LLVM `MachineCopyPropagation` 的后向传播）；传播后两端同一个寄存器的拷贝也删掉
    for b in ssa.region(region).blocks().to_vec() {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for (i, &c) in ops.iter().enumerate() {
            if !ssa.op(c).exists() {
                continue;
            }
            let Some(src) = roles.copy_src(ssa, c) else { continue };
            let dst = ssa.op(c).result(0);
            let (Some(d), Some(s)) = (phys(ssa, dst), phys(ssa, src)) else { continue };
            if d.0 != s.0 || d.1 == sp || s.1 == sp || !same_kind(ssa.value(dst).ty(), ssa.value(src).ty()) {
                continue;
            }
            if d == s {
                ssa.value_mut(dst).replace_all_uses(src);
                ssa.op_mut(c).erase();
                continue;
            }
            let Some(o) = ssa.value(src).defining_op() else { continue };
            let Some(j) = ops[..i].iter().position(|&x| x == o) else { continue };
            // `s` 的寄存器也可能经汇合块流出去（同上），改写 op 的目标前要它在拷贝之后到块末已死
            if ssa.value(src).uses().len() != 1 || ssa.op(o).results().len() != 1 || !plain(ssa, o) || roles.tied(ssa, o).is_some() || !dead_at_end(ssa, roles, c, s, &phys, &saved) {
                continue;
            }
            let touches = |x: OpId| {
                roles.is_call(ssa, x)
                    || ssa.op(x).operands().iter().chain(ssa.op(x).results()).any(|&v| phys(ssa, v) == Some(d))
            };
            if ops[j + 1..i].iter().any(|&x| ssa.op(x).exists() && touches(x)) {
                continue;
            }
            let ty = ssa.value(dst).ty_id();
            ssa.value_mut(src).set_ty(ty);
            ssa.value_mut(dst).replace_all_uses(src);
            ssa.op_mut(c).erase();
        }
    }
}

/// 物理寄存器 `r` 在 op `at` 之后已死：块里之后有 op 重写它，或块以返回结束（没有后继）；块末还没重写时沿后继往下看，
/// 每条路径上都先被重写（结果落在 `r`；块参数落在 `r` 是读入值、算活）、遇到返回、或遇到会破坏 `r` 的调用（`saved(r)` 为假：调用者保存的寄存器），
/// 之前没有 op 读 `r`，才算死（同 LLVM 按寄存器活跃性删死拷贝：epsilon_closure 入口 `add x30, x6, #0` / `add x1, x7, #0`
/// 拷完就溢出，存栈改读源寄存器后，目标寄存器下一次写在后继块里，块内看不到，每次调用白搬两条，cg-r21 共 7.4M）。
/// `at` 所在块里之后的读都是 SSA 使用，由调用方另看
fn dead_at_end(
    ssa: &SsaCfg<'_>,
    roles: &Roles,
    at: OpId,
    r: (RegClass, u8),
    phys: &impl Fn(&SsaCfg<'_>, ValueId) -> Option<(RegClass, u8)>,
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

/// 两个寄存器类型是同一种（同宽，只差编号）：扩展类型比名字（`aarch64.x` / `aarch64.w`），其它比整个类型
pub(super) fn same_kind(a: &Type<'_>, b: &Type<'_>) -> bool {
    match (a, b) {
        (Type::Extended(x), Type::Extended(y)) => x.name == y.name,
        _ => a == b,
    }
}

/// 由 sp 算出来的地址（分配之后）：偏移大的栈槽用一条或几条 `add` 先算出地址再访存（aarch64 `add x14, sp, #0x4000; add x14, x14, #8;
/// ldr w0, [x14]`），判断读写哪个槽时要沿这条链认出 sp 加多少
struct SpAddrs {
    /// 一定等于 sp 的某个值加常量的：值 → （那个 sp，偏移）
    known: IdMap<ValueId, (ValueId, i64)>,
    /// `known` 里除了当访存基址、再加常量之外还有别的用处的（当实参传走、当数据写走）
    escaped: BTreeSet<ValueId>,
    /// 由 sp 算出、但认不出偏移，且可能指着溢出槽的：经它的读写可能碰到任何槽
    vague: BTreeSet<ValueId>,
    /// 栈上的地址外泄：经别的指针可能读写到帧对象
    leaks: bool,
    /// 保存区的起点（帧对象在它之上，溢出槽在它之下）；没有记录、或 sp 不止一个值时为 `None`
    save: Option<i64>,
}

impl SpAddrs {
    /// `sps`：当访存基址用的 sp 值（按值认：aarch64 的 x<31> 也是零寄存器）；`outgoing`：[`outgoing_args`]
    fn new(ssa: &SsaCfg<'_>, roles: &Roles, dialects: &Dialects, ctx: &Context, sps: &[ValueId], outgoing: Option<(i64, i64)>, is_sp: &impl Fn(&Type<'_>) -> bool) -> Self {
        let save = outgoing.map(|(_, s)| s).filter(|_| sps.len() == 1);
        let mut a = Self { known: IdMap::default(), escaped: BTreeSet::new(), vague: BTreeSet::new(), leaks: false, save };
        // 待看的值与它的（sp，偏移）；偏移认不出为 `None`
        let mut work: Vec<(ValueId, Option<(ValueId, i64)>)> = sps.iter().map(|&sp| (sp, Some((sp, 0)))).collect();
        while let Some((v, at)) = work.pop() {
            let root = sps.contains(&v);
            for o in ssa.value(v).uses().iter().map(|u| u.op).collect::<Vec<_>>() {
                let op = ssa.op(o);
                // 访存都带具体地址的 op 才算访存；地址不特定的（调用的 `ReadsAny` / `WritesAny`）拿到栈地址就是外泄
                if let Some(acc) = dialects.mem_access(ctx, ssa, o).filter(|acc| !acc.is_empty() && acc.iter().all(|x| x.addr.is_some())) {
                    // 只作一个 operand、且是地址；`str x0, [x22]` 把栈地址当数据写出去是外泄
                    if !root && !(op.operands().iter().filter(|&&x| x == v).count() == 1 && acc.iter().any(|x| x.addr == Some(v))) {
                        a.leaks = true;
                        a.escaped.insert(v);
                    }
                    continue;
                }
                if !root && (op.results().is_empty() || roles.is_call(ssa, o)) {
                    a.leaks = true;
                    a.escaped.insert(v);
                    continue;
                }
                for &r in op.results() {
                    if is_sp(ssa.value(r).ty()) || a.known.contains_key(&r) || a.vague.contains(&r) {
                        continue;
                    }
                    let k = if op.results().len() == 1 { roles.sp_offset(ssa, o, v) } else { None };
                    if let (Some((sp, c)), Some(k)) = (at, k) {
                        a.known.insert(r, (sp, c + k));
                        work.push((r, Some((sp, c + k))));
                        continue;
                    }
                    a.leaks = true;
                    a.escaped.insert(v);
                    // 帧对象的地址加变址仍在帧对象里，碰不到溢出槽
                    let object = !root && at.zip(save).is_some_and(|((_, c), s)| c >= s);
                    if !object {
                        a.vague.insert(r);
                        work.push((r, None));
                    }
                }
            }
        }
        a
    }

    /// 访存 `[base + off]` 换成按 sp 算的（sp，偏移）；不是或认不出时为 `None`
    fn slot(&self, ssa: &SsaCfg<'_>, base: ValueId, off: i64, is_sp: &impl Fn(&Type<'_>) -> bool) -> Option<(ValueId, i64)> {
        if is_sp(ssa.value(base).ty()) {
            return Some((base, off));
        }
        self.known.get(&base).map(|&(sp, c)| (sp, c + off))
    }

    /// `base` 是帧对象里的地址（在保存区之上）：经它的变址、不定长访存碰不到溢出槽
    fn in_object(&self, base: ValueId) -> bool {
        self.known.get(&base).zip(self.save).is_some_and(|(&(_, c), s)| c >= s)
    }

    /// 走过一条不是"定长写一个槽"的 op 之后，`st` 里记的哪些槽还作数
    fn after_write(&self, ssa: &SsaCfg<'_>, acc: Option<&[mlirformat::Access]>, st: &mut Slots, is_sp: &impl Fn(&Type<'_>) -> bool) {
        // 访存不明的全部作废
        let Some(acc) = acc else { return st.clear() };
        for a in acc.iter().filter(|a| a.kind == AccessKind::Write) {
            // 地址不特定的写（调用、`dc zva` 的 `WritesAny`）、认不出偏移的 sp 派生地址可能落在任何槽上
            let Some(p) = a.addr.filter(|p| !self.vague.contains(p)) else { return st.clear() };
            if self.in_object(p) || (self.leaks && self.slot(ssa, p, 0, is_sp).is_none()) {
                // 只可能写到帧对象（帧对象也直接用 `[sp, #k]` 访问，见选指令的 `address`）：溢出槽照旧作数
                st.retain(|&((_, off, n), _)| self.save.is_some_and(|s| off + n as i64 <= s));
            } else if self.slot(ssa, p, 0, is_sp).is_some() {
                return st.clear();
            }
        }
    }
}

/// 各块里当访存基址用的 sp 值（终结符不算）
fn sp_bases(ssa: &SsaCfg<'_>, blocks: &[BlockId], dialects: &Dialects, ctx: &Context, is_sp: &impl Fn(&Type<'_>) -> bool) -> Vec<ValueId> {
    let mut bases: Vec<ValueId> = Vec::new();
    for &b in blocks {
        for o in ssa.block(b).ops() {
            if ctx.has_trait(ssa.op(o).data(), mlircontext::Traits::IS_TERMINATOR) {
                continue;
            }
            for a in dialects.mem_access(ctx, ssa, o).unwrap_or_default() {
                if let Some(p) = a.addr
                    && is_sp(ssa.value(p).ty())
                    && !bases.contains(&p)
                {
                    bases.push(p);
                }
            }
        }
    }
    bases
}

/// 分配器挂在函数上的 [`OUTGOING_ARGS`]：（出参区的字节数，保存区的起点）
fn outgoing_args(ssa: &SsaCfg<'_>, region: RegionId) -> Option<(i64, i64)> {
    let f = ssa.region(region).parent()?;
    match ssa.op(f).data().attr(ssa.interners(), OUTGOING_ARGS)?.ints()?[..] {
        [a, b] => Some((a, b)),
        _ => None,
    }
}

/// 删掉 [`OUTGOING_ARGS`]：看栈槽的几步都跑完之后
pub(super) fn drop_outgoing_args(ssa: &mut SsaCfg<'_>, region: RegionId) {
    if let Some(f) = ssa.region(region).parent() {
        ssa.op_mut(f).edit_attrs(|o, itn| o.remove_attr(itn, OUTGOING_ARGS));
    }
}

/// 栈槽（以 `sp` 为基址的固定偏移）里一定装着的值：（基址，偏移，字节数）→ 值
type Slots = Vec<((ValueId, i64, u64), ValueId)>;

/// 分配后删掉多余的写栈槽：写进去的值正是这个槽此刻一定装着的（典型的是寄存器分配在拆分处把刚读出来的值原样存回）。
/// 前向必然数据流：读 `[sp, #k]` 之后槽 k 装着结果，写之后装着写的值、与它重叠的作废；调用、访存不明的 op 全部作废
/// （被调函数可以改写栈上传给它的实参区）；块入口取各前驱的交。只看以 `is_sp` 为真的值为基址的定长读写：
/// 溢出槽的地址从不外泄，别的指针写不到它
///
/// `narrow`：寄存器类型只写低几个字节、其余位清零时（该字节数，寄存器全宽字节数）：aarch64 的 `b` / `h` / `s` / `d` 为
/// （1 / 2 / 4 / 8，16），`w` 为（4，8）；`q` 与 `x` 为 `None`。一个槽的写全是全宽写窄值（溢出一律写满槽，见 `Isa::spill`）时，
/// 槽的高位一定是 0：窄着读出来的值按全宽存回也是原样（循环里读回 `ldr d` / `ldr w`、回边上存回 `str q` / `str x`）
pub(super) fn redundant_slot_stores(
    ssa: &mut SsaCfg<'_>,
    region: RegionId,
    roles: &Roles,
    dialects: &Dialects,
    ctx: &Context,
    is_sp: impl Fn(&Type<'_>) -> bool,
    narrow: impl Fn(&Type<'_>) -> Option<(u64, u64)>,
) {
    let same_entry = |x: &((ValueId, i64, u64), ValueId), y: &((ValueId, i64, u64), ValueId)| x == y;
    let blocks = ssa.region(region).blocks().to_vec();
    let index: IdMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
    let preds: Vec<Vec<usize>> = blocks.iter().map(|&b| ssa.block(b).preds().iter().filter_map(|u| ssa.op(u.op).parent_block().and_then(|p| index.get(&p).copied())).collect()).collect();
    let addrs = SpAddrs::new(ssa, roles, dialects, ctx, &sp_bases(ssa, &blocks, dialects, ctx, &is_sp), outgoing_args(ssa, region), &is_sp);
    // 一条读写栈槽：（基址，偏移，字节数，读？）
    let slot_of = |ssa: &SsaCfg<'_>, o: OpId| -> Option<((ValueId, i64, u64), bool)> {
        let acc = dialects.mem_access(ctx, ssa, o)?;
        let [a] = acc.as_slice() else { return None };
        let (Some(base), AccessSize::Fixed(Some(n))) = (a.addr, &a.size) else { return None };
        if a.ordered {
            return None;
        }
        let (base, off) = addrs.slot(ssa, base, a.offset, &is_sp)?;
        match a.kind {
            AccessKind::Read if ssa.op(o).results().len() == 1 => Some(((base, off, *n), true)),
            AccessKind::Write => Some(((base, off, *n), false)),
            _ => None,
        }
    };
    let overlaps = |x: &(ValueId, i64, u64), y: &(ValueId, i64, u64)| x.0 == y.0 && x.1 < y.1 + y.2 as i64 && y.1 < x.1 + x.2 as i64;
    // 高位一定是 0 的槽（基址，偏移，全宽字节数）：所有与它重叠的写都正好是这个槽的全宽写窄值
    let mut wide: Vec<(ValueId, i64, u64)> = Vec::new();
    let mut other: Vec<(ValueId, i64, u64)> = Vec::new();
    for &b in &blocks {
        for o in ssa.block(b).ops() {
            match slot_of(ssa, o) {
                Some((k, false)) if roles.stored_value(ssa, o).is_some_and(|v| narrow(ssa.value(v).ty()).is_some_and(|(n, full)| n < full && k.2 == full)) => {
                    if !wide.contains(&k) {
                        wide.push(k);
                    }
                }
                Some((k, false)) => other.push(k),
                _ => {}
            }
        }
    }
    let all = wide.clone();
    wide.retain(|w| !other.iter().any(|k| overlaps(k, w)) && !all.iter().any(|x| x != w && overlaps(x, w)));
    // 读 `k` 所在的高位为 0 的槽的全宽字节数
    let zero_upper = |k: &(ValueId, i64, u64)| wide.iter().find(|w| w.0 == k.0 && w.1 == k.1).map(|w| w.2);
    // 一个块从入口状态走到出口；`dead` 收集多余的写
    let walk = |ssa: &SsaCfg<'_>, b: BlockId, mut st: Slots, dead: &mut Vec<OpId>| -> Slots {
        for o in ssa.block(b).ops() {
            if roles.is_call(ssa, o) {
                st.clear();
                continue;
            }
            match slot_of(ssa, o) {
                Some((k, true)) => {
                    st.retain(|(x, _)| !overlaps(x, &k));
                    let r = ssa.op(o).result(0);
                    st.push((k, r));
                    // 高位为 0 的槽窄着读：读出的寄存器（其余位清零）也就是整个槽
                    if let Some(full) = zero_upper(&k)
                        && k.2 < full
                        && narrow(ssa.value(r).ty()) == Some((k.2, full))
                    {
                        st.push(((k.0, k.1, full), r));
                    }
                }
                Some((k, false)) => {
                    let Some(v) = roles.stored_value(ssa, o) else {
                        st.retain(|(x, _)| !overlaps(x, &k));
                        continue;
                    };
                    if st.iter().any(|&(x, w)| x == k && w == v) {
                        dead.push(o);
                        continue;
                    }
                    st.retain(|(x, _)| !overlaps(x, &k));
                    st.push((k, v));
                }
                None => addrs.after_write(ssa, dialects.mem_access(ctx, ssa, o).as_deref(), &mut st, &is_sp),
            }
        }
        st
    };
    // 出口状态：`None` 为还没算（交运算里当全集）
    let mut out: Vec<Option<Slots>> = vec![None; blocks.len()];
    let mut converged = false;
    for _ in 0..64 {
        let mut changed = false;
        for (i, &b) in blocks.iter().enumerate() {
            let entry = if i == 0 || preds[i].is_empty() {
                Vec::new()
            } else {
                let mut it = preds[i].iter().filter_map(|&p| out[p].as_ref());
                let Some(first) = it.next() else { continue };
                let mut st = first.clone();
                for o in it {
                    st.retain(|e| o.iter().any(|f| same_entry(e, f)));
                }
                // 有前驱还没算：先按已算的走，下一轮再收紧
                st
            };
            let mut scratch = Vec::new();
            let st = walk(ssa, b, entry, &mut scratch);
            if out[i].as_ref() != Some(&st) {
                out[i] = Some(st);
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
    for (i, &b) in blocks.iter().enumerate() {
        let entry = if i == 0 || preds[i].is_empty() {
            Vec::new()
        } else {
            let mut st = out[preds[i][0]].clone().unwrap_or_default();
            for &p in &preds[i][1..] {
                let o = out[p].as_ref();
                st.retain(|e| o.is_some_and(|o| o.iter().any(|f| same_entry(e, f))));
            }
            st
        };
        let _ = walk(ssa, b, entry, &mut dead);
    }
    for o in dead {
        ssa.op_mut(o).erase();
    }
}

/// 分配后删掉多余的读栈槽：读 `[sp, #k]` 进寄存器 `r` 时，`r` 此刻一定还装着槽 k 的内容（之前从槽 k 读进 `r`，或把 `r` 存进
/// 槽 k，之后 `r` 没被改写、槽没被写、没有调用），这条读删掉，用处改用之前那个值（同 LLVM 不会生成这种重装；寄存器分配
/// 拆段时两段各自从同一个槽重装同一个寄存器：regex search `ldr x22, [sp, #0x38]; add x17, x22, x28; b.eq;
/// ldr x22, [sp, #0x38]`，cg-r23 每条 2.15M）。只沿本块与唯一前驱链往下传，之前那个值一定支配这里。
/// 只看以 `is_sp` 为真的值为基址的定长读写；读写宽度与寄存器种类须一致
pub(super) fn redundant_slot_loads(
    ssa: &mut SsaCfg<'_>,
    region: RegionId,
    roles: &Roles,
    dialects: &Dialects,
    ctx: &Context,
    is_sp: impl Fn(&Type<'_>) -> bool,
    phys: impl Fn(&Type<'_>) -> Option<(RegClass, u8)>,
    scratch: &[(RegClass, u8)],
    plain: impl Fn(&SsaCfg<'_>, OpId) -> bool,
    saved: impl Fn((RegClass, u8)) -> bool,
) {
    let physv = |ssa: &SsaCfg<'_>, v: ValueId| phys(ssa.value(v).ty());
    let blocks = ssa.region(region).blocks().to_vec();
    let addrs = SpAddrs::new(ssa, roles, dialects, ctx, &sp_bases(ssa, &blocks, dialects, ctx, &is_sp), outgoing_args(ssa, region), &is_sp);
    let slot_of = |ssa: &SsaCfg<'_>, o: OpId| -> Option<((ValueId, i64, u64), bool)> {
        let acc = dialects.mem_access(ctx, ssa, o)?;
        let [a] = acc.as_slice() else { return None };
        let (Some(base), AccessSize::Fixed(Some(n))) = (a.addr, &a.size) else { return None };
        if a.ordered {
            return None;
        }
        let (base, off) = addrs.slot(ssa, base, a.offset, &is_sp)?;
        match a.kind {
            AccessKind::Read if ssa.op(o).results().len() == 1 => Some(((base, off, *n), true)),
            AccessKind::Write => Some(((base, off, *n), false)),
            _ => None,
        }
    };
    let overlaps = |x: &(ValueId, i64, u64), y: &(ValueId, i64, u64)| x.0 == y.0 && x.1 < y.1 + y.2 as i64 && y.1 < x.1 + x.2 as i64;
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
            match slot_of(ssa, o) {
                Some((k, true)) => {
                    let r = ssa.op(o).result(0);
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
                            x == k && same_kind(ssa.value(v).ty(), rt) && physv(ssa, v).zip(phys(rt)).is_some_and(|(a, c)| a.0 == c.0 && a != c)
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
                None => addrs.after_write(ssa, dialects.mem_access(ctx, ssa, o).as_deref(), &mut st, &is_sp),
            }
            // 本 op 写的寄存器：装在里面的值作废
            let defs: Vec<(RegClass, u8)> = ssa.op(o).results().iter().filter_map(|&r| phys(ssa.value(r).ty())).collect();
            let keep = |v: ValueId| ssa.op(o).results().contains(&v) && slot_of(ssa, o).is_some_and(|(_, rd)| rd);
            st.retain(|&(_, v)| keep(v) || !phys(ssa.value(v).ty()).is_some_and(|r| defs.contains(&r)));
        }
        // 终结符可能暗改的寄存器（aarch64 跳转表展开用 x16 / x17，不在结果里）：不往后继传
        st.retain(|&(_, v)| !phys(ssa.value(v).ty()).is_some_and(|r| scratch.contains(&r)));
        out.push((b, st));
    }
    for (o, v) in dead.into_iter().chain(forward) {
        let r = ssa.op(o).result(0);
        ssa.value_mut(r).replace_all_uses(v);
        ssa.op_mut(o).erase();
    }
}

/// 活跃的字节段（基址，起，止），按起点排好，没有一段包住另一段：同一基址上止点因此也递增，查、加、作废都二分。
/// 被包住的段不用记：它与一次写是否重叠由包住它的段答，那一段作废时它也作废。
/// 溢出槽上千的函数里每条访存都要查一次，逐段扫是平方级的
#[derive(Clone, Default, PartialEq)]
struct LiveBytes(Vec<(ValueId, i64, i64)>);

impl LiveBytes {
    /// 整个落在 `k` 里的那些段
    fn within(&self, k: (ValueId, i64, i64)) -> core::ops::Range<usize> {
        let from = self.0.partition_point(|x| (x.0, x.1) < (k.0, k.1));
        let to = self.0.partition_point(|x| (x.0, x.2) <= (k.0, k.2));
        from..to.max(from)
    }

    fn add(&mut self, k: (ValueId, i64, i64)) {
        // 起点不晚于 `k` 的段里止点最远的是最后一段
        let before = self.0.partition_point(|x| (x.0, x.1) <= (k.0, k.1));
        if before.checked_sub(1).is_some_and(|i| self.0[i].0 == k.0 && k.2 <= self.0[i].2) {
            return;
        }
        let within = self.within(k);
        self.0.splice(within, [k]);
    }

    fn overlaps(&self, k: (ValueId, i64, i64)) -> bool {
        // 止点过了 `k` 起点的第一段
        let i = self.0.partition_point(|x| (x.0, x.2) <= (k.0, k.1));
        self.0.get(i).is_some_and(|x| x.0 == k.0 && x.1 < k.2)
    }

    fn kill(&mut self, k: (ValueId, i64, i64)) {
        let within = self.within(k);
        self.0.drain(within);
    }
}

impl FromIterator<(ValueId, i64, i64)> for LiveBytes {
    fn from_iter<T: IntoIterator<Item = (ValueId, i64, i64)>>(segments: T) -> Self {
        let mut live = Self::default();
        segments.into_iter().for_each(|k| live.add(k));
        live
    }
}

/// 分配后删掉死的写栈槽：写进槽的值在任何路径上都不会再被读
/// （下一次读之前槽已被整个改写，或走到返回）。寄存器分配复用溢出槽时，一个值溢出进去、却在寄存器里用完了，
/// 这条写就白做了（sha512 的展开轮里 253 条写溢出槽有 130 条这样）。
/// 后向活跃性：块出口活跃 = 各后继入口之并；读 `[sp, #k]` 使这段字节活跃，写把它覆盖的活跃段作废，写的时候与任何活跃段都不重叠
/// 则是死写。调用（被调者可读栈上实参区）、访存不明的 op、没有后继又不是返回的终结符（`brk`、尾调用）处一切都活跃；
/// 返回处什么都不活跃。只看以 `is_sp` 为真的值为基址的定长读写：溢出槽的地址从不外泄，别的指针读不到它
/// 分配建帧时挂在函数 op 上的可丢弃属性：[出参区的字节数（帧底起）, 保存区的起点]，以序言之后的 sp 为基址，见 [`dead_slot_stores`]
pub(super) const OUTGOING_ARGS: &str = "outgoing_args";

pub(super) fn dead_slot_stores(ssa: &mut SsaCfg<'_>, region: RegionId, roles: &Roles, dialects: &Dialects, ctx: &Context, is_sp: impl Fn(&Type<'_>) -> bool) {
    // 分配器记下的栈上出参区：调用只读这一段；没有记录时调用照旧算"一切都活跃"
    // （出参区的字节数，保存区的起点）：调用 / 陷入读这两段
    let outgoing = outgoing_args(ssa, region);
    // 调用 / 陷入之后活跃的：出参区与保存区（保存区往上到帧顶，取一个足够大的上界）
    let call_reads = |sp: ValueId| -> Vec<(ValueId, i64, i64)> {
        let (n, save) = outgoing.unwrap_or((0, 0));
        let mut v = alloc::vec![(sp, save, i64::MAX / 4)];
        if n > 0 {
            v.push((sp, 0, n));
        }
        v
    };
    // 活跃的字节段（基址，起，止）；`None` 为一切都活跃
    type Live = Option<LiveBytes>;
    let blocks = ssa.region(region).blocks().to_vec();
    let index: IdMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
    let succs: Vec<Vec<usize>> = blocks.iter().map(|&b| ssa.block(b).ops().last().map(|t| ssa.op(t).successors().iter().filter_map(|s| index.get(s).copied()).collect()).unwrap_or_default()).collect();
    // 访存用到的 sp 只能有一个值（同一处内存经两个 sp 值、不同偏移访问时按值比对不上）
    // 终结符不算（x86 的 `ret` 读尾声 `lea rsp, [rsp + n]` 之后那个 sp 上的返回地址；走查里终结符本来就单独处理：
    // 返回处什么都不活跃）。原来它让 x86 上这一步整个放弃，div32_const 入口把常数存进槽的死写都留着
    let bases = sp_bases(ssa, &blocks, dialects, ctx, &is_sp);
    if bases.len() > 1 {
        return;
    }
    // 由 sp 算出的值只当读写的基址用（帧指针 `add x29, sp, #n` 之后只经 `[x29, #-k]` 访存）不算外泄；再被别的 op 用到
    // （帧对象地址算出来当实参传走）才算，那时经别的基址的读也可能读到帧对象
    let addrs = SpAddrs::new(ssa, roles, dialects, ctx, &bases, outgoing, &is_sp);
    let leaks = addrs.leaks;
    let slot_of = |ssa: &SsaCfg<'_>, o: OpId| -> Option<((ValueId, i64, i64), bool)> {
        let acc = dialects.mem_access(ctx, ssa, o)?;
        let [a] = acc.as_slice() else { return None };
        let (Some(base), AccessSize::Fixed(Some(n))) = (a.addr, &a.size) else { return None };
        if a.ordered {
            return None;
        }
        // 地址外泄了的（帧对象）：写不当死写删
        if a.kind == AccessKind::Write && addrs.escaped.contains(&base) {
            return None;
        }
        let (base, off) = addrs.slot(ssa, base, a.offset, &is_sp)?;
        match a.kind {
            AccessKind::Read => Some(((base, off, off + *n as i64), true)),
            AccessKind::Write => Some(((base, off, off + *n as i64), false)),
            _ => None,
        }
    };
    // 一个块从出口走到入口；`dead` 收集死写
    let walk = |ssa: &SsaCfg<'_>, b: BlockId, mut live: Live, dead: &mut Vec<OpId>| -> Live {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for (i, &o) in ops.iter().enumerate().rev() {
            if roles.is_call(ssa, o) {
                // 调用读栈上出参区（调用前写、给被调者读）；栈地址外泄或不知道出参区时一切都活跃
                // 外泄的只能是帧对象的地址（溢出槽的地址从不外泄），帧对象在保存区之上、已含在 call_reads 里，所以有记录时
                // 不必再看 leaks
                live = match (live, outgoing, bases.first()) {
                    (Some(mut l), Some(_), Some(&sp)) => {
                        call_reads(sp).into_iter().for_each(|k| l.add(k));
                        Some(l)
                    }
                    _ => None,
                };
                continue;
            }
            // 终结符：出口状态由 exit_of 按它给出（返回什么都不活跃；陷入、尾调用只读出参区与保存区）；跳转不读写内存
            // 块的最后一条就是终结符（不看 trait：aarch64 的 `brk` 没带终结符 trait，原来被当成没有访存事实的 op、打成一切都活跃，
            // quicksort 82 块里 77 块入口全活，入口常量的三条死写因此删不掉）
            if i + 1 == ops.len() {
                continue;
            }
            match slot_of(ssa, o) {
                Some((k, true)) => {
                    if let Some(l) = live.as_mut() {
                        l.add(k);
                    }
                }
                Some((k, false)) => match live.as_mut() {
                    None => {}
                    Some(l) => {
                        if !l.overlaps(k) {
                            dead.push(o);
                            continue;
                        }
                        // 整个落在这次写里的活跃段作废（部分重叠的保守留着）
                        l.kill(k);
                    }
                },
                None => match dialects.mem_access(ctx, ssa, o) {
                    None => live = None,
                    Some(acc) => {
                        // 成对读写（`ldp` / `stp`）等多段的：以 sp 为基址的定长读各段都活跃，写的不删也不作废（保守）；
                        // 读别处不影响栈槽；其余读（基址不明、不定长）一切都活跃
                        for a in &acc {
                            if a.kind == AccessKind::Write {
                                continue;
                            }
                            let based = a.addr.and_then(|p| addrs.slot(ssa, p, a.offset, &is_sp));
                            match (a.addr, based, &a.size) {
                                // 由 sp 算出、认不出偏移的地址：可能读到任何一个槽
                                (Some(p), None, _) if addrs.vague.contains(&p) => live = None,
                                // 经别的指针读：栈地址外泄时可能读到帧对象（有记录时它们在 call_reads 那一段里），否则读不到栈槽
                                (Some(_), None, _) => {
                                    if leaks {
                                        live = match (live.take(), outgoing, bases.first()) {
                                            (Some(mut l), Some(_), Some(&sp)) => {
                                                call_reads(sp).into_iter().for_each(|k| l.add(k));
                                                Some(l)
                                            }
                                            _ => None,
                                        };
                                    }
                                }
                                (Some(_), Some((p, off)), AccessSize::Fixed(Some(n))) if !a.ordered => {
                                    if let Some(l) = live.as_mut() {
                                        l.add((p, off, off + *n as i64));
                                    }
                                }
                                // 变址、不定长地读帧对象：帧对象都在 call_reads 那一段里
                                (Some(p), Some((sp, _)), _) if !a.ordered && addrs.in_object(p) => {
                                    if let Some(l) = live.as_mut() {
                                        call_reads(sp).into_iter().for_each(|k| l.add(k));
                                    }
                                }
                                _ => live = None,
                            }
                        }
                    }
                },
            }
        }
        live
    };
    // 块出口状态：后继入口之并；没有后继的块按终结符给
    let exit_of = |ssa: &SsaCfg<'_>, i: usize, ins: &[Option<Live>]| -> Option<Live> {
        let b = blocks[i];
        if succs[i].is_empty() {
            let t = ssa.block(b).ops().last();
            // 返回：什么都不活跃。陷入（`brk`，越界 panic 的路径）、尾调用：陷入之后没人读栈槽；尾调用之前帧已拆（只在没有
            // 栈上实参时做），至多读出参区——栈地址没外泄、知道出参区时只把它当活（原来一律"一切都活跃"，任何能走到 panic
            // 的路径都让入口的死写活着，quicksort 入口常量的三条溢出存储因此删不掉）
            if t.is_some_and(|t| roles.is_ret(ssa, t) && !roles.jumps_away(ssa, t)) {
                return Some(Some(LiveBytes::default()));
            }
            return Some(match (outgoing, bases.first()) {
                (Some(_), Some(&sp)) => Some(call_reads(sp).into_iter().collect()),
                _ => None,
            });
        }
        let mut out = LiveBytes::default();
        for &s in &succs[i] {
            match &ins[s] {
                // 后继还没算：当什么都不活跃（乐观起点，迭代到不动点）
                None => {}
                Some(None) => return Some(None),
                Some(Some(l)) => {
                    if out.0.is_empty() { out.clone_from(l) } else { l.0.iter().for_each(|&x| out.add(x)) }
                }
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
            let st = walk(ssa, blocks[i], exit, &mut scratch);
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
            let _ = walk(ssa, blocks[i], exit, &mut dead);
        }
    }
    for o in dead {
        ssa.op_mut(o).erase();
    }
}

#[cfg(all(test, feature = "dialect-aarch64"))]
mod tests {
    use mlircontext::{Context, OpId};
    use mlirformat::{dialect, Dialects};

    
    use crate::passes::transforms::Aarch64PostRa;
    use crate::{PassCx, PassManager};

    /// 汇编 `asm` 建成函数 `@f` 的体（先用后定义的寄存器成为入口块参数），跑 aarch64-post-ra（它调 redundant_slot_stores），再打印回汇编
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
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, "module {\n  func.func private @f()\n}\n", &crate::test_exec()).unwrap();
        let tops: alloc::vec::Vec<OpId> = ssa.block(ssa.top()).ops().collect();
        let f = tops.iter().flat_map(|&t| ssa.op(t).preorder().collect::<alloc::vec::Vec<_>>()).find(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).unwrap();
        let region = ssa.op(f).region(0);
        ds.parse_asm("aarch64", &ctx, &mut ssa, region, asm).unwrap();
        if let Some(v) = outgoing {
            let a = mlircontext::NamedAttr { name: super::OUTGOING_ARGS.into(), value: Some(mlircontext::Attribute::dense_array(64, &v)) };
            ssa.op_mut(f).edit_attrs(|o, itn| o.set_attr(itn, a));
        }
        PassManager::new().add(Aarch64PostRa::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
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

#[cfg(test)]
mod live_bytes_tests {
    use alloc::vec::Vec;

    use mlircontext::ValueId;

    use super::LiveBytes;

    type Segment = (ValueId, i64, i64);

    /// 每一步都与逐段扫、什么都不去掉的写法比：重叠的答案处处相同，剩下的段有序且互不包住
    #[test]
    fn answers_as_a_plain_list_does() {
        let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = |n: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % n
        };
        let bases = [ValueId::default(), ValueId::at(0, 7)];
        let (mut hits, mut misses) = (0, 0);
        for _ in 0..200 {
            let (mut live, mut plain) = (LiveBytes::default(), Vec::<Segment>::new());
            for _ in 0..100 {
                let from = next(48) as i64;
                let k = (bases[next(2) as usize], from, from + 1 + next(12) as i64);
                if next(3) == 0 {
                    live.kill(k);
                    plain.retain(|x| !(x.0 == k.0 && k.1 <= x.1 && x.2 <= k.2));
                } else {
                    live.add(k);
                    plain.push(k);
                }
                assert!(live.0.windows(2).all(|w| w[0].0 < w[1].0 || (w[0].0 == w[1].0 && w[0].1 < w[1].1 && w[0].2 < w[1].2)), "{:?}", live.0);
                for from in 0..60 {
                    for (base, len) in [(bases[0], 1), (bases[1], 1), (bases[0], 8), (bases[1], 8)] {
                        let q = (base, from, from + len);
                        let want = plain.iter().any(|x| x.0 == q.0 && x.1 < q.2 && q.1 < x.2);
                        assert_eq!(live.overlaps(q), want, "{q:?} in {:?}", live.0);
                        if want { hits += 1 } else { misses += 1 }
                    }
                }
            }
        }
        assert!(hits > 1000 && misses > 1000, "both answers come up: {hits} and {misses}");
    }
}
