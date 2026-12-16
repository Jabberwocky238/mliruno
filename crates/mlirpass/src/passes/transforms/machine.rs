//! 机器指令事实表（机器层各 pass 共用）：机器方言 op 的"角色"——拷贝、读改写绑定、调用、返回、落空、条件跳转取反、
//! 相对 sp 的偏移、可重做的常量、加常量。由具体 op 结构体实现 [`MachineOp`]，各目标把自己的 op 登记进 [`Roles`]；
//! 寄存器分配、调度与分配前后的机器层 pass 都查这一张表。op 定义只声明事实，分析与改写在各 pass 里。

use alloc::boxed::Box;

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
    /// 返回：有返回地址寄存器时第 0 个 operand 是返回地址
    fn is_ret(&self) -> bool {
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
    use mlirformat::dialects::{aarch64, riscv, x86};
    aarch64::Nzcv::try_from(t).is_ok()
        || x86::Eflags::try_from(t).is_ok()
        || aarch64::Gpr::try_from(t).is_ok_and(|g| g.num.is_some())
        || aarch64::Fpr::try_from(t).is_ok_and(|f| f.num.is_some())
        || x86::Gpr::try_from(t).is_ok_and(|g| g.num.is_some())
        || riscv::Gpr::try_from(t).is_ok_and(|g| g.num.is_some())
        || riscv::Fpr::try_from(t).is_ok_and(|f| f.num.is_some())
}

/// 分配后的块内复制传播（同 LLVM `MachineCopyPropagation`）：拷贝 `b ← a` 之后、`a` 与 `b` 的寄存器都没被改写前，
/// `plain` 认可的 op（operand 寄存器可任意换）读 `b` 的改读 `a`；拷贝没人用了就删。调用之后全部作废
/// （调用者保存的寄存器被破坏）。`reg`：值的物理寄存器；编号为 `sp` 的寄存器（sp / 零寄存器）不碰
///
/// `chain`（试验开关 `MLIRUNO_EXP_COPYCHAIN`，调用方判断）：只有一个前驱的块从前驱块末的拷贝事实接着做（分配在边上拆出的块里
/// 常有前驱刚拷过的反向拷贝：regex PikeVM::search 的环头 `add x27, x7, #0`，回边块里又 `add x7, x27, #0`）
pub(super) fn copy_prop(
    ssa: &mut SsaCfg<'_>,
    region: RegionId,
    roles: &Roles,
    reg: impl Fn(&Type<'_>) -> Option<(RegClass, u8)>,
    plain: impl Fn(&SsaCfg<'_>, OpId) -> bool,
    sp: u8,
    chain: bool,
) {
    let phys = |ssa: &SsaCfg<'_>, v: ValueId| reg(ssa.value(v).ty());
    let blocks = ssa.region(region).blocks().to_vec();
    let mut copies: Vec<OpId> = Vec::new();
    // 各块块末生效中的拷贝（`chain` 时）
    let mut ends: IdMap<BlockId, Vec<(ValueId, ValueId)>> = IdMap::default();
    for b in blocks {
        // 生效中的拷贝：（目标寄存器的值，源值）；只有一个前驱、前驱已走过时接着前驱块末的
        let mut live: Vec<(ValueId, ValueId)> = Vec::new();
        if chain
            && let [p] = ssa.block(b).preds()
            && ssa.block(b).args().is_empty()
            && let Some(pb) = ssa.op(p.op).parent_block()
            && pb != b
            && let Some(st) = ends.get(&pb)
        {
            live = st.clone();
        }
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
        if chain {
            ends.insert(b, live);
        }
    }
    // 分配后的值可以不经 SSA 使用、经物理寄存器流到汇合块（汇合块读的是另一个前驱里同一寄存器的名字），
    // 所以没人用的拷贝还要目标寄存器在块末已死才删
    for o in copies {
        if ssa.op(o).exists() && !ssa.value(ssa.op(o).result(0)).has_uses() && phys(ssa, ssa.op(o).result(0)).is_some_and(|d| dead_at_end(ssa, roles, o, d, &phys)) {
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
            if ssa.value(src).uses().len() != 1 || ssa.op(o).results().len() != 1 || !plain(ssa, o) || roles.tied(ssa, o).is_some() || !dead_at_end(ssa, roles, c, s, &phys) {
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

/// 物理寄存器 `r` 在 op `at` 之后到块末已死：块里之后有 op 重写它，或块以返回结束（没有后继）。
/// 之后的读都是 SSA 使用，由调用方另看
fn dead_at_end(ssa: &SsaCfg<'_>, roles: &Roles, at: OpId, r: (RegClass, u8), phys: &impl Fn(&SsaCfg<'_>, ValueId) -> Option<(RegClass, u8)>) -> bool {
    let mut next = ssa.op(at).next();
    let mut last = at;
    while let Some(x) = next {
        if ssa.op(x).results().iter().any(|&v| phys(ssa, v) == Some(r)) {
            return true;
        }
        last = x;
        next = ssa.op(x).next();
    }
    roles.is_ret(ssa, last)
}

/// 两个寄存器类型是同一种（同宽，只差编号）：扩展类型比名字（`aarch64.x` / `aarch64.w`），其它比整个类型
pub(super) fn same_kind(a: &Type<'_>, b: &Type<'_>) -> bool {
    match (a, b) {
        (Type::Extended(x), Type::Extended(y)) => x.name == y.name,
        _ => a == b,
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
    // 一条读写栈槽：（基址，偏移，字节数，读？）
    let slot_of = |ssa: &SsaCfg<'_>, o: OpId| -> Option<((ValueId, i64, u64), bool)> {
        let acc = dialects.mem_access(ctx, ssa, o)?;
        let [a] = acc.as_slice() else { return None };
        let (Some(base), AccessSize::Fixed(Some(n))) = (a.addr, &a.size) else { return None };
        if a.ordered || !is_sp(ssa.value(base).ty()) {
            return None;
        }
        match a.kind {
            AccessKind::Read if ssa.op(o).results().len() == 1 => Some(((base, a.offset, *n), true)),
            AccessKind::Write => Some(((base, a.offset, *n), false)),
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
                None => {
                    // 其它写：访存不明的全部作废；写别处的不影响栈槽
                    match dialects.mem_access(ctx, ssa, o) {
                        None => st.clear(),
                        Some(acc) if acc.iter().any(|a| a.kind == AccessKind::Write && a.addr.is_some_and(|p| is_sp(ssa.value(p).ty()))) => st.clear(),
                        _ => {}
                    }
                }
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
    if out.iter().any(Option::is_none) {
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

/// 分配后把"读栈槽进寄存器 R"改成直接用寄存器 V 里已有的同一个值（试验开关 `MLIRUNO_EXP_SLOTFWD`，默认关，由调用方判断）。
/// 分配在拆分处把值存进槽，后继块里又读回别的寄存器，而原来的寄存器一直没被改写（regex epsilon_closure 的热环：
/// `stur w23, [x29, #-4]` 之后两次 `ldur w17 / w2, [x29, #-4]`，x23 还活着）；unoalloc 的多余搬运消除只在块内，跨块就丢了。
///
/// 前向必然数据流（块入口取各前驱的交）：事实 = 槽 k 装着值 v，且 v 的寄存器从那以后没被改写。写槽 / 读槽产生事实；写与 k
/// 重叠的槽、改写 v 的寄存器、调用、访存不明的 op 让事实作废。读槽 `r ← [k]` 遇到事实 `(k, v)`（同宽同种寄存器）时：
/// - `r` 与 `v` 同一个寄存器：这次读是空操作，删掉，`r` 的用处改用 `v`；
/// - 否则 `r` 的每个用处（[`Roles::plain_operands`]、非 tied，与读同块或经单前驱链可达，路上没有调用、没改写 v 的寄存器）
///   改读 `v`；全部改完且分配后的物理寄存器活跃性说 R 在这次读之后已死（值也可能不经 SSA、经物理寄存器流到汇合块），
///   删掉这次读。
///
/// `phys`：值的物理寄存器（sp / 零寄存器给 `None`）；`is_sp`：栈槽基址
pub(super) fn forward_slot_reloads(
    ssa: &mut SsaCfg<'_>,
    region: RegionId,
    roles: &Roles,
    dialects: &Dialects,
    ctx: &Context,
    is_sp: impl Fn(&Type<'_>) -> bool,
    phys: impl Fn(&Type<'_>) -> Option<(RegClass, u8)>,
) {
    let reg = |ssa: &SsaCfg<'_>, v: ValueId| phys(ssa.value(v).ty());
    let blocks = ssa.region(region).blocks().to_vec();
    let index: IdMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
    let preds: Vec<Vec<usize>> = blocks.iter().map(|&b| ssa.block(b).preds().iter().filter_map(|u| ssa.op(u.op).parent_block().and_then(|p| index.get(&p).copied())).collect()).collect();
    let slot_of = |ssa: &SsaCfg<'_>, o: OpId| -> Option<((ValueId, i64, u64), bool)> {
        let acc = dialects.mem_access(ctx, ssa, o)?;
        let [a] = acc.as_slice() else { return None };
        let (Some(base), AccessSize::Fixed(Some(n))) = (a.addr, &a.size) else { return None };
        if a.ordered || !is_sp(ssa.value(base).ty()) {
            return None;
        }
        match a.kind {
            AccessKind::Read if ssa.op(o).results().len() == 1 => Some(((base, a.offset, *n), true)),
            AccessKind::Write => Some(((base, a.offset, *n), false)),
            _ => None,
        }
    };
    let overlaps = |x: &(ValueId, i64, u64), y: &(ValueId, i64, u64)| x.0 == y.0 && x.1 < y.1 + y.2 as i64 && y.1 < x.1 + x.2 as i64;
    // 改写了寄存器 p：装在 p 里的事实作废
    let kill_reg = |ssa: &SsaCfg<'_>, st: &mut Slots, p: (RegClass, u8)| st.retain(|&(_, w)| reg(ssa, w) != Some(p));
    // 一个块从入口状态走到出口；`hits` 收集（读槽 op，事实里的值）
    let walk = |ssa: &SsaCfg<'_>, b: BlockId, mut st: Slots, hits: &mut Vec<(OpId, ValueId)>| -> Slots {
        for &a in ssa.block(b).args() {
            if let Some(p) = reg(ssa, a) {
                kill_reg(ssa, &mut st, p);
            }
        }
        for o in ssa.block(b).ops() {
            if roles.is_call(ssa, o) {
                st.clear();
                continue;
            }
            let slot = slot_of(ssa, o);
            if let Some((k, true)) = slot {
                let r = ssa.op(o).result(0);
                // 同基址同偏移、写的不比读的窄（小端：读低几个字节就是同种寄存器里的值；溢出写满槽，见 `Isa::spill`）
                if let Some(&(_, v)) = st.iter().find(|&&(x, v)| x.0 == k.0 && x.1 == k.1 && x.2 >= k.2 && same_kind(ssa.value(v).ty(), ssa.value(r).ty()) && reg(ssa, v).is_some_and(|p| Some(p.0) == reg(ssa, r).map(|q| q.0))) {
                    hits.push((o, v));
                }
            }
            for &r in ssa.op(o).results() {
                if let Some(p) = reg(ssa, r) {
                    kill_reg(ssa, &mut st, p);
                }
            }
            match slot {
                Some((k, true)) => {
                    st.retain(|(x, _)| !overlaps(x, &k));
                    let r = ssa.op(o).result(0);
                    if reg(ssa, r).is_some() {
                        st.push((k, r));
                    }
                }
                Some((k, false)) => {
                    st.retain(|(x, _)| !overlaps(x, &k));
                    if let Some(v) = roles.stored_value(ssa, o)
                        && reg(ssa, v).is_some()
                    {
                        st.push((k, v));
                    }
                }
                None => match dialects.mem_access(ctx, ssa, o) {
                    None => st.clear(),
                    Some(acc) if acc.iter().any(|a| a.kind == AccessKind::Write && a.addr.is_some_and(|p| is_sp(ssa.value(p).ty()))) => st.clear(),
                    _ => {}
                },
            }
        }
        st
    };
    let entry_of = |out: &[Option<Slots>], i: usize| -> Option<Slots> {
        if i == 0 || preds[i].is_empty() {
            return Some(Vec::new());
        }
        let mut it = preds[i].iter().filter_map(|&p| out[p].as_ref());
        let mut st = it.next()?.clone();
        for o in it {
            st.retain(|e| o.contains(e));
        }
        Some(st)
    };
    let mut out: Vec<Option<Slots>> = vec![None; blocks.len()];
    let mut converged = false;
    for _ in 0..64 {
        let mut changed = false;
        for (i, &b) in blocks.iter().enumerate() {
            let Some(entry) = entry_of(&out, i) else { continue };
            let st = walk(ssa, b, entry, &mut Vec::new());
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
    if !converged || out.iter().any(Option::is_none) {
        return;
    }
    // 交运算里没算的前驱当全集：收敛后各块入口须按全部前驱重算（上面已收敛，`out` 全有）
    let mut hits = Vec::new();
    for (i, &b) in blocks.iter().enumerate() {
        let entry = entry_of(&out, i).unwrap_or_default();
        let _ = walk(ssa, b, entry, &mut hits);
    }
    // 从 `o` 到 `u`（与 `o` 同块且在它之后，或所在块经单前驱链回到 `o` 的块）一路上 `p` 没被改写、没有调用
    let intact = |ssa: &SsaCfg<'_>, o: OpId, u: OpId, p: (RegClass, u8)| -> bool {
        let bad = |x: OpId| roles.is_call(ssa, x) || ssa.op(x).results().iter().any(|&r| reg(ssa, r) == Some(p));
        // 从 `from` 起到 `to`（不含；`None` 为块尾）没有坏 op；`to` 不在这一段里给 `false`
        let clean = |from: Option<OpId>, to: Option<OpId>| -> bool {
            let mut x = from;
            while x != to {
                let Some(z) = x else { return false };
                if bad(z) {
                    return false;
                }
                x = ssa.op(z).next();
            }
            true
        };
        let (Some(bo), Some(mut cur)) = (ssa.op(o).parent_block(), ssa.op(u).parent_block()) else { return false };
        if bo == cur && clean(ssa.op(o).next(), Some(u)) {
            return true;
        }
        if !clean(ssa.block(cur).first_op(), Some(u)) {
            return false;
        }
        for _ in 0..8 {
            if ssa.block(cur).args().iter().any(|&a| reg(ssa, a) == Some(p)) {
                return false;
            }
            let [pu] = ssa.block(cur).preds() else { return false };
            let Some(pb) = ssa.op(pu.op).parent_block() else { return false };
            if pb == bo {
                return clean(ssa.op(o).next(), None);
            }
            if !clean(ssa.block(pb).first_op(), None) {
                return false;
            }
            cur = pb;
        }
        false
    };
    let mut erase: Vec<(OpId, ValueId)> = Vec::new();
    let mut maybe: Vec<OpId> = Vec::new();
    for (o, v) in hits {
        let r = ssa.op(o).result(0);
        let (Some(pr), Some(pv)) = (reg(ssa, r), reg(ssa, v)) else { continue };
        if pr == pv {
            erase.push((o, v));
            continue;
        }
        let uses: Vec<(OpId, usize)> = ssa.value(r).uses().iter().map(|u| (u.op, u.index as usize)).collect();
        let mut all = true;
        for (u, i) in uses {
            if roles.plain_operands(ssa, u) && roles.tied(ssa, u) != Some(i) && intact(ssa, o, u, pv) {
                ssa.op_mut(u).set_operand(i, v);
            } else {
                all = false;
            }
        }
        if all {
            maybe.push(o);
        }
    }
    for (o, v) in erase {
        let r = ssa.op(o).result(0);
        ssa.value_mut(r).replace_all_uses(v);
        ssa.op_mut(o).erase();
    }
    if maybe.is_empty() {
        return;
    }
    // 物理寄存器活跃性（不看 SSA 名字）：块出口活跃 = 各后继入口之并；返回处只有它读的活跃，没有后继又不是返回的终结符
    // （尾调用等）处一切都活跃（`None`）
    type Live = Option<Vec<(RegClass, u8)>>;
    let succs: Vec<Vec<usize>> = blocks.iter().map(|&b| ssa.block(b).last_op().map(|t| ssa.op(t).successors().iter().filter_map(|s| index.get(s).copied()).collect()).unwrap_or_default()).collect();
    let add = |l: &mut Live, p: (RegClass, u8)| {
        if let Some(v) = l
            && !v.contains(&p)
        {
            v.push(p);
        }
    };
    // 从块出口往回走到 `stop`（不含）之后，给出 `stop` 之后的活跃集；`stop = None` 走完整块给入口
    let back = |ssa: &SsaCfg<'_>, b: BlockId, mut l: Live, stop: Option<OpId>| -> Live {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for &x in ops.iter().rev() {
            if Some(x) == stop {
                return l;
            }
            for &r in ssa.op(x).results() {
                if let (Some(v), Some(p)) = (l.as_mut(), reg(ssa, r)) {
                    v.retain(|&q| q != p);
                }
            }
            for &a in ssa.op(x).operands() {
                if let Some(p) = reg(ssa, a) {
                    add(&mut l, p);
                }
            }
        }
        for &a in ssa.block(b).args() {
            if let (Some(v), Some(p)) = (l.as_mut(), reg(ssa, a)) {
                v.retain(|&q| q != p);
            }
        }
        l
    };
    let exit_of = |ins: &[Live], i: usize| -> Live {
        let b = blocks[i];
        if succs[i].is_empty() {
            let last = ssa.block(b).last_op();
            return if last.is_some_and(|t| roles.is_ret(ssa, t)) { Some(Vec::new()) } else { None };
        }
        let mut l: Live = Some(Vec::new());
        for &s in &succs[i] {
            match &ins[s] {
                None => return None,
                Some(v) => {
                    for &p in v {
                        add(&mut l, p);
                    }
                }
            }
        }
        l
    };
    let mut ins: Vec<Live> = vec![Some(Vec::new()); blocks.len()];
    let mut stable = false;
    for _ in 0..128 {
        let mut changed = false;
        for i in (0..blocks.len()).rev() {
            let l = back(ssa, blocks[i], exit_of(&ins, i), None);
            let grew = match (&ins[i], &l) {
                (Some(a), Some(b)) => b.iter().any(|p| !a.contains(p)) || a.len() != b.len(),
                (Some(_), None) => true,
                _ => false,
            };
            if grew {
                ins[i] = l;
                changed = true;
            }
        }
        if !changed {
            stable = true;
            break;
        }
    }
    if !stable {
        return;
    }
    // 各次读之后结果寄存器已死（按未改的 IR 一起算：删掉的都是之后不再被读的写，互不影响）
    let dead: Vec<OpId> = maybe
        .into_iter()
        .filter(|&o| {
            let r = ssa.op(o).result(0);
            let (Some(b), Some(pr)) = (ssa.op(o).parent_block(), reg(ssa, r)) else { return false };
            let Some(i) = index.get(&b).copied() else { return false };
            !ssa.value(r).has_uses() && back(ssa, b, exit_of(&ins, i), Some(o)).is_some_and(|v| !v.contains(&pr))
        })
        .collect();
    for o in dead {
        ssa.op_mut(o).erase();
    }
}

/// 分配后删掉死的写栈槽（试验开关 `MLIRUNO_EXP_DEADSLOT`，默认关，由调用方判断）：写进槽的值在任何路径上都不会再被读
/// （下一次读之前槽已被整个改写，或走到返回）。寄存器分配复用溢出槽时，一个值溢出进去、却在寄存器里用完了，
/// 这条写就白做了（sha512 的展开轮里 253 条写溢出槽有 130 条这样）。
/// 后向活跃性：块出口活跃 = 各后继入口之并；读 `[sp, #k]` 使这段字节活跃，写把它覆盖的活跃段作废，写的时候与任何活跃段都不重叠
/// 则是死写。调用（被调者可读栈上实参区）、访存不明的 op、没有后继又不是返回的终结符（`brk`、尾调用）处一切都活跃；
/// 返回处什么都不活跃。只看以 `is_sp` 为真的值为基址的定长读写：溢出槽的地址从不外泄，别的指针读不到它
pub(super) fn dead_slot_stores(ssa: &mut SsaCfg<'_>, region: RegionId, roles: &Roles, dialects: &Dialects, ctx: &Context, is_sp: impl Fn(&Type<'_>) -> bool) {
    // 活跃的字节段（基址，起，止）；`None` 为一切都活跃
    type Live = Option<Vec<(ValueId, i64, i64)>>;
    let blocks = ssa.region(region).blocks().to_vec();
    let index: IdMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
    let succs: Vec<Vec<usize>> = blocks.iter().map(|&b| ssa.block(b).ops().last().map(|t| ssa.op(t).successors().iter().filter_map(|s| index.get(s).copied()).collect()).unwrap_or_default()).collect();
    let slot_of = |ssa: &SsaCfg<'_>, o: OpId| -> Option<((ValueId, i64, i64), bool)> {
        let acc = dialects.mem_access(ctx, ssa, o)?;
        let [a] = acc.as_slice() else { return None };
        let (Some(base), AccessSize::Fixed(Some(n))) = (a.addr, &a.size) else { return None };
        if a.ordered || !is_sp(ssa.value(base).ty()) {
            return None;
        }
        match a.kind {
            AccessKind::Read => Some(((base, a.offset, a.offset + *n as i64), true)),
            AccessKind::Write => Some(((base, a.offset, a.offset + *n as i64), false)),
            _ => None,
        }
    };
    let overlaps = |x: &(ValueId, i64, i64), y: &(ValueId, i64, i64)| x.0 == y.0 && x.1 < y.2 && y.1 < x.2;
    // 访存用到的 sp 只能有一个值（同一处内存经两个 sp 值、不同偏移访问时按值比对不上）
    let mut bases: Vec<ValueId> = Vec::new();
    for &b in &blocks {
        for o in ssa.block(b).ops() {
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
    if bases.len() > 1 {
        return;
    }
    // 栈上的地址外泄（由 sp 算出不是 sp 的值，如帧对象的地址 `add x0, sp, #k`）时，经别的基址的读也可能读到栈槽
    // 按 sp 那一个值认（类型认不出：aarch64 的 x<31> 也是零寄存器，如 `madd x, y, z, xzr`）
    let leaks = bases.first().is_some_and(|&sp| {
        blocks.iter().any(|&b| {
            ssa.block(b).ops().any(|o| {
                let op = ssa.op(o);
                op.operands().contains(&sp) && op.results().iter().any(|&r| !is_sp(ssa.value(r).ty())) && dialects.mem_access(ctx, ssa, o).is_none_or(|acc| acc.is_empty())
            })
        })
    });
    // 一个块从出口走到入口；`dead` 收集死写
    let walk = |ssa: &SsaCfg<'_>, b: BlockId, mut live: Live, dead: &mut Vec<OpId>| -> Live {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for (i, &o) in ops.iter().enumerate().rev() {
            if roles.is_call(ssa, o) {
                live = None;
                continue;
            }
            // 终结符：没有后继又不是返回的（陷入、尾调用）一切都活跃；返回什么都不活跃（出口状态已按此给出）；跳转不读写内存
            if i + 1 == ops.len() && ctx.has_trait(ssa.op(o).data(), mlircontext::Traits::IS_TERMINATOR) {
                continue;
            }
            match slot_of(ssa, o) {
                Some((k, true)) => {
                    if let Some(l) = live.as_mut() {
                        l.push(k);
                    }
                }
                Some((k, false)) => match live.as_mut() {
                    None => {}
                    Some(l) => {
                        if !l.iter().any(|x| overlaps(x, &k)) {
                            dead.push(o);
                            continue;
                        }
                        // 整个落在这次写里的活跃段作废（部分重叠的保守留着）
                        l.retain(|x| !(x.0 == k.0 && k.1 <= x.1 && x.2 <= k.2));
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
                            match (a.addr, &a.size) {
                                (Some(p), _) if !is_sp(ssa.value(p).ty()) => {
                                    if leaks {
                                        live = None;
                                    }
                                }
                                (Some(p), AccessSize::Fixed(Some(n))) if !a.ordered => {
                                    if let Some(l) = live.as_mut() {
                                        l.push((p, a.offset, a.offset + *n as i64));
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
            return Some(if t.is_some_and(|t| roles.is_ret(ssa, t)) { Some(Vec::new()) } else { None });
        }
        let mut out: Vec<(ValueId, i64, i64)> = Vec::new();
        for &s in &succs[i] {
            match &ins[s] {
                // 后继还没算：当什么都不活跃（乐观起点，迭代到不动点）
                None => {}
                Some(None) => return Some(None),
                Some(Some(l)) => {
                    for x in l {
                        if !out.contains(x) {
                            out.push(*x);
                        }
                    }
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
            let mut st = walk(ssa, blocks[i], exit, &mut scratch);
            if let Some(l) = st.as_mut() {
                l.sort_unstable();
                l.dedup();
            }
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

#[cfg(test)]
mod tests {
    use mlircontext::{Context, OpId};
    use mlirformat::{dialect, Dialects};

    use super::*;
    use super::super::Aarch64PostRa;
    use crate::{PassCx, PassManager};

    /// 汇编 `asm` 建成函数 `@f` 的体（先用后定义的寄存器成为入口块参数），跑 aarch64-post-ra（它调 redundant_slot_stores），再打印回汇编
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
        PassManager::new().add(Aarch64PostRa::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print_asm(&ctx, &ssa, region).unwrap()
    }

    /// 同一个值连着两次写进同一个栈槽：第二次多余，删掉（redundant_slot_stores）
    #[test]
    fn drops_repeated_slot_store() {
        let out = run("str x0, [sp, #16]\nstr x0, [sp, #16]\nret\n");
        assert_eq!(out.matches("str ").count(), 1, "{out}");
    }

    /// 写进同一个栈槽的是不同的值：两次都留
    #[test]
    fn keeps_store_of_different_value() {
        let out = run("str x0, [sp, #16]\nstr x2, [sp, #16]\nret\n");
        assert_eq!(out.matches("str ").count(), 2, "{out}");
    }
}
