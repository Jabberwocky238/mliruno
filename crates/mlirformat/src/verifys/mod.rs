//! `#[mlir::op(.., verify(..))]` 里的动态约束（SPEC 6.4、12.13）：要 IR 上下文才能判断（父 op、目标块、region 里的块、操作数由谁定义）。
//! 一类一个文件，都实现 [`ContextConstraint`]。
//!
//! - `branch`：跳转实参与目标块的参数、分支权重。
//! - `parent`：父 op 是哪种（`HasParent`、`ParentOneOf`）。
//! - `regions`：region 的块数与入口参数（`SingleBlock`、`NoRegionArguments`），按 ODS 写在 `traits(..)` 里。
//! - `segments`：分段属性与 op 实际的操作数、结果个数。按 ODS 写在 `traits(..)` 里，但要看 op 本身，所以在这里。
//! - `verify_msg`：报错 [`VerifyMsg`]，静态约束也用它。
//!
//! 只凭字段就能判断的在 [`traits`](crate::traits)；只一个方言用的也在这里，见 `dialects/`。

mod branch;
mod dialects;
mod parent;
mod regions;
mod segments;
mod verify_msg;

pub(crate) use dialects::*;
pub use branch::{SuccessorOperands, BranchWeights};
pub use parent::HasParent;
pub use regions::{NoRegionArguments, SingleBlock};
pub use segments::{AttrSizedOperandSegments, AttrSizedResultSegments};
pub use verify_msg::VerifyMsg;

use mlircontext::{Context, OpId, StaticSingleAssignment};

/// `verify(..)` 里的结构约束：要上下文才能判断（父 op、region 里的块、操作数由谁定义）。`op` 是被校验的 op 自己，`A` 是字段引用的
/// 元组；其余同 [`Constraint`]
pub trait ContextConstraint<A> {
    fn check(ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, args: A) -> Result<(), impl Into<VerifyMsg>>;
}
