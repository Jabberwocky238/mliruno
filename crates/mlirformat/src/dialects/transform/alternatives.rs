#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.alternatives`: Attempts sequences of transforms until one succeeds
///
/// This op may have an arbitrary number of regions, each of which represents a
/// sequence of transform operations to be applied to the same payload IR. The
/// regions are visited in order of appearance, and transforms in them are
/// applied in their respective order of appearance. If one of these transforms
/// fails to apply, the remaining ops in the same region are skipped an the next
/// region is attempted. If all transformations in a region succeed, the
/// remaining regions are skipped and the entire "alternatives" transformation
/// succeeds. If all regions contained a failing transformation, the entire
/// "alternatives" transformation fails.
///
/// It is up to the nested operations to define which errors are "recoverable"
/// (or "silenceable") and allow another alternatives to be attempted, and which
/// errors should be propagated without attempting the other alternatives.
///
/// The single operand of this operation is the scope in which the alternative
/// transformation sequences are attempted, that is, an operation in the payload
/// IR that contains all the other operations that may be modified by the
/// transformations. The scope operation must be isolated from above. There is
/// no check that the transforms are indeed scoped as their "apply" methods can
/// be arbitrarily complex. Therefore it is the responsibility of the user to
/// ensure that the transforms are scoped correctly, or to produce an
/// irrecoverable error and thus abort the execution without attempting the
/// remaining alternatives. Note that the payload IR outside of the given scope
/// is not necessarily in the valid state, or even accessible to the
/// transformation.
///
/// The changes to the IR within the scope performed by transforms in the failed
/// alternative region are reverted before attempting the next region.
/// Practically, this is achieved by cloning the scope. Therefore it is advised
/// to limit the scope as much as possible and place the most likely
/// alternatives early in the region list. The operation is also isolated from
/// above and requires rediscovering the operations within the given scope to
/// avoid additional handle invalidation. The latter restriction may be lifted
/// in the future.
///
/// Each of the regions may yield transform IR handles. The handles of the first
/// successful alternative region are returned as the results of the
/// "alternatives" op. Therefore, each alternative region must yield the same
/// number of results, which should also match the number and the types of the
/// "alternatives" op results.
///
/// Remark: this op allows one to implement a simple "try" construct as follows:
///
/// ```mlir
/// %result = transform.alternatives %scope {
/// ^bb0(%arg0: !transform.any_op):
///   // Try a fallible transformation.
///   %0 = transform.fallible %arg0 // ...
///   // If succeeded, yield the the result of the transformation.
///   transform.yield %0 : !transform.any_op
/// }, {
/// ^bb0(%arg0: !transform.any_op):
///   // Otherwise, the second alternative is tried and it always succeeds by
///   // returning the original handle.
///   transform.yield %arg0 : !transform.any_op
/// }
/// ```
#[mlir::op(
    "transform.alternatives",
    format = "($scope^ `:` type($scope))? (`->` type($results)^)? attr-dict-with-keyword $alternatives",
    results(results),
    traits(
        IsIsolatedFromAbove,
        PossibleTopLevelTransformOpTrait,
        SingleBlock,
        SingleBlockImplicitTerminator = YieldOp
    ),
    effects(custom)
)]
pub struct AlternativesOp<'a> {
    #[slot(scope_ty)]
    pub scope: Vec<ValueId>,
    pub alternatives: Vec<RegionId>,
    pub scope_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept alternatives_hand {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    transform.alternatives %arg0 : !transform.any_op {
    ^bb0(%a: !transform.any_op):
      transform.yield
    }, {
    ^bb0(%b: !transform.any_op):
      transform.yield
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    transform.alternatives %arg0 : !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
    }, {
    ^bb0(%arg1: !transform.any_op):
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.alternatives"(%arg0) ({
    ^bb0(%arg2: !transform.any_op):
      "transform.yield"() : () -> ()
    }, {
    ^bb0(%arg1: !transform.any_op):
      "transform.yield"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept alternatives_variant5_hand_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.alternatives %arg0 : !transform.any_op -> !transform.any_op {
    ^bb0(%a: !transform.any_op):
      transform.yield %a : !transform.any_op
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.alternatives %arg0 : !transform.any_op -> !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      transform.yield %arg1 : !transform.any_op
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.alternatives"(%arg0) ({
    ^bb0(%arg1: !transform.any_op):
      "transform.yield"(%arg1) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
