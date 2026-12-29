//! ml_program 方言要看上下文的约束，写在 op 的 `verify(..)` 里（SPEC 6.4）；上游 `MLProgramOps.cpp`、`MLProgramTypes.td`。报错同上游。

use alloc::format;
use alloc::vec::Vec;

use mlircontext::{Context, Interners, OpId, StaticSingleAssignment, Ty, TypeData, ValueId};

use crate::{ContextConstraint, Printer, VerifyMsg};
use crate::dialects::ml_program::{FuncOp, SubgraphOp};

fn types(ssa: &StaticSingleAssignment<'_>, vs: &[ValueId]) -> Vec<Ty> {
    vs.iter().map(|&v| ssa.value(v).ty()).collect()
}

/// 操作数个数、类型同外层函数类型的结果（`ReturnOp::verify` / `OutputOp::verify`）：`word` 是报错里的 "return" / "output"，
/// `verb` 是 "returns" / "outputs"
fn match_results(itn: &Interners, operands: &[Ty], name: &str, ft: Ty, word: &str, verb: &str) -> Result<(), VerifyMsg> {
    let TypeData::Function { results, .. } = itn.ty_data(ft) else { return Ok(()) };
    if operands.len() != results.len() {
        return Err(format!("has {} operands, but enclosing function (@{name}) {verb} {}", operands.len(), results.len()).into());
    }
    for (i, (v, &want)) in operands.iter().zip(results).enumerate() {
        if *v != want {
            let got = *v;
            // 上游这里是 emitError()：不带 op 前缀；诊断里的类型自动加单引号（同 func.return）
            return Err(VerifyMsg::plain(format!("type of {word} operand {i} ('{got}') doesn't match function result type ('{want}') in function @{name}", got = Printer::type_text(itn, got), want = Printer::type_text(itn, want))));
        }
    }
    Ok(())
}

/// `ml_program.return`：同外层 `ml_program.func` 的结果
pub struct MlProgramReturnMatchesFunc;

impl ContextConstraint<(&Vec<ValueId>,)> for MlProgramReturnMatchesFunc {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (operands,): (&Vec<ValueId>,)) -> Result<(), VerifyMsg> {
        let itn = ssa.cfg().interners();
        let Some(f) = ssa.op(op).parent_op().and_then(|p| ssa.op(p).get::<FuncOp>()) else { return Ok(()) };
        match_results(itn, &types(ssa, operands), &f.sym_name, f.function_type, "return", "returns")
    }
}

/// `ml_program.output`：同外层 `ml_program.subgraph` 的结果
pub struct OutputMatchesSubgraph;

impl ContextConstraint<(&Vec<ValueId>,)> for OutputMatchesSubgraph {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (operands,): (&Vec<ValueId>,)) -> Result<(), VerifyMsg> {
        let itn = ssa.cfg().interners();
        let Some(f) = ssa.op(op).parent_op().and_then(|p| ssa.op(p).get::<SubgraphOp>()) else { return Ok(()) };
        match_results(itn, &types(ssa, operands), &f.sym_name, f.function_type, "output", "outputs")
    }
}
