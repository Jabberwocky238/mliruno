//! `AttrSizedOperandSegments` / `AttrSizedResultSegments`（上游 `OpDefinition.cpp` 的 `verifyOperandSizeAttr` / `verifyResultSizeAttr`）：
//! `operandSegmentSizes` / `resultSegmentSizes` 的项数等于分组数，各项之和等于操作数 / 结果个数。报错同上游。

use alloc::{format, string::String, vec::Vec};

use mlircontext::{Attribute, Context, OpId, Part};

use super::Constraint;
use crate::SsaCfg;

/// `AttrSizedOperandSegments`
pub struct AttrSizedOperandSegments;

/// `AttrSizedResultSegments`
pub struct AttrSizedResultSegments;

impl Constraint<()> for AttrSizedOperandSegments {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (): ()) -> Result<(), String> {
        sizes(ssa, op, Part::Operands, "operandSegmentSizes", "operand")
    }
}

impl Constraint<()> for AttrSizedResultSegments {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (): ()) -> Result<(), String> {
        sizes(ssa, op, Part::Results, "resultSegmentSizes", "result")
    }
}

fn sizes(ssa: &SsaCfg<'_>, op: OpId, part: Part, attr: &str, what: &str) -> Result<(), String> {
    let n = ssa.op(op).data();
    let Some(a) = n.props().iter().chain(n.attrs().iter()).find(|a| &*a.name == attr) else {
        return Err(format!("requires dense i32 array attribute '{attr}'"));
    };
    let Some(Attribute::DenseArray { values, .. }) = &a.value else {
        return Err(format!("requires dense i32 array attribute '{attr}'"));
    };
    let vals: Vec<i64> = values.iter().filter_map(|v| v.parse::<i64>().ok()).collect();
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
