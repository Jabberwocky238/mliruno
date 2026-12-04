use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::{DialectRules, Invalid, Operation, Verifier};
use crate::Attribute;

keywords! {
    enum Processor {
        BlockX = "block_x",
        BlockY = "block_y",
        BlockZ = "block_z",
        ThreadX = "thread_x",
        ThreadY = "thread_y",
        ThreadZ = "thread_z",
        Sequential = "sequential",
    }
}

pub(crate) struct Acc;

impl Acc {
    /// The size of operand group `name` (`dataClauseOperands` or `data_clause_operands`): by
    /// `operandSegmentSizes`, or the op's one variadic group
    fn group(v: &Verifier<'_>, op: &Operation<'_>, name: &str) -> Option<usize> {
        let schema = (v.opt.template(&op.name)?.schema)();
        let fields: Vec<&crate::op::Field> = schema.fields.iter().filter(|f| matches!(f.role, crate::op::Role::Operand { .. })).collect();
        let bare = |n: &str| n.chars().filter(|c| *c != '_').flat_map(char::to_lowercase).collect::<String>();
        let at = fields.iter().position(|f| bare(f.name) == bare(name))?;
        if let Some(sizes) = crate::op::operand_segments(op) {
            return sizes.get(at).copied();
        }
        let fixed = fields.iter().filter(|f| !f.variadic).count();
        match fields.iter().filter(|f| f.variadic).count() {
            1 if fields[at].variadic => op.operands.len().checked_sub(fixed),
            _ => None,
        }
    }

    fn why(v: &Verifier<'_>, op: &Operation<'_>) -> Result<(), String> {
        let why = match &*op.name {
            "acc.host_data" => "at least one operand must appear on the host_data operation",
            "acc.enter_data" => "at least one operand must be present in dataOperands on the enter data operation",
            "acc.exit_data" => "at least one operand must be present in dataOperands on the exit data operation",
            "acc.declare" | "acc.declare_enter" => "at least one operand must appear on the declare operation",
            "acc.declare_exit" if Self::group(v, op, "token") == Some(0) => "at least one operand must appear on the declare operation",
            "acc.update" => "at least one value must be present in dataOperands",
            _ => return Ok(()),
        };
        match Self::group(v, op, "data_clause_operands") {
            Some(0) => Err(why.into()),
            _ => Ok(()),
        }
    }
}

impl DialectRules for Acc {
    #[inline]
    fn namespace(&self) -> &str {
        "acc"
    }

    fn op(&self, v: &Verifier<'_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }

    fn attr(&self, _v: &Verifier<'_>, a: &Attribute<'_>) -> Result<(), Invalid> {
        let Attribute::Extended { ext, .. } = a else { return Ok(()) };
        let Some(dims) = ext.body.as_deref().and_then(|b| b.trim().strip_prefix('<')?.trim_start().strip_prefix("par_dims")?.trim().strip_prefix('[')?.strip_suffix(">")?.trim_end().strip_suffix(']')) else {
            return Ok(());
        };
        match dims.split(',').map(|d| d.trim().trim_matches('"')).find(|d| Processor::try_from(*d).is_err()) {
            Some(_) => Err(Invalid::DialectAttr { attr: a.to_string(), why: "expected one of ::mlir::gpu::Processor enum names".into() }),
            None => Ok(()),
        }
    }

}
