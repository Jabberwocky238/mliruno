use alloc::string::{String, ToString};

use crate::{Invalid, VerifyCx};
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
    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// `checkRecipe` of `acc.private` / `acc.firstprivate` / `acc.reduction` (no type upstream
    /// is a `MappableType`, which would need none)
    pub(super) fn recipe(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        let Some(what) = op.name.strip_prefix("acc.").filter(|n| matches!(*n, "private" | "firstprivate" | "reduction")) else { return Ok(()) };
        let Some(r) = crate::op::prop(op, "recipe") else { return Err(alloc::format!("recipe expected for {what}")) };
        let Attribute::SymbolRef(names) = r else { return Ok(()) };
        let name = names.last().map_or("", |n| n.trim_matches('"'));
        let want = alloc::format!("acc.{what}.recipe");
        if v.ir().is_some() && !v.nearest_symbol(name).is_some_and(|d| *d.name == *want) {
            return Err(alloc::format!("expected symbol reference {r} to point to a {what} declaration"));
        }
        Ok(())
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        Self::recipe(v, op)?;
        
        let why = match &*op.name {
            "acc.host_data" => "at least one operand must appear on the host_data operation",
            "acc.enter_data" => "at least one operand must be present in dataOperands on the enter data operation",
            "acc.exit_data" => "at least one operand must be present in dataOperands on the exit data operation",
            "acc.declare" | "acc.declare_enter" => "at least one operand must appear on the declare operation",
            "acc.declare_exit" if v.ssa().spec(op).operands.iter().position(|g| g.name == "token").map(|k| v.ssa().operand_group(op, k).len()) == Some(0) => "at least one operand must appear on the declare operation",
            "acc.update" => "at least one value must be present in dataOperands",
            _ => return Ok(()),
        };
        match v.ssa().spec(op).operands.iter().position(|g| g.name == "data_clause_operands").map(|k| v.ssa().operand_group(op, k).len()) {
            Some(0) => Err(why.into()),
            _ => Ok(()),
        }
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl DialectRules for Acc {
    #[inline]
    fn namespace(&self) -> &str {
        "acc"
    }

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}

impl crate::VerifyDialect for super::AccDialect<'_> {
    fn verify_attr<'a, O: crate::Registry<'a>>(_v: &crate::VerifyCx<'_, 'a, O>, a: &Attribute<'_>) -> Result<(), Invalid> {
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
