//! ml_program 方言自己的约束（`MLProgramOps.cpp` 的手写校验与 `MLProgramTypes.td` 的类型），写在各 op 的 `traits(..)` 里
//! （SPEC 6.4 / 12.17.3）。报错同上游。引用全局量的检查（`undefined global`、类型 / 可变性对不上）跨 op，归全局校验。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Context, OpId, Type, ValueId};

use super::{FuncOp, SubgraphOp};
use crate::constraint::type_constraint;
use crate::{Constraint, ContextConstraint, SsaCfg, VerifyMsg};

type_constraint!(
    #[doc = "`MLProgram_TokenType`：`!ml_program.token`"]
    MLProgram_TokenType,
    "Token for establishing execution ordering in a graph",
    |ty| ty.extended().is_some_and(|e| &*e.name == "ml_program.token")
);

/// `ml_program.global`：不可变的全局量要有初值（`GlobalOp::verify`）
pub struct ImmutableHasValue;

impl Constraint<(&bool, &Option<Attribute<'static>>)> for ImmutableHasValue {
    fn check((mutable, value): (&bool, &Option<Attribute<'static>>)) -> Result<(), VerifyMsg> {
        if !*mutable && value.is_none() {
            return Err(String::from("immutable global must have an initial value").into());
        }
        Ok(())
    }
}

fn types<'s>(ssa: &'s SsaCfg<'_>, vs: &[ValueId]) -> Vec<&'s Type<'s>> {
    vs.iter().map(|&v| ssa.value(v).ty()).collect()
}

/// 操作数个数、类型同外层函数类型的结果（`ReturnOp::verify` / `OutputOp::verify`）：`word` 是报错里的 "return" / "output"，
/// `verb` 是 "returns" / "outputs"
fn match_results(operands: &[&Type<'_>], name: &str, ft: &Type<'_>, word: &str, verb: &str) -> Result<(), VerifyMsg> {
    let Some(ft) = ft.function() else { return Ok(()) };
    if operands.len() != ft.results.len() {
        return Err(format!("has {} operands, but enclosing function (@{name}) {verb} {}", operands.len(), ft.results.len()).into());
    }
    for (i, (v, want)) in operands.iter().zip(&ft.results).enumerate() {
        if *v != want {
            let got = *v;
            // 上游这里是 emitError()：不带 op 前缀；诊断里的类型自动加单引号（同 func.return）
            return Err(VerifyMsg::plain(format!("type of {word} operand {i} ('{got}') doesn't match function result type ('{want}') in function @{name}")));
        }
    }
    Ok(())
}

/// `ml_program.return`：同外层 `ml_program.func` 的结果
pub struct ReturnMatchesFunc;

impl ContextConstraint<(&Vec<ValueId>,)> for ReturnMatchesFunc {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (operands,): (&Vec<ValueId>,)) -> Result<(), VerifyMsg> {
        let Some(f) = ssa.op(op).parent_op().and_then(|p| ssa.op(p).get::<FuncOp>()) else { return Ok(()) };
        match_results(&types(ssa, operands), &f.sym_name, &f.function_type, "return", "returns")
    }
}

/// `ml_program.output`：同外层 `ml_program.subgraph` 的结果
pub struct OutputMatchesSubgraph;

impl ContextConstraint<(&Vec<ValueId>,)> for OutputMatchesSubgraph {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (operands,): (&Vec<ValueId>,)) -> Result<(), VerifyMsg> {
        let Some(f) = ssa.op(op).parent_op().and_then(|p| ssa.op(p).get::<SubgraphOp>()) else { return Ok(()) };
        match_results(&types(ssa, operands), &f.sym_name, &f.function_type, "output", "outputs")
    }
}
