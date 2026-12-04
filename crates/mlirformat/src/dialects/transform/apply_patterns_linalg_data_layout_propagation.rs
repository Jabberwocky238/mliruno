#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collection of patterns to bubble up or down data layout ops across other
/// operations.
#[mlir::op("transform.apply_patterns.linalg.data_layout_propagation", format = "attr-dict")]
pub struct ApplyDataLayoutPropagationPatternsOp<'a> {
    #[attr(default = "false")]
    pub poison_padding: Option<Attribute<'a>>,
}
