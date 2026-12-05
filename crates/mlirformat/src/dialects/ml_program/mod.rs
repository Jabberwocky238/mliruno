//! The `ml_program` dialect, as upstream's `MLProgramOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use mlirformat::mlir;
use mlirformat::Attribute;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::Str;
use mlirformat::Type;
use mlirformat::ValueId;
use mlirformat::__Vec as Vec;

mod func;
pub use func::*;
mod global;
pub use global::*;
mod global_load;
pub use global_load::*;
mod global_load_const;
pub use global_load_const::*;
mod global_load_graph;
pub use global_load_graph::*;
mod global_store;
pub use global_store::*;
mod global_store_graph;
pub use global_store_graph::*;
mod output;
pub use output::*;
mod r#return;
pub use r#return::*;
mod subgraph;
pub use subgraph::*;
mod token;
pub use token::*;

/// The `ml_program` dialect.
#[mlir::dialect(
    "ml_program",
    ops = [
        FuncOp<'a>,
        GlobalLoadConstOp<'a>,
        GlobalLoadGraphOp<'a>,
        GlobalLoadOp<'a>,
        GlobalOp<'a>,
        GlobalStoreGraphOp<'a>,
        GlobalStoreOp<'a>,
        OutputOp<'a>,
        ReturnOp<'a>,
        SubgraphOp<'a>,
        TokenOp<'a>
    ],
    interfaces = [
        SymbolOpInterface(
            FuncOp,
            GlobalOp,
            SubgraphOp
        ),
        CallableOpInterface(
            FuncOp,
            SubgraphOp
        ),
        FunctionOpInterface(
            FuncOp,
            SubgraphOp
        )
    ]
)]
pub enum MlProgramDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ml_program_combined_0 {
            input: r#"ml_program.global private mutable @global(dense<0> : tensor<i64>) : tensor<i64>

func.func @global_load_store() -> i64 {
  %c127 = arith.constant 127 : i64
  %0 = ml_program.global_load @global : tensor<i64>
  %extracted = tensor.extract %0[] : tensor<i64>
  %1 = arith.muli %extracted, %c127 : i64
  %inserted = tensor.insert %1 into %0[] : tensor<i64>
  ml_program.global_store @global = %inserted : tensor<i64>
  return %1 : i64
}
"#,
            custom: r#"module {
  ml_program.global private mutable @global(dense<0> : tensor<i64>) : tensor<i64>
  func.func @global_load_store() -> i64 {
    %c127_i64 = arith.constant 127 : i64
    %global = ml_program.global_load @global : tensor<i64>
    %extracted = tensor.extract %global[] : tensor<i64>
    %0 = arith.muli %extracted, %c127_i64 : i64
    %inserted = tensor.insert %0 into %global[] : tensor<i64>
    ml_program.global_store @global = %inserted : tensor<i64>
    return %0 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "global", sym_visibility = "private", type = tensor<i64>, value = dense<0> : tensor<i64>}> : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "global_load_store"}> ({
    %0 = "arith.constant"() <{value = 127 : i64}> : () -> i64
    %1 = "ml_program.global_load"() <{global = @global}> : () -> tensor<i64>
    %2 = "tensor.extract"(%1) : (tensor<i64>) -> i64
    %3 = "arith.muli"(%2, %0) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    %4 = "tensor.insert"(%3, %1) : (i64, tensor<i64>) -> tensor<i64>
    "ml_program.global_store"(%4) <{global = @global}> : (tensor<i64>) -> ()
    "func.return"(%3) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ml_program_combined_1 {
            input: r#"ml_program.global private mutable @global(dense<0> : tensor<i64>) : tensor<i64>

func.func @raw_hazard() -> i64 {
  %c127 = arith.constant 127 : i64
  %0 = ml_program.global_load @global : tensor<i64>
  %1 = ml_program.global_load @global : tensor<i64>
  %inserted = tensor.insert %c127 into %0[] : tensor<i64>
  %extracted = tensor.extract %1[] : tensor<i64>
  ml_program.global_store @global = %inserted : tensor<i64>
  return %extracted : i64
}
"#,
            custom: r#"module {
  ml_program.global private mutable @global(dense<0> : tensor<i64>) : tensor<i64>
  func.func @raw_hazard() -> i64 {
    %c127_i64 = arith.constant 127 : i64
    %global = ml_program.global_load @global : tensor<i64>
    %global_0 = ml_program.global_load @global : tensor<i64>
    %inserted = tensor.insert %c127_i64 into %global[] : tensor<i64>
    %extracted = tensor.extract %global_0[] : tensor<i64>
    ml_program.global_store @global = %inserted : tensor<i64>
    return %extracted : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "global", sym_visibility = "private", type = tensor<i64>, value = dense<0> : tensor<i64>}> : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "raw_hazard"}> ({
    %0 = "arith.constant"() <{value = 127 : i64}> : () -> i64
    %1 = "ml_program.global_load"() <{global = @global}> : () -> tensor<i64>
    %2 = "ml_program.global_load"() <{global = @global}> : () -> tensor<i64>
    %3 = "tensor.insert"(%0, %1) : (i64, tensor<i64>) -> tensor<i64>
    %4 = "tensor.extract"(%2) : (tensor<i64>) -> i64
    "ml_program.global_store"(%3) <{global = @global}> : (tensor<i64>) -> ()
    "func.return"(%4) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ml_program_combined_2 {
            input: r#"ml_program.global private mutable @"state_tensor"(dense<0.0> : tensor<4x75xf32>) : tensor<4x75xf32>

func.func @global_load_store_tensor() -> tensor<4x75xf32> {
  %c0 = arith.constant 0 : index
  %cst_val = arith.constant 1.0 : f32
  %initial_state = ml_program.global_load @"state_tensor" : tensor<4x75xf32>
  %val = tensor.extract %initial_state[%c0, %c0] : tensor<4x75xf32>
  %next_val = arith.addf %val, %cst_val : f32
  %updated_tensor = tensor.insert %next_val into %initial_state[%c0, %c0] : tensor<4x75xf32>
  ml_program.global_store @"state_tensor" = %updated_tensor : tensor<4x75xf32>
  return %updated_tensor : tensor<4x75xf32>
}
"#,
            custom: r#"module {
  ml_program.global private mutable @state_tensor(dense<0.000000e+00> : tensor<4x75xf32>) : tensor<4x75xf32>
  func.func @global_load_store_tensor() -> tensor<4x75xf32> {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 1.000000e+00 : f32
    %state_tensor = ml_program.global_load @state_tensor : tensor<4x75xf32>
    %extracted = tensor.extract %state_tensor[%c0, %c0] : tensor<4x75xf32>
    %0 = arith.addf %extracted, %cst : f32
    %inserted = tensor.insert %0 into %state_tensor[%c0, %c0] : tensor<4x75xf32>
    ml_program.global_store @state_tensor = %inserted : tensor<4x75xf32>
    return %inserted : tensor<4x75xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "state_tensor", sym_visibility = "private", type = tensor<4x75xf32>, value = dense<0.000000e+00> : tensor<4x75xf32>}> : () -> ()
  "func.func"() <{function_type = () -> tensor<4x75xf32>, sym_name = "global_load_store_tensor"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %2 = "ml_program.global_load"() <{global = @state_tensor}> : () -> tensor<4x75xf32>
    %3 = "tensor.extract"(%2, %0, %0) : (tensor<4x75xf32>, index, index) -> f32
    %4 = "arith.addf"(%3, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %5 = "tensor.insert"(%4, %2, %0, %0) : (f32, tensor<4x75xf32>, index, index) -> tensor<4x75xf32>
    "ml_program.global_store"(%5) <{global = @state_tensor}> : (tensor<4x75xf32>) -> ()
    "func.return"(%5) : (tensor<4x75xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ml_program_dialect_cover_0 {
            input: r#"// Verifies that regions with operations from the ml_program dialect can
// be inlined.

ml_program.global private @global(dense<4> : tensor<4xi32>) : tensor<4xi32>

func.func @inline_into() -> tensor<4xi32> {
  %0 = call @inline_from() : () -> tensor<4xi32>
  return %0 : tensor<4xi32>
}

func.func @inline_from() -> tensor<4xi32> {
  %0 = ml_program.global_load_const @global : tensor<4xi32>
  return %0 : tensor<4xi32>
}
"#,
            custom: r#"module {
  ml_program.global private @global(dense<4> : tensor<4xi32>) : tensor<4xi32>
  func.func @inline_into() -> tensor<4xi32> {
    %0 = call @inline_from() : () -> tensor<4xi32>
    return %0 : tensor<4xi32>
  }
  func.func @inline_from() -> tensor<4xi32> {
    %global = ml_program.global_load_const @global : tensor<4xi32>
    return %global : tensor<4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.global"() <{sym_name = "global", sym_visibility = "private", type = tensor<4xi32>, value = dense<4> : tensor<4xi32>}> : () -> ()
  "func.func"() <{function_type = () -> tensor<4xi32>, sym_name = "inline_into"}> ({
    %1 = "func.call"() <{callee = @inline_from}> : () -> tensor<4xi32>
    "func.return"(%1) : (tensor<4xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> tensor<4xi32>, sym_name = "inline_from"}> ({
    %0 = "ml_program.global_load_const"() <{global = @global}> : () -> tensor<4xi32>
    "func.return"(%0) : (tensor<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ml_program_dialect_cover_1 {
            input: r#"ml_program.global private mutable @global_mutable_undef : tensor<?xi32>
ml_program.subgraph @global_load_store_tokens() -> (tensor<?xi32>, !ml_program.token) {
  %token1 = ml_program.token
  %0, %token2 = ml_program.global_load_graph @global_mutable_undef
      ordering(() -> !ml_program.token) : tensor<?xi32>
  %token3 = ml_program.global_store_graph @global_mutable_undef = %0
      ordering(%token1, %token2 -> !ml_program.token) : tensor<?xi32>
  %token4 = ml_program.global_store_graph @global_mutable_undef = %0
      ordering(%token3 -> !ml_program.token) : tensor<?xi32>

  ml_program.output %0, %token3 : tensor<?xi32>, !ml_program.token
}

ml_program.global private @global_same_type(dense<4> : tensor<4xi32>) : tensor<4xi32>
ml_program.func @global_load_const() -> tensor<4xi32> {
  %0 = ml_program.global_load_const @global_same_type : tensor<4xi32>
  ml_program.return %0 : tensor<4xi32>
}
"#,
            custom: r#"module {
  ml_program.global private mutable @global_mutable_undef : tensor<?xi32>
  ml_program.subgraph @global_load_store_tokens() -> (tensor<?xi32>, !ml_program.token) {
    %0 = ml_program.token
    %result, %produceToken = ml_program.global_load_graph @global_mutable_undef ordering(() -> !ml_program.token) : tensor<?xi32>
    %1 = ml_program.global_store_graph @global_mutable_undef = %result ordering(%0, %produceToken -> !ml_program.token) : tensor<?xi32>
    %2 = ml_program.global_store_graph @global_mutable_undef = %result ordering(%1 -> !ml_program.token) : tensor<?xi32>
    ml_program.output %result, %1 : tensor<?xi32>, !ml_program.token
  }
  ml_program.global private @global_same_type(dense<4> : tensor<4xi32>) : tensor<4xi32>
  ml_program.func @global_load_const() -> tensor<4xi32> {
    %global_same_type = ml_program.global_load_const @global_same_type : tensor<4xi32>
    ml_program.return %global_same_type : tensor<4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "global_mutable_undef", sym_visibility = "private", type = tensor<?xi32>}> : () -> ()
  "ml_program.subgraph"() <{function_type = () -> (tensor<?xi32>, !ml_program.token), sym_name = "global_load_store_tokens"}> ({
    %1 = "ml_program.token"() : () -> !ml_program.token
    %2:2 = "ml_program.global_load_graph"() <{global = @global_mutable_undef}> : () -> (tensor<?xi32>, !ml_program.token)
    %3 = "ml_program.global_store_graph"(%2#0, %1, %2#1) <{global = @global_mutable_undef}> : (tensor<?xi32>, !ml_program.token, !ml_program.token) -> !ml_program.token
    %4 = "ml_program.global_store_graph"(%2#0, %3) <{global = @global_mutable_undef}> : (tensor<?xi32>, !ml_program.token) -> !ml_program.token
    "ml_program.output"(%2#0, %3) : (tensor<?xi32>, !ml_program.token) -> ()
  }) : () -> ()
  "ml_program.global"() <{sym_name = "global_same_type", sym_visibility = "private", type = tensor<4xi32>, value = dense<4> : tensor<4xi32>}> : () -> ()
  "ml_program.func"() <{function_type = () -> tensor<4xi32>, sym_name = "global_load_const"}> ({
    %0 = "ml_program.global_load_const"() <{global = @global_same_type}> : () -> tensor<4xi32>
    "ml_program.return"(%0) : (tensor<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify ml_program_rule_cover_0 {
            input: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "global_mutable_undef", sym_visibility = "private", type = tensor<?xi32>}> : () -> ()
  "ml_program.subgraph"() <{function_type = () -> (tensor<?xi32>, !ml_program.token), sym_name = "global_load_store_tokens"}> ({
    %1 = "ml_program.token"() : () -> !ml_program.token
    %2:2 = "ml_program.global_load_graph"() <{global = @global_mutable_undef}> : () -> (tensor<?xi32>, !ml_program.token)
    %3 = "ml_program.global_store_graph"(%2#0, %1, %2#1) <{global = @global_mutable_undef}> : (tensor<?xi32>, !ml_program.token, !ml_program.token) -> !ml_program.token
    %4 = "ml_program.global_store_graph"(%2#0, %3) <{global = @global_mutable_undef}> : (tensor<?xi32>, !ml_program.token) -> !ml_program.token
  }) : () -> ()
  "ml_program.global"() <{sym_name = "global_same_type", sym_visibility = "private", type = tensor<4xi32>, value = dense<4> : tensor<4xi32>}> : () -> ()
  "ml_program.func"() <{function_type = () -> tensor<4xi32>, sym_name = "global_load_const"}> ({
    %0 = "ml_program.global_load_const"() <{global = @global_same_type}> : () -> tensor<4xi32>
    "ml_program.return"(%0) : (tensor<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has %3 = "ml_program.global_store_graph"(%1#0, %2) <{global = @global_mutable_undef}> : (tensor<?xi32>, !ml_program.token) -> !ml_program.token"#,
        }
        reject_verify ml_program_rule_cover_1 {
            input: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "global_mutable_undef", sym_visibility = "private", type = tensor<?xi32>}> : () -> ()
  "ml_program.output"(%2#0, %3) : (tensor<?xi32>, !ml_program.token) -> ()
  "ml_program.subgraph"() <{function_type = () -> (tensor<?xi32>, !ml_program.token), sym_name = "global_load_store_tokens"}> ({
    %1 = "ml_program.token"() : () -> !ml_program.token
    %2:2 = "ml_program.global_load_graph"() <{global = @global_mutable_undef}> : () -> (tensor<?xi32>, !ml_program.token)
    %3 = "ml_program.global_store_graph"(%2#0, %1, %2#1) <{global = @global_mutable_undef}> : (tensor<?xi32>, !ml_program.token, !ml_program.token) -> !ml_program.token
    %4 = "ml_program.global_store_graph"(%2#0, %3) <{global = @global_mutable_undef}> : (tensor<?xi32>, !ml_program.token) -> !ml_program.token
  }) : () -> ()
  "ml_program.global"() <{sym_name = "global_same_type", sym_visibility = "private", type = tensor<4xi32>, value = dense<4> : tensor<4xi32>}> : () -> ()
  "ml_program.func"() <{function_type = () -> tensor<4xi32>, sym_name = "global_load_const"}> ({
    %0 = "ml_program.global_load_const"() <{global = @global_same_type}> : () -> tensor<4xi32>
    "ml_program.return"(%0) : (tensor<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'ml_program.output' op expects parent op 'ml_program.subgraph'"#,
        }
        reject_verify ml_program_rule_cover_2 {
            input: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "global_mutable_undef", sym_visibility = "private", type = tensor<?xi32>}> : () -> ()
  "ml_program.subgraph"() <{function_type = () -> (tensor<?xi32>, !ml_program.token), sym_name = "global_load_store_tokens"}> ({
    %1 = "ml_program.token"() : () -> !ml_program.token
    %2:2 = "ml_program.global_load_graph"() <{global = @global_mutable_undef}> : () -> (tensor<?xi32>, !ml_program.token)
    %3 = "ml_program.global_store_graph"(%2#0, %1, %2#1) <{global = @global_mutable_undef}> : (tensor<?xi32>, !ml_program.token, !ml_program.token) -> !ml_program.token
    %4 = "ml_program.global_store_graph"(%2#0, %3) <{global = @global_mutable_undef}> : (tensor<?xi32>, !ml_program.token) -> !ml_program.token
    "ml_program.output"(%2#0, %3) : (tensor<?xi32>, !ml_program.token) -> ()
  }) : () -> ()
  "ml_program.global"() <{sym_name = "global_same_type", sym_visibility = "private", type = tensor<4xi32>, value = dense<4> : tensor<4xi32>}> : () -> ()
  "ml_program.func"() <{function_type = () -> tensor<4xi32>, sym_name = "global_load_const"}> ({
    %0 = "ml_program.global_load_const"() <{global = @global_same_type}> : () -> tensor<4xi32>
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has %0 = "ml_program.global_load_const"() <{global = @global_same_type}> : () -> tensor<4xi32>"#,
        }
        reject_verify ml_program_rule_cover_3 {
            input: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "global_mutable_undef", sym_visibility = "private", type = tensor<?xi32>}> : () -> ()
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "ml_program.subgraph"() <{function_type = () -> (tensor<?xi32>, !ml_program.token), sym_name = "global_load_store_tokens"}> ({
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %1 = "ml_program.token"() : () -> !ml_program.token
    %2:2 = "ml_program.global_load_graph"() <{global = @global_mutable_undef}> : () -> (tensor<?xi32>, !ml_program.token)
    %3 = "ml_program.global_store_graph"(%2#0, %1, %2#1) <{global = @global_mutable_undef}> : (tensor<?xi32>, !ml_program.token, !ml_program.token) -> !ml_program.token
    %4 = "ml_program.global_store_graph"(%2#0, %3) <{global = @global_mutable_undef}> : (tensor<?xi32>, !ml_program.token) -> !ml_program.token
    "ml_program.output"(%2#0, %3) : (tensor<?xi32>, !ml_program.token) -> ()
  }) : () -> ()
  "ml_program.global"() <{sym_name = "global_same_type", sym_visibility = "private", type = tensor<4xi32>, value = dense<4> : tensor<4xi32>}> : () -> ()
  "ml_program.func"() <{function_type = () -> tensor<4xi32>, sym_name = "global_load_const"}> ({
    %0 = "ml_program.global_load_const"() <{global = @global_same_type}> : () -> tensor<4xi32>
    "ml_program.return"(%0) : (tensor<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        reject_verify ml_program_rule_cover_4 {
            input: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "global_mutable_undef", sym_visibility = "private", type = tensor<?xi32>}> : () -> ()
  "ml_program.subgraph"() <{function_type = () -> (tensor<?xi32>, !ml_program.token), sym_name = "global_load_store_tokens"}> ({
    %1 = "ml_program.token"() : () -> !ml_program.token
    %2:2 = "ml_program.global_load_graph"() <{global = @global_mutable_undef}> : () -> (tensor<?xi32>, !ml_program.token)
    %3 = "ml_program.global_store_graph"(%2#0, %1, %2#1) <{global = @global_mutable_undef}> : (tensor<?xi32>, !ml_program.token, !ml_program.token) -> !ml_program.token
    %4 = "ml_program.global_store_graph"(%2#0, %3) <{global = @global_mutable_undef}> : (tensor<?xi32>, !ml_program.token) -> !ml_program.token
    "ml_program.output"(%2#0, %3) : (tensor<?xi32>, !ml_program.token) -> ()
  }) : () -> ()
  "ml_program.global"() <{sym_name = "global_same_type", sym_visibility = "private", type = tensor<4xi32>, value = dense<4> : tensor<4xi32>}> : () -> ()
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "ml_program.func"() <{function_type = () -> tensor<4xi32>, sym_name = "global_load_const"}> ({
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %0 = "ml_program.global_load_const"() <{global = @global_same_type}> : () -> tensor<4xi32>
    "ml_program.return"(%0) : (tensor<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        accept ml_program_dialect_cover_2 {
            input: r#"!rich_t = tensor<i64>
ml_program.global private mutable @g(dense<0> : tensor<i64>) : tensor<i64>
func.func @rich(%rich_c: i1, %x: !rich_t) {
  cf.cond_br %rich_c, ^bb1, ^bb2
^bb1:
  scf.execute_region {
    scf.execute_region {
      %0 = ml_program.global_load @g : tensor<i64>
      ml_program.global_store @g = %x : !rich_t
      scf.yield
    }
    scf.yield
  }
  cf.br ^bb2
^bb2:
  return
}
"#,
            custom: r#"module {
  ml_program.global private mutable @g(dense<0> : tensor<i64>) : tensor<i64>
  func.func @rich(%arg0: i1, %arg1: tensor<i64>) {
    cf.cond_br %arg0, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    scf.execute_region {
      scf.execute_region {
        %g = ml_program.global_load @g : tensor<i64>
        ml_program.global_store @g = %arg1 : tensor<i64>
        scf.yield
      }
      scf.yield
    }
    cf.br ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "g", sym_visibility = "private", type = tensor<i64>, value = dense<0> : tensor<i64>}> : () -> ()
  "func.func"() <{function_type = (i1, tensor<i64>) -> (), sym_name = "rich"}> ({
  ^bb0(%arg0: i1, %arg1: tensor<i64>):
    "cf.cond_br"(%arg0)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    "scf.execute_region"() ({
      "scf.execute_region"() ({
        %0 = "ml_program.global_load"() <{global = @g}> : () -> tensor<i64>
        "ml_program.global_store"(%arg1) <{global = @g}> : (tensor<i64>) -> ()
        "scf.yield"() : () -> ()
      }) : () -> ()
      "scf.yield"() : () -> ()
    }) : () -> ()
    "cf.br"()[^bb2] : () -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb1
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
