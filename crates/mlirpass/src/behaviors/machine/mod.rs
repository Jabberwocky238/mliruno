//! 行为"机器指令的角色"：机器方言 op 在寄存器分配里的角色——拷贝、读改写绑定、调用、返回、落空、条件跳转取反、
//! 相对 sp 的偏移、可重做的常量、加常量。由具体 op 结构体实现 [`MachineOp`]，按架构分文件登记进 [`Behaviors`]，经 [`Roles`] 查；
//! 寄存器分配、调度与分配前后的机器层 pass 都查这一张表。

#[cfg(feature = "dialect-aarch64")]
mod aarch64;
#[cfg(feature = "dialect-riscv")]
mod riscv;
#[cfg(feature = "dialect-x86")]
mod x86;

#[cfg(feature = "dialect-riscv")]
pub(crate) use riscv::const_of as riscv_const_of;

use mlircontext::Context;
use mlirformat::Reg;
use alloc::boxed::Box;

use mlircontext::{Op, OpId, Ty, TypeData, ValueId};
use mlircontext::{OpRef, StaticSingleAssignment};
use mlirformat::Typed;

use super::{Behaviors, OpRow, RuleRewriter};

/// op 在寄存器分配里的角色：由具体 op 结构体实现，经 [`Roles`] 查。
///
/// 这种指令固有的事实按类型答（没有 `self`）；要看这一条的字段才知道的是可选的行为（`const .. : Option<fn(&Self) -> ..>`），
/// 没有这个行为的 op 不用从属性还原结构体就能答
pub(crate) trait MachineOp<'a>: Op {
    /// 寄存器拷贝的源
    const COPY_SRC: Option<fn(&Self) -> Option<ValueId>> = None;
    /// 第 0 个结果与第几个 operand 必须同一个寄存器（读改写，如 aarch64 `movk`）
    fn tied() -> Option<usize> {
        None
    }
    /// 必须同一个寄存器的（结果下标, operand 下标）：默认就是 [`MachineOp::tied`] 的第 0 个结果；读改写的是别的结果时
    /// （如 aarch64 后变址取数回写的基址是第 1 个结果）覆写这个
    fn tied_def() -> Option<(usize, usize)> {
        Self::tied().map(|o| (0, o))
    }
    fn is_call() -> bool {
        false
    }
    /// 返回：有返回地址寄存器时第 [`ra_operand`](Self::ra_operand) 个 operand 是返回地址
    fn is_ret() -> bool {
        false
    }
    /// 返回地址是第几个 operand
    fn ra_operand() -> usize {
        0
    }
    /// 是返回，但跳去别的函数（保证的尾调用）：还读实参寄存器，前面的调用不能和它合成尾调用
    fn jumps_away() -> bool {
        false
    }
    /// 落空的后继（必须紧跟在本块之后）
    fn fall() -> Option<usize> {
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
    fn sp_offset(&self, _ssa: &StaticSingleAssignment<'_>, _sp: ValueId) -> Option<i64> {
        None
    }
    /// 只装常量、可以在用处重做（rematerialize）：没有 operand，或 operand 也是这样的、且只给它用
    const REMAT: Option<fn(&Self) -> bool> = None;
    /// 结果 = 唯一的寄存器 operand 加一个常量（`add` / `sub` 立即数），没有别的作用：以帧指针为 operand 时
    /// 是栈上地址，可以在用处重做（见 寄存器分配的 `remat_frame_addrs`）
    const ADDS_CONST: Option<fn(&Self) -> bool> = None;
    /// 各 operand 的寄存器可任意换（编码里随便填：没有固定寄存器、寄存器对之类的要求），分配后的复制传播只改这类 op
    fn plain_operands() -> bool {
        false
    }
    /// 存数：存进内存的值（地址、大小见访存事实）
    const STORED_VALUE: Option<fn(&Self) -> Option<ValueId>> = None;
}

/// [`Roles`] 的表项；缺省答案是没有任何角色的指令
pub(super) trait Role: Send + Sync {
    fn copy_src(&self, _: OpRef<&StaticSingleAssignment<'_>>) -> Option<ValueId> {
        None
    }
    fn tied_def(&self) -> Option<(usize, usize)> {
        None
    }
    fn is_call(&self) -> bool {
        false
    }
    fn is_ret(&self) -> bool {
        false
    }
    fn ra_operand(&self) -> usize {
        0
    }
    fn jumps_away(&self) -> bool {
        false
    }
    fn fall(&self) -> Option<usize> {
        None
    }
    fn invert(&self, _: &mut RuleRewriter<'_, '_>, _: OpId) -> bool {
        false
    }
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: ValueId) -> Option<i64> {
        None
    }
    fn remat(&self, _: OpRef<&StaticSingleAssignment<'_>>) -> bool {
        false
    }
    fn adds_const(&self, _: OpRef<&StaticSingleAssignment<'_>>) -> bool {
        false
    }
    fn plain_operands(&self) -> bool {
        false
    }
    fn stored_value(&self, _: OpRef<&StaticSingleAssignment<'_>>) -> Option<ValueId> {
        None
    }
}

impl<T: for<'a> MachineOp<'a>> Role for Typed<T> {
    fn copy_src(&self, op: OpRef<&StaticSingleAssignment<'_>>) -> Option<ValueId> {
        T::COPY_SRC?(&op.get::<T>()?)
    }

    fn tied_def(&self) -> Option<(usize, usize)> {
        T::tied_def()
    }

    fn is_call(&self) -> bool {
        T::is_call()
    }

    fn is_ret(&self) -> bool {
        T::is_ret()
    }

    fn ra_operand(&self) -> usize {
        T::ra_operand()
    }

    fn jumps_away(&self) -> bool {
        T::jumps_away()
    }

    fn fall(&self) -> Option<usize> {
        T::fall()
    }

    fn invert(&self, rw: &mut RuleRewriter<'_, '_>, op: OpId) -> bool {
        let Some(t) = rw.ssa().op(op).get::<T>().and_then(|t| t.inverted()) else { return false };
        rw.update(op, &t)
    }

    fn sp_offset(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, sp: ValueId) -> Option<i64> {
        ssa.op(op).get::<T>()?.sp_offset(ssa, sp)
    }

    fn remat(&self, op: OpRef<&StaticSingleAssignment<'_>>) -> bool {
        T::REMAT.is_some_and(|f| op.get::<T>().is_some_and(|t| f(&t)))
    }

    fn adds_const(&self, op: OpRef<&StaticSingleAssignment<'_>>) -> bool {
        T::ADDS_CONST.is_some_and(|f| op.get::<T>().is_some_and(|t| f(&t)))
    }

    fn plain_operands(&self) -> bool {
        T::plain_operands()
    }

    fn stored_value(&self, op: OpRef<&StaticSingleAssignment<'_>>) -> Option<ValueId> {
        T::STORED_VALUE?(&op.get::<T>()?)
    }
}

/// 除了各 operand 的寄存器可任意换（见 [`MachineOp::plain_operands`]），没有别的角色
#[cfg(feature = "dialect-aarch64")]
struct Plain;

#[cfg(feature = "dialect-aarch64")]
impl Role for Plain {
    fn plain_operands(&self) -> bool {
        true
    }
}

/// 登记编进来的各机器方言
pub(super) fn register(b: &mut Behaviors) {
    #[cfg(feature = "dialect-aarch64")]
    aarch64::register(b);
    #[cfg(feature = "dialect-x86")]
    x86::register(b);
    #[cfg(feature = "dialect-riscv")]
    riscv::register(b);
}

impl<T: Op> OpRow<'_, T> {
    /// 登记 [`MachineOp`]
    fn role(self) -> Self
    where
        T: for<'a> MachineOp<'a> + 'static,
    {
        self.set(|r| r.role = Some(Box::new(Typed::<T>::new())))
    }

    /// 只有"各 operand 的寄存器可任意换"这一条的 op：不用实现 [`MachineOp`]
    #[cfg(feature = "dialect-aarch64")]
    fn plain(self) -> Self {
        self.set(|r| r.role = Some(Box::new(Plain)))
    }
}

impl Behaviors {
    /// "机器指令的角色"这一列
    pub(crate) fn roles(&self) -> Roles<'_> {
        Roles(self)
    }
}

/// 查 op 的角色；没登记的 op 是普通指令
#[derive(Clone, Copy)]
pub(crate) struct Roles<'b>(&'b Behaviors);

impl<'b> Roles<'b> {
    fn handler(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<&'b dyn Role> {
        self.0.row(ssa, op)?.role.as_deref()
    }

    pub(crate) fn copy_src(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<ValueId> {
        self.handler(ssa, op)?.copy_src(ssa.op(op))
    }

    /// 第 0 个结果 tied 到的 operand（结果下标为 0 的 [`Roles::tied_def`]）
    pub(crate) fn tied(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<usize> {
        self.tied_def(ssa, op).filter(|&(r, _)| r == 0).map(|(_, o)| o)
    }

    /// （结果下标, operand 下标）必须同一个寄存器的一对，见 [`MachineOp::tied_def`]
    pub(crate) fn tied_def(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(usize, usize)> {
        self.handler(ssa, op)?.tied_def()
    }

    pub(crate) fn is_call(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        self.handler(ssa, op).is_some_and(|h| h.is_call())
    }

    pub(crate) fn is_ret(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        self.handler(ssa, op).is_some_and(|h| h.is_ret())
    }

    /// 返回 `op` 的返回地址是第几个 operand
    pub(crate) fn ra_operand(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> usize {
        self.handler(ssa, op).map_or(0, |h| h.ra_operand())
    }

    /// 见 [`MachineOp::jumps_away`]
    pub(crate) fn jumps_away(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        self.handler(ssa, op).is_some_and(|h| h.jumps_away())
    }

    pub(crate) fn fall(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<usize> {
        self.handler(ssa, op)?.fall()
    }

    /// 条件跳转取反、两个目标对调（见 [`MachineOp::inverted`]）；不是条件跳转时什么也不做、为 `false`
    pub(crate) fn invert(self, rw: &mut RuleRewriter<'_, '_>, op: OpId) -> bool {
        match self.handler(rw.ssa(), op) {
            Some(h) => h.invert(rw, op),
            None => false,
        }
    }

    pub(crate) fn sp_offset(self, ssa: &StaticSingleAssignment<'_>, op: OpId, sp: ValueId) -> Option<i64> {
        self.handler(ssa, op)?.sp_offset(ssa, op, sp)
    }

    /// 存数 `op` 存进内存的值（见 [`MachineOp::stored_value`]）
    pub(crate) fn stored_value(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<ValueId> {
        self.handler(ssa, op)?.stored_value(ssa.op(op))
    }

    /// `op` 的 operand 寄存器可任意换（见 [`MachineOp::plain_operands`]）
    pub(crate) fn plain_operands(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        self.handler(ssa, op).is_some_and(|h| h.plain_operands())
    }

    pub(crate) fn adds_const(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        self.handler(ssa, op).is_some_and(|h| h.adds_const(ssa.op(op)))
    }

    /// `op` 只装常量：它自己可重做，operand 都由可重做、只给它用的 op 定义
    pub(crate) fn remat(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        if !self.handler(ssa, op).is_some_and(|h| h.remat(ssa.op(op))) || ssa.op(op).results().len() != 1 {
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
pub(crate) fn fixed_register(ctx: &Context, t: Ty) -> bool {
    #[cfg(feature = "dialect-aarch64")]
    {
        use mlirformat::dialects::aarch64::{Fpr, Gpr, Nzcv};
        if Nzcv::from_type(ctx, t).is_ok() || Gpr::from_type(ctx, t).is_ok_and(|g| g.num.is_some()) || Fpr::from_type(ctx, t).is_ok_and(|f| f.num.is_some()) {
            return true;
        }
    }
    #[cfg(feature = "dialect-x86")]
    {
        use mlirformat::dialects::x86::{Eflags, Gpr};
        if Eflags::from_type(ctx, t).is_ok() || Gpr::from_type(ctx, t).is_ok_and(|g| g.num.is_some()) {
            return true;
        }
    }
    #[cfg(feature = "dialect-riscv")]
    {
        use mlirformat::dialects::riscv::{Fpr, Gpr};
        if Gpr::from_type(ctx, t).is_ok_and(|g| g.num.is_some()) || Fpr::from_type(ctx, t).is_ok_and(|f| f.num.is_some()) {
            return true;
        }
    }
    false
}

/// 两个寄存器类型是同一种（同宽，只差编号）：扩展类型比名字（`aarch64.x` / `aarch64.w`），其它比整个类型
pub(crate) fn same_kind(ctx: &Context, a: Ty, b: Ty) -> bool {
    match (ctx.ty_data(a), ctx.ty_data(b)) {
        (TypeData::Extended { name: x, .. }, TypeData::Extended { name: y, .. }) => x == y,
        _ => a == b,
    }
}
