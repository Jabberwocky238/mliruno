#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use crate::{AsmNamed, Operation};

pub(super) const HEAD: [&str; 2] = ["sym_name", "gpu.kernel"];

/// MLIR's `GPU_IndexOp::getAsmResultNames`: the op's name without `gpu.`, `_`, its dimension
/// (`%thread_id_x`)
pub(super) fn index_names(op: &Operation<'_>) -> AsmNamed {
    let dim = crate::prop(op, "dimension").map(|a| format!("{a}")).unwrap_or_default();
    let dim = dim.trim_end_matches('>').rsplit([' ', '<']).next().unwrap_or("");
    vec![Some(format!("{}_{dim}", op.name.strip_prefix("gpu.").unwrap_or(&op.name)))]
}
