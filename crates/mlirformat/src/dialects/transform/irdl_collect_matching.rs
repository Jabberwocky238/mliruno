#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.irdl.collect_matching`: Finds ops that match the IRDL definition without registering them.
#[mlir::op(
    "transform.irdl.collect_matching",
    format = "`in` $root `:` functional-type($root, $matched) attr-dict-with-keyword $body",
    results(matched),
    traits(NoTerminator)
)]
pub struct IRDLCollectMatchingOp<'a> {
    #[slot(root_ty)]
    pub root: ValueId,
    pub body: RegionId,
    pub root_ty: Type<'a>,
    pub matched: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept irdl_collect_matching_hand {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.irdl.collect_matching in %arg0 : (!transform.any_op) -> (!transform.any_op){
    ^bb0(%arg1: !transform.any_op):
      irdl.dialect @test {
        irdl.operation @whatever {
          %0 = irdl.is i32
          irdl.operands(x: %0)
        }
      }
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.irdl.collect_matching in %arg0 : (!transform.any_op) -> !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      irdl.dialect @test {
        irdl.operation @whatever {
          %1 = irdl.is i32 
          irdl.operands(x: %1)
        }
      }
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.irdl.collect_matching"(%arg0) ({
    ^bb0(%arg1: !transform.any_op):
      "irdl.dialect"() <{sym_name = "test"}> ({
        "irdl.operation"() <{sym_name = "whatever"}> ({
          %1 = "irdl.is"() <{expected = i32}> : () -> !irdl.attribute
          "irdl.operands"(%1) <{names = ["x"], variadicity = #irdl<variadicity_array[single]>}> : (!irdl.attribute) -> ()
        }) : () -> ()
      }) : () -> ()
    }) : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
