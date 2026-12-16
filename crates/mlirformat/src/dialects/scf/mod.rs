//! scf 方言（自旧 mliruno 搬入，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责：
//! `ScfDialect::default()` 后逐个 `register_op`。

#[allow(unused_imports)]
use mlircontext::{Attribute, BlockId, Context, IntoStatic, RegionId, Ty, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::dialect("scf")]
pub struct ScfDialect;

impl ScfDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Scf)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<ConditionOp>();
        d.register_op::<ExecuteRegion>();
        d.register_op::<For>();
        d.register_op::<ForallOp>();
        d.register_op::<InParallelOp>();
        d.register_op::<If>();
        d.register_op::<IndexSwitch>();
        d.register_op::<ParallelOp>();
        d.register_op::<ReduceOp>();
        d.register_op::<ReduceReturnOp>();
        d.register_op::<While>();
        d.register_op::<YieldOp>();
        d
    }
}

mod condition;
mod constraints;
mod forall;
mod forall_in_parallel;
mod parallel;
mod execute_region;
mod r#if;
mod index_switch;
mod r#while;
mod r#for;
mod reduce;
mod reduce_return;
mod yield_;

pub use condition::ConditionOp;
use constraints::{ExecuteRegionBody, ForLoop, ForallLoop, IfBranches, InParallelBody, ParallelLoop, ReduceReturnType, Reductions, SwitchCases, WhileLoop, WhileRegions};
pub use forall::ForallOp;
pub use forall_in_parallel::InParallelOp;
pub use parallel::ParallelOp;
pub use execute_region::ExecuteRegion;
pub use r#if::If;
pub use index_switch::IndexSwitch;
pub use r#while::While;
pub use r#for::For;
pub use reduce::ReduceOp;
pub use reduce_return::ReduceReturnOp;
pub use yield_::YieldOp;

/// `(%inner = %outer, ..)`：region 参数的名字与初值（`scf.for` 的 `iter_args`、`scf.while` 等）
#[allow(clippy::type_complexity)]
pub(crate) fn assignments<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>) -> Result<Vec<(mlircontext::Str<'a>, ValueId)>, ParseError> {
    p.expect("(")?;
    p.list(")", |p| {
        let name = p.value_name()?;
        p.expect("=")?;
        Ok((name, p.value(ssa)?))
    })
}

/// `<prefix>(%inner = %outer, ..)`；没有时为空串
pub(crate) fn print_assignments(p: &Printer<'_>, prefix: &str, inner: &[ValueId], outer: &[ValueId]) -> String {
    if outer.is_empty() {
        return String::new();
    }
    let parts: Vec<String> = inner.iter().zip(outer).map(|(i, o)| format!("{} = {}", p.value(*i), p.value(*o))).collect();
    format!("{prefix}({})", parts.join(", "))
}

#[cfg(test)]
mod test_dialect;
#[cfg(test)]
mod test_verify;
