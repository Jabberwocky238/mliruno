//! transform 方言要看上下文的约束，写在 op 的 `verify(..)` 里（SPEC 6.4）；上游 `LinalgMatchOps.cpp`、`TransformOps.cpp`。报错同上游。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, OpId, RegionId, StaticSingleAssignment, Traits, Ty, TypeData};

use crate::{ContextConstraint, Printer};

/// 是否实现 `TransformOpInterface`（op 定义的 traits 里声明）
fn transform_op(ctx: &Context, ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    ctx.has_trait(ssa.op(o).data(), Traits::TRANSFORM_OP_INTERFACE)
}

/// `transform.sequence`：`SequenceOp::verify` 的子 op 部分——结尾的 `transform.yield` 以外都要实现 TransformOpInterface
pub struct Sequence;

impl ContextConstraint<(&RegionId,)> for Sequence {
    fn check(ctx: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (body,): (&RegionId,)) -> Result<(), String> {
        let Some(&entry) = ssa.region(*body).blocks().first() else { return Ok(()) };
        let ops: Vec<OpId> = ssa.block(entry).ops().collect();
        let rest = match ops.split_last() {
            Some((&t, rest)) if ssa.op(t).name() == "transform.yield" => rest,
            _ => &ops[..],
        };
        if rest.iter().any(|&c| !transform_op(ctx, ssa, c)) {
            return Err(String::from("expected children ops to implement TransformOpInterface"));
        }
        Ok(())
    }
}

/// `transform.named_sequence`：`verifyNamedSequenceOp`（"消耗"标注的检查要接口信息，不在格式层）
pub struct NamedSequence;

impl ContextConstraint<(Ty, &RegionId)> for NamedSequence {
    fn check(ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (function_type, body): (Ty, &RegionId)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        if let Some(p) = ssa.op(op).parent_op()
            && ssa.op(p).name() == "builtin.module"
            && ssa.op(p).data().prop_or_attr(itn, "transform.with_named_sequence").is_none()
        {
            return Err(String::from("expects the parent symbol table to have the 'transform.with_named_sequence' attribute"));
        }
        let mut up = ssa.op(op).parent_op();
        while let Some(p) = up {
            if transform_op(ctx, ssa, p) {
                return Err(String::from("cannot be defined inside another transform op"));
            }
            up = ssa.op(p).parent_op();
        }
        let Some(&entry) = ssa.region(*body).blocks().first() else { return Ok(()) };
        let ops: Vec<OpId> = ssa.block(entry).ops().collect();
        let Some((&term, rest)) = ops.split_last() else { return Err(String::from("expected a non-empty body block")) };
        if rest.iter().any(|&c| !transform_op(ctx, ssa, c)) {
            return Err(String::from("expected children ops to implement TransformOpInterface"));
        }
        if ssa.op(term).name() != "transform.yield" {
            return Err(String::from("expected 'transform.yield' as terminator"));
        }
        let TypeData::Function { results, .. } = itn.ty_data(function_type) else { return Ok(()) };
        let operands = ssa.op(term).operands();
        if operands.len() != results.len() {
            return Err(String::from("expected terminator to have as many operands as the parent op has results"));
        }
        for (i, (&v, &r)) in operands.iter().zip(results.iter()).enumerate() {
            let t = ssa.value(v).ty();
            if t != r {
                return Err(format!("the type of the terminator operand #{i} must match the type of the corresponding parent op result ({t} vs {r})", t = Printer::type_text(itn, t), r = Printer::type_text(itn, r)));
            }
        }
        Ok(())
    }
}

/// `transform.with_pdl_patterns`：`WithPDLPatternsOp::verify`
pub struct WithPdlPatterns;

impl ContextConstraint<(&RegionId,)> for WithPdlPatterns {
    fn check(ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (body,): (&RegionId,)) -> Result<(), String> {
        let top_level = |o: OpId| ctx.has_trait(ssa.op(o).data(), Traits::POSSIBLE_TOP_LEVEL_TRANSFORM_OP_TRAIT);
        let mut found = false;
        if let Some(&entry) = ssa.region(*body).blocks().first() {
            for o in ssa.block(entry).ops() {
                if ssa.op(o).name() == "pdl.pattern" {
                    continue;
                }
                if top_level(o) {
                    if found {
                        return Err(String::from("expects only one non-pattern op in its body"));
                    }
                    found = true;
                    continue;
                }
                return Err(String::from("expects only pattern and top-level transform ops in its body"));
            }
        }
        let mut up = ssa.op(op).parent_op();
        while let Some(p) = up {
            if ssa.op(p).name() == "transform.with_pdl_patterns" {
                return Err(String::from("cannot be nested"));
            }
            up = ssa.op(p).parent_op();
        }
        if !found {
            return Err(String::from("expects at least one non-pattern op"));
        }
        Ok(())
    }
}
