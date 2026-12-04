use alloc::string::{String, ToString};

use crate::{DialectRules, Invalid, Operation, VerifyCx};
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
    /// `checkRecipe` of `acc.private` / `acc.firstprivate` / `acc.reduction` (no type upstream
    /// is a `MappableType`, which would need none)
    fn recipe(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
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

    fn why(v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), String> {
        Self::recipe(v, op)?;
        match &*op.name {
            "acc.gpu_shared_memory" => {
                let int = |n: &str| match crate::op::prop(op, n) {
                    Some(Attribute::Int { lit, .. }) => lit.trim().parse::<i64>().ok(),
                    _ => None,
                };
                if int("num_copies").is_some_and(|k| k <= 0) {
                    return Err("num_copies must be positive".into());
                }
                if int("static_upper_bound_bytes").is_some_and(|k| k <= 0) {
                    return Err("static_upper_bound_bytes must be positive".into());
                }
                if crate::op::has_prop(op, "dynamic_shared_memory_scaling_bytes") != crate::op::has_prop(op, "dynamic_shared_memory_fixed_bytes") {
                    return Err("dynamic_shared_memory_scaling_bytes and dynamic_shared_memory_fixed_bytes must both be present or both be absent".into());
                }
                if let Some(crate::Type::Shaped(s)) = op.ty.results.first()
                    && !s.extras.iter().any(|a| a.to_string().replace(' ', "") == "#gpu.address_space<workgroup>")
                {
                    return Err("result memref must use #gpu.address_space<workgroup>".into());
                }
            }
            "acc.predicate_region" => {
                if let (Some(ir), Some(r)) = (v.ir(), op.regions.first()) {
                    match ir.blocks(*r).first() {
                        None => return Err("region needs to have at least one block".into()),
                        Some(b) if !ir.node(*b).args.is_empty() => return Err("region cannot have any arguments".into()),
                        _ => {}
                    }
                }
                if !v.parents().iter().any(|p| p.name == "acc.compute_region") {
                    return Err("must be nested within an acc.compute_region operation".into());
                }
            }
            "acc.loop" => {
                if let (Some(ir), Some(r)) = (v.ir(), op.regions.first())
                    && let Some(b) = ir.blocks(*r).first()
                    && let Some(y) = ir.node(*b).ops.last()
                    && y.name == "acc.yield"
                    && y.operands.len() != op.results.len()
                {
                    return Err(alloc::format!(
                        "along control flow edge from Operation acc.yield to Operation acc.loop: region branch point has {} operands, but region successor needs {} inputs",
                        y.operands.len(),
                        op.results.len()
                    ));
                }
            }
            _ => {}
        }
        let why = match &*op.name {
            "acc.host_data" => "at least one operand must appear on the host_data operation",
            "acc.enter_data" => "at least one operand must be present in dataOperands on the enter data operation",
            "acc.exit_data" => "at least one operand must be present in dataOperands on the exit data operation",
            "acc.declare" | "acc.declare_enter" => "at least one operand must appear on the declare operation",
            "acc.declare_exit" if crate::op::operand_group(v, op, "token") == Some(0) => "at least one operand must appear on the declare operation",
            "acc.update" => "at least one value must be present in dataOperands",
            _ => return Ok(()),
        };
        match crate::op::operand_group(v, op, "data_clause_operands") {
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

    fn op(&self, v: &VerifyCx<'_, '_>, op: &Operation<'_>) -> Result<(), Invalid> {
        Self::why(v, op).map_err(|why| Invalid::DialectOp { op: op.name.to_string(), why })
    }
}

impl crate::VerifyDialect for super::AccDialect {
    fn verify_attr(&self, _v: &VerifyCx<'_, '_>, a: &Attribute<'_>) -> Result<(), Invalid> {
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
