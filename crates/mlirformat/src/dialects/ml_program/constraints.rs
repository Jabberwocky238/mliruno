//! ml_program 方言自己的约束（`MLProgramOps.cpp` 的手写校验与 `MLProgramTypes.td` 的类型），写在各 op 的 `traits(..)` 里
//! （SPEC 6.4 / 12.17.3）。报错同上游。引用全局量的检查（`undefined global`、类型 / 可变性对不上）跨 op，归全局校验。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, Context, Interners, OpId, StaticSingleAssignment, Ty, TypeData, ValueId};

use super::{FuncOp, SubgraphOp};
use crate::traits::type_constraint;
use crate::shaped::dialect_type;
use crate::{Constraint, ContextConstraint, Printer, VerifyMsg};

type_constraint!(
    #[doc = "`MLProgram_TokenType`：`!ml_program.token`"]
    MLProgram_TokenType,
    "Token for establishing execution ordering in a graph",
    |itn, ty| dialect_type(itn, ty) == Some("ml_program.token")
);

/// `ml_program.global`：不可变的全局量要有初值（`GlobalOp::verify`）
pub struct ImmutableHasValue;

impl Constraint<(&bool, &Option<Attr>)> for ImmutableHasValue {
    fn check(_: &Interners, (mutable, value): (&bool, &Option<Attr>)) -> Result<(), VerifyMsg> {
        if !*mutable && value.is_none() {
            return Err(String::from("immutable global must have an initial value").into());
        }
        Ok(())
    }
}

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
pub struct ReturnMatchesFunc;

impl ContextConstraint<(&Vec<ValueId>,)> for ReturnMatchesFunc {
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
