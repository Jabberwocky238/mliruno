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
/// `%block_dim_x` and the like: the op's name without `gpu.`, and its dimension
pub(super) fn index_names(name: &str, dimension: Option<&Attribute<'_>>) -> AsmNamed {
    let dim = dimension.map(|a| format!("{a}")).unwrap_or_default();
    let dim = dim.trim_end_matches('>').rsplit([' ', '<']).next().unwrap_or("");
    vec![Some(format!("{}_{dim}", name.strip_prefix("gpu.").unwrap_or(name)))]
}
