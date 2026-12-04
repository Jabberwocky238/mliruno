#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.apply_registered_pass`: Applies the specified registered pass or pass pipeline
///
/// This transform applies the specified pass or pass pipeline to the targeted
/// ops. The name of the pass/pipeline is specified as a string attribute, as
/// set during pass/pipeline registration.
///
/// Optionally, pass options may be specified via a DictionaryAttr. This
/// dictionary is converted to a string -- formatted `key=value ...` -- which
/// is expected to be in the exact format used by the pass on the commandline.
/// Values are either attributes or (SSA-values of) Transform Dialect params.
/// For example:
///
/// ```mlir
/// transform.apply_registered_pass "canonicalize"
///     with options = { "top-down" = false,
///                      "max-iterations" = %max_iter,
///                      "test-convergence" = true,
///                      "max-num-rewrites" = %max_rewrites }
///     to %module
/// : (!transform.any_param, !transform.any_param, !transform.any_op) -> !transform.any_op
/// ```
///
/// Options' values which are `ArrayAttr`s are converted to comma-separated
/// lists of options. Likewise for params which associate multiple values.
///
/// This op first looks for a pass pipeline with the specified name. If no such
/// pipeline exists, it looks for a pass with the specified name. If no such
/// pass exists either, this op fails definitely.
///
/// This transform consumes the target handle and produces a new handle that is
/// mapped to the same op. Passes are not allowed to remove/modify the operation
/// that they operate on, so the target op is guaranteed to still exist. The
/// target handle is invalidated because a pass may arbitrarily modify the body
/// of targeted ops.
#[mlir::op("transform.apply_registered_pass", format = "$pass_name (`with` `options` `=` custom<ApplyRegisteredPassOptions>($options, $dynamic_options)^)? `to` $target attr-dict `:` functional-type($target $dynamic_options, $result)", results(result), effects(custom), ods("pass_name" = C::Str))]
pub struct ApplyRegisteredPassOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(dynamic_options_ty)]
    pub dynamic_options: Vec<ValueId>,
    pub pass_name: Attribute<'a>,
    #[attr(default = "{}")]
    pub options: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub dynamic_options_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}
