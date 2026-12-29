//! `AttrSizedOperandSegments` / `AttrSizedResultSegments`（上游 `OpDefinition.cpp` 的 `verifyOperandSizeAttr` / `verifyResultSizeAttr`）：
//! `operandSegmentSizes` / `resultSegmentSizes` 的项数等于分组数，各项之和等于操作数 / 结果个数。报错同上游。

use alloc::{format, string::String};

use mlircontext::{AttrData, Context, OpId, Part, StaticSingleAssignment};

use crate::ContextConstraint;

/// `AttrSizedOperandSegments`
pub struct AttrSizedOperandSegments;

/// `AttrSizedResultSegments`
pub struct AttrSizedResultSegments;

impl ContextConstraint<()> for AttrSizedOperandSegments {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (): ()) -> Result<(), String> {
        sizes(ssa, op, Part::Operands, "operandSegmentSizes", "operand")
    }
}

impl ContextConstraint<()> for AttrSizedResultSegments {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (): ()) -> Result<(), String> {
        sizes(ssa, op, Part::Results, "resultSegmentSizes", "result")
    }
}

fn sizes(ssa: &StaticSingleAssignment<'_>, op: OpId, part: Part, attr: &str, what: &str) -> Result<(), String> {
    let n = ssa.op(op).data();
    let itn = ssa.cfg().interners();
    let Some(AttrData::DenseArray { values: vals, .. }) = n.prop_or_attr(itn, attr).map(|a| itn.attr_data(a)) else {
        return Err(format!("requires dense i32 array attribute '{attr}'"));
    };
    let groups = n.group_sizes(part).len();
    if vals.len() != groups {
        return Err(format!("'{attr}' attribute for specifying {what} segments must have {groups} elements, but got {}", vals.len()));
    }
    if let Some(v) = vals.iter().find(|v| **v < 0) {
        return Err(format!("'{attr}' attribute cannot have negative elements, but got {v}"));
    }
    let total: i64 = vals.iter().sum();
    let count = match part {
        Part::Results => n.results().len(),
        _ => n.operands().len(),
    };
    if usize::try_from(total).ok() != Some(count) {
        return Err(format!("{what} count ({count}) does not match with the total size ({total}) specified in attribute '{attr}'"));
    }
    Ok(())
}
