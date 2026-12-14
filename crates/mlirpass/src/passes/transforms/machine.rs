//! 机器指令事实表（机器层各 pass 共用）：机器方言 op 的"角色"——拷贝、读改写绑定、调用、返回、落空、条件跳转取反、
//! 相对 sp 的偏移、可重做的常量、加常量。由具体 op 结构体实现 [`MachineOp`]，各目标把自己的 op 登记进 [`Roles`]；
//! 寄存器分配、调度与分配前后的机器层 pass 都查这一张表。op 定义只声明事实，分析与改写在各 pass 里。

use alloc::boxed::Box;

use mlircontext::{Op, OpId, ValueId};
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
