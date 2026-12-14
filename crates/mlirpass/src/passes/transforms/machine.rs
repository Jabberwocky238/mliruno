//! 机器指令事实表（机器层各 pass 共用）：机器方言 op 的"角色"——拷贝、读改写绑定、调用、返回、落空、条件跳转取反、
//! 相对 sp 的偏移、可重做的常量、加常量。由具体 op 结构体实现 [`MachineOp`]，各目标把自己的 op 登记进 [`Roles`]；
//! 寄存器分配、调度与分配前后的机器层 pass 都查这一张表。op 定义只声明事实，分析与改写在各 pass 里。

use alloc::boxed::Box;

use alloc::vec::Vec;

use mlircontext::{Op, OpId, RegionId, Type, ValueId};
use regalloc2::RegClass;
use mlirformat::{Entry, OpRef, SsaCfg, Table, Typed};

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
}

/// [`Roles`] 的表项：知道具体类型
pub(super) trait Role {
    fn copy_src(&self, op: OpRef<&SsaCfg<'_>>) -> Option<ValueId>;
    fn tied(&self, op: OpRef<&SsaCfg<'_>>) -> Option<usize>;
    fn is_call(&self, op: OpRef<&SsaCfg<'_>>) -> bool;
    fn is_ret(&self, op: OpRef<&SsaCfg<'_>>) -> bool;
    fn fall(&self, op: OpRef<&SsaCfg<'_>>) -> Option<usize>;
    fn invert(&self, ssa: &mut SsaCfg<'_>, op: OpId) -> bool;
    fn sp_offset(&self, ssa: &SsaCfg<'_>, op: OpId, sp: ValueId) -> Option<i64>;
    fn remat(&self, op: OpRef<&SsaCfg<'_>>) -> bool;
    fn adds_const(&self, op: OpRef<&SsaCfg<'_>>) -> bool;
    fn plain_operands(&self, op: OpRef<&SsaCfg<'_>>) -> bool;
}

impl<T: for<'a> MachineOp<'a>> Role for Typed<T> {
    fn copy_src(&self, op: OpRef<&SsaCfg<'_>>) -> Option<ValueId> {
        op.get::<T>()?.copy_src()
    }

    fn tied(&self, op: OpRef<&SsaCfg<'_>>) -> Option<usize> {
        op.get::<T>()?.tied()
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

    pub(super) fn tied(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<usize> {
        self.table.handler(ssa, op)?.tied(ssa.op(op))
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
    for o in copies {
        if ssa.op(o).exists() && !ssa.value(ssa.op(o).result(0)).has_uses() {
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
            if ssa.value(src).uses().len() != 1 || ssa.op(o).results().len() != 1 || !plain(ssa, o) || roles.tied(ssa, o).is_some() {
                continue;
            }
            let touches = |x: OpId| {
                roles.is_call(ssa, x)
                    || ssa.op(x).operands().iter().chain(ssa.op(x).results()).any(|&v| phys(ssa, v) == Some(d))
            };
            if ops[j + 1..i].iter().any(|&x| ssa.op(x).exists() && touches(x)) {
                continue;
            }
            let ty = ssa.value(dst).ty().clone();
            ssa.value_mut(src).set_ty(ty);
            ssa.value_mut(dst).replace_all_uses(src);
            ssa.op_mut(c).erase();
        }
    }
}

/// 两个寄存器类型是同一种（同宽，只差编号）：扩展类型比名字（`aarch64.x` / `aarch64.w`），其它比整个类型
fn same_kind(a: &Type<'_>, b: &Type<'_>) -> bool {
    match (a, b) {
        (Type::Extended(x), Type::Extended(y)) => x.name == y.name,
        _ => a == b,
    }
}
