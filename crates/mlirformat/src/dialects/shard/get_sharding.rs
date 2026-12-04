#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.get_sharding`: Get the sharding of the given tensor.
///
/// This operation returns the sharding of the given tensor as a Sharding.
#[mlir::op(
    "shard.get_sharding",
    format = "$source attr-dict `:` type($source) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [K::Tensor]),
    types(
        "source" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::Dialect("shard.sharding")
    )
)]
pub struct GetShardingOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    #[dtype(is = "!shard.sharding")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_sharding_upstream {
            input: r#"func.func @grid_get_sharding(%arg0 : tensor<4x8xf32>) -> !shard.sharding {
  %0 = shard.get_sharding %arg0 : tensor<4x8xf32> -> !shard.sharding
  return %0 : !shard.sharding
}
"#,
            custom: r#"module {
  func.func @grid_get_sharding(%arg0: tensor<4x8xf32>) -> !shard.sharding {
    %0 = shard.get_sharding %arg0 : tensor<4x8xf32> -> !shard.sharding
    return %0 : !shard.sharding
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x8xf32>) -> !shard.sharding, sym_name = "grid_get_sharding"}> ({
  ^bb0(%arg0: tensor<4x8xf32>):
    %0 = "shard.get_sharding"(%arg0) : (tensor<4x8xf32>) -> !shard.sharding
    "func.return"(%0) : (!shard.sharding) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
