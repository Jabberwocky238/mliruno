//! transform 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：用例与报错文字取自上游 Dialect/Transform/ops-invalid.mlir, Dialect/Linalg/transform-ops-invalid.mlir, Dialect/Linalg/match-ops-invalid.mlir, Dialect/Transform/test-tune-extension-invalid.mlir, Dialect/Linalg/transform-op-tile.mlir, Dialect/Linalg/transform-op-pad.mlir, Dialect/Linalg/transform-op-pack.mlir, Dialect/Linalg/transform-op-multitile-sizes.mlir, Dialect/Linalg/transform-op-split.mlir, Dialect/Linalg/transform-op-hoist-pad.mlir, Dialect/Linalg/transform-op-interchange.mlir, Dialect/Linalg/transform-op-vectorize.mlir, Dialect/Linalg/transform-op-bufferize-to-allocation.mlir, Dialect/Bufferization/Transforms/transform-ops.mlir, Dialect/GPU/transform-gpu-failing.mlir
//!（报错去掉 `'op' op ` 前缀，按包含比对）
use mlircontext::{Context, Op};

use crate::dialects::{arith, builtin, func, linalg, memref, scf, tensor, transform, vector};
use crate::{Dialects, IRVerify, SsaCfg};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(arith::ArithDialect::all());
    d.add(memref::MemrefDialect::all());
    d.add(vector::VectorDialect::all());
    d.add(linalg::LinalgDialect::all());
    d.add(tensor::TensorDialect::all());
    d.add(scf::ScfDialect::all());
    d.add(transform::TransformDialect::all());
    d
}

/// 读入 `src`，对第一个 `T` 跑校验
fn verify<T: for<'a> Op<'a> + IRVerify>(src: &str) -> Result<(), String> {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare_traits(&mut ctx);
    let ssa: SsaCfg<'_> = d.parse(&ctx, src, &crate::test_exec()).unwrap_or_else(|e| panic!("parse: {e}"));
    let top = ssa.block(ssa.top()).ops().next().expect("有顶层 op");
    let id = ssa.op(top).preorder().find(|o| ssa.op(*o).is::<T>()).expect("找到 op");
    ssa.op(id).get::<T>().expect("是 T").ir_verify(&ctx, &ssa, id)
}

fn err<T: for<'a> Op<'a> + IRVerify>(src: &str, want: &str) {
    match verify::<T>(src) {
        Err(m) => assert!(m.contains(want), "报错 {m:?} 不含 {want:?}"),
        Ok(()) => panic!("应报错：{want}"),
    }
}

#[test]
fn case_00() {
    err::<transform::SequenceOp>(r#"transform.sequence failures(propagate) {
^bb0(%arg0: !transform.any_op):
  arith.constant 42.0 : f32
}"#, r#"expected children ops to implement TransformOpInterface"#);
}

#[test]
fn case_01() {
    err::<transform::YieldOp>(r#"module attributes { transform.with_named_sequence } {
  transform.named_sequence @foo(%arg0: !transform.any_op {transform.readonly}) {
    "test.unknown_op" () : () -> ()
    transform.yield
  }
}"#, r#"expected children ops to implement TransformOpInterface"#);
}

#[test]
fn case_02() {
    err::<transform::WithPDLPatternsOp>(r#"transform.with_pdl_patterns {
^bb0(%arg0: !transform.any_op):
  transform.sequence failures(propagate) {
  ^bb1(%arg1: !transform.any_op):
  }
  transform.sequence failures(propagate) {
  ^bb1(%arg1: !transform.any_op):
  }
}"#, r#"expects only one non-pattern op in its body"#);
}

#[test]
fn case_03() {
    err::<transform::WithPDLPatternsOp>(r#"transform.with_pdl_patterns {
^bb0(%arg0: !transform.any_op):
  "test.something"() : () -> ()
}"#, r#"expects only pattern and top-level transform ops in its body"#);
}

#[test]
fn case_04() {
    err::<transform::NamedSequenceOp>(r#"module attributes { transform.with_named_sequence } {
  "transform.named_sequence"() ({
  ^bb0:
  }) { sym_name = "external_named_sequence", function_type = () -> () } : () -> ()

  transform.sequence failures(propagate) {
  ^bb0(%arg0: !transform.any_op):
    transform.include @external_named_sequence failures(propagate) () : () -> ()
  }
}"#, r#"expected a non-empty body block"#);
}

#[test]
fn case_05() {
    err::<transform::NamedSequenceOp>(r#"module {
  transform.named_sequence @parent_has_no_attributes() {
    transform.yield
  }
}"#, r#"expects the parent symbol table to have the 'transform.with_named_sequence' attribute"#);
}

#[test]
fn case_06() {
    err::<transform::YieldOp>(r#"module attributes { transform.with_named_sequence} {
  func.func private @foo()

  transform.named_sequence @nested(%arg0: !transform.any_op) {
    transform.yield %arg0 : !transform.any_op
  }
}"#, r#"expected terminator to have as many operands as the parent op has results"#);
}

#[test]
fn case_07() {
    err::<transform::YieldOp>(r#"module attributes { transform.with_named_sequence} {
  func.func private @foo()

  transform.named_sequence @nested(%arg0: !transform.any_op) -> !transform.op<"builtin.module"> {
    transform.yield %arg0 : !transform.any_op
  }
}"#, r#"the type of the terminator operand #0 must match the type of the corresponding parent op result"#);
}

#[test]
fn case_08() {
    err::<transform::ApplyPatternsOp>(r#"transform.sequence failures(propagate) {
^bb0(%arg0: !transform.any_op):
  transform.apply_patterns to %arg0 {
    transform.named_sequence @foo()
  } : !transform.any_op
}"#, r#"expected children ops to implement PatternDescriptorOpInterface"#);
}

#[test]
fn case_09() {
    err::<transform::NumAssociationsOp>(r#"transform.sequence failures(propagate) {
^bb0(%arg0: !transform.any_op):
  transform.num_associations %arg0 : (!transform.any_op) -> !transform.param<i32>
}"#, r#"expected the type of the parameter attribute ('i64') to match the parameter type ('i32')"#);
}

#[test]
fn case_10() {
    err::<transform::PrintOp>(r#"module attributes { transform.with_named_sequence } {
  transform.named_sequence @match_matmul(%entry: !transform.any_op) -> () {
    %c3 = transform.param.constant 1 : i64 -> !transform.param<i64>
    transform.print %c3 : !transform.param<i64>
    transform.yield
  }
}"#, r#"op operand #0 must be TransformHandleTypeInterface instance"#);
}

#[test]
fn case_11() {
    err::<transform::InterchangeOp>(r#"transform.sequence failures(propagate) {
^bb0(%arg0: !transform.any_op):
  transform.structured.interchange %arg0 iterator_interchange = [1, 1] : (!transform.any_op) -> !transform.any_op
}"#, r#"expects iterator_interchange to be a permutation, found 1, 1"#);
}

#[test]
fn case_12() {
    err::<transform::PadOp>(r#"transform.sequence failures(propagate) {
^bb0(%arg0: !transform.any_op):
  transform.structured.pad %arg0 {padding_dimensions=[1, -7]} : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
}"#, r#"expects padding_dimensions to contain positive integers, found [1, -7]"#);
}

#[test]
fn case_13() {
    err::<transform::PadOp>(r#"transform.sequence failures(propagate) {
^bb0(%arg0: !transform.any_op):
  transform.structured.pad %arg0 {nofold_flags=[1, 7]} : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
}"#, r#"expects nofold_flags to contain booleans (0/1), found [1, 7]"#);
}

#[test]
fn case_14() {
    err::<transform::PadOp>(r#"transform.sequence failures(propagate) {
^bb0(%arg0: !transform.any_op):
  transform.structured.pad %arg0 {transpose_paddings=[[1, 1]]} : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
}"#, r#"expects transpose_paddings to be a permutation, found [1, 1]"#);
}

#[test]
fn case_15() {
    err::<transform::InterchangeOp>(r#"transform.sequence failures(propagate) {
^bb0(%arg0: !transform.any_op):
  transform.structured.interchange %arg0 iterator_interchange = [-3, 1] : (!transform.any_op) -> !transform.any_op
}"#, r#"attribute 'iterator_interchange' failed to satisfy constraint: i64 dense array attribute whose value is non-negative"#);
}

#[test]
fn case_16() {
    err::<transform::MultiTileSizesOp>(r#"transform.sequence failures(propagate) {
^bb0(%arg0: !transform.any_op):
  "transform.structured.multitile_sizes"(%arg0) { target_size = 3, divisor = 2, dimension = 0 }
      : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i32>)
}"#, r#"expects all results type to be the same"#);
}

#[test]
fn case_17() {
    err::<transform::PackGreedilyOp>(r#"transform.sequence failures(propagate) {
^bb0(%arg0: !transform.any_op):
  transform.structured.pack_greedily %arg0
      matmul_packed_sizes = [8, 0, 32]
      matmul_inner_dims_order = [1, 1, 0]
    : (!transform.any_op) -> !transform.op<"linalg.generic">

}"#, r#"not a valid permutation"#);
}

#[test]
fn case_18() {
    err::<transform::PackGreedilyOp>(r#"transform.sequence failures(propagate) {
^bb0(%arg0: !transform.any_op):
  transform.structured.pack_greedily %arg0
      matmul_packed_sizes = [1, 1, 1]
      matmul_padded_sizes_next_multiple_of = [1, 1, 1]
      matmul_inner_dims_order = [0, 1, 2]
    : (!transform.any_op) -> !transform.op<"linalg.generic">

}"#, r#"at most one of the packed_size and the padded_sizes_next_multiple_of can be nonzero"#);
}

#[test]
fn case_19() {
    err::<transform::MatchStructuredBodyOp>(r#"transform.sequence failures(suppress) {
^bb0(%arg0: !transform.any_op):
  transform.match.structured %arg0 : !transform.any_op {
  ^bb1(%arg1: !transform.any_op):
    transform.match.structured.body %arg1 { passthrough, reduction_position = 0 } : !transform.any_op
    transform.match.structured.yield
  }
  transform.yield
}"#, r#"only one of {"reduction_position", "passthrough", "elementwise", "contraction"} is allowed"#);
}

#[test]
fn case_20() {
    err::<transform::MatchStructuredDimOp>(r#"transform.sequence failures(suppress) {
^bb0(%arg0: !transform.any_op):
  transform.match.structured %arg0 : !transform.any_op {
  ^bb1(%arg1: !transform.any_op):
    "transform.match.structured.dim"(%arg1) { is_all, is_inverted, raw_dim_list = array<i64> } : (!transform.any_op) -> ()
    transform.match.structured.yield
  }
  transform.yield
}"#, r#"cannot request both 'all' and 'inverted' values in the list"#);
}

#[test]
fn case_21() {
    err::<transform::MatchStructuredDimOp>(r#"transform.sequence failures(suppress) {
^bb0(%arg0: !transform.any_op):
  transform.match.structured %arg0 : !transform.any_op {
  ^bb1(%arg1: !transform.any_op):
    "transform.match.structured.dim"(%arg1) { is_all, raw_dim_list = array<i64: 0, 1> } : (!transform.any_op) -> ()
    transform.match.structured.yield
  }
  transform.yield
}"#, r#"cannot both request 'all' and specific values in the list"#);
}

#[test]
fn case_22() {
    err::<transform::MatchStructuredDimOp>(r#"transform.sequence failures(suppress) {
^bb0(%arg0: !transform.any_op):
  transform.match.structured %arg0 : !transform.any_op {
  ^bb1(%arg1: !transform.any_op):
    "transform.match.structured.dim"(%arg1) { raw_dim_list = array<i64> } : (!transform.any_op) -> ()
    transform.match.structured.yield
  }
  transform.yield
}"#, r#"must request specific values in the list if 'all' is not specified"#);
}

#[test]
fn case_23() {
    err::<transform::MatchStructuredDimOp>(r#"transform.sequence failures(suppress) {
^bb0(%arg0: !transform.any_op):
  transform.match.structured %arg0 : !transform.any_op {
  ^bb1(%arg1: !transform.any_op):   
    "transform.match.structured.dim"(%arg1) { is_all, parallel, reduction, raw_dim_list = array<i64> } : (!transform.any_op) -> ()
    transform.match.structured.yield
  }
  transform.yield
}"#, r#"cannot request the same dimension to be both parallel and reduction"#);
}

#[test]
fn case_24() {
    err::<transform::MatchStructuredInputOp>(r#"transform.sequence failures(suppress) {
^bb0(%arg0: !transform.any_op):
  transform.match.structured %arg0 : !transform.any_op {
  ^bb1(%arg1: !transform.any_op):   
    transform.match.structured.input %arg1[0, 1] : (!transform.any_op) -> !transform.any_op
    transform.match.structured.yield
  }
  transform.yield
}"#, r#"cannot bind multiple inputs/inits to the same value"#);
}

#[test]
fn case_25() {
    err::<transform::MatchStructuredInitOp>(r#"transform.sequence failures(suppress) {
^bb0(%arg0: !transform.any_op):
  transform.match.structured %arg0 : !transform.any_op {
  ^bb1(%arg1: !transform.any_op):   
    transform.match.structured.init %arg1[0, 1] : (!transform.any_op) -> !transform.any_op
    transform.match.structured.yield
  }
  transform.yield
}"#, r#"cannot bind multiple inputs/inits to the same value"#);
}

#[test]
fn case_26() {
    err::<transform::MatchStructuredResultOp>(r#"transform.sequence failures(suppress) {
^bb0(%arg0: !transform.any_op):
  transform.match.structured %arg0 : !transform.any_op {
  ^bb1(%arg1: !transform.any_op):
    transform.match.structured.result %arg1[0] : (!transform.any_op) -> !transform.any_op
    transform.match.structured.yield
  }
  transform.yield
}"#, r#"expects either the any/single keyword or the type value handle result type"#);
}

#[test]
fn case_27() {
    err::<transform::MatchStructuredResultOp>(r#"transform.sequence failures(suppress) {
^bb0(%arg0: !transform.any_op):
  transform.match.structured %arg0 : !transform.any_op {
  ^bb1(%arg1: !transform.any_op):
    transform.match.structured.result %arg1[0] {any} : (!transform.any_op) -> !transform.any_value
    transform.match.structured.yield
  }
  transform.yield
}"#, r#"expects either the any/single keyword or the type value handle result type"#);
}

#[test]
fn case_28() {
    err::<transform::KnobOp>(r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %heads_or_tails = transform.tune.knob<"coin"> = 1 from options = [true, false] -> !transform.any_param
    transform.yield
  }
}"#, r#"provided `selected` attribute is not an element of `options` array of attributes"#);
}

#[test]
fn case_29() {
    err::<transform::SplitOp>(r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.consumed}) {
    %0 = "transform.structured.split"(%arg1) { dimension = 1, static_chunk_sizes = -9223372036854775808 } : (!transform.any_op) -> (!transform.any_op)
    transform.yield
  }
}"#, r#"expects either a dynamic or a static split point to be provided"#);
}

#[test]
fn case_30() {
    err::<transform::SplitOp>(r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.generic"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    transform.structured.split %0 after 16 { dimension = 1 } : !transform.any_op
    transform.yield
  }
}

func.func @one_d_static(%arg0: tensor<100xf32>, %arg1: tensor<100xf32>) -> tensor<100xf32> {
  %0 = linalg.generic {
    indexing_maps = [affine_map<(i) -> (i)>, affine_map<(i) -> (i)>],
    iterator_types = ["parallel"]
  }
  ins(%arg0: tensor<100xf32>) outs(%arg1: tensor<100xf32>) {
  ^bb0(%0: f32, %1: f32):
    linalg.yield %0 : f32
  } -> tensor<100xf32>
  return %0 : tensor<100xf32>
}"#, r#"dimension 1 does not exist in target op"#);
}

#[test]
fn case_31() {
    err::<transform::HoistPadOp>(r#"func.func @pad_and_hoist_init(
  %arg0: tensor<24x12xf32>, %arg1: tensor<12x25xf32>, %arg2: tensor<24x25xf32>)
     -> tensor<24x25xf32>
{
  %0 = linalg.matmul ins(%arg0, %arg1 : tensor<24x12xf32>, tensor<12x25xf32>) outs(%arg2 : tensor<24x25xf32>) -> tensor<24x25xf32>
  func.return %0 : tensor<24x25xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %matmul = transform.structured.match ops{["linalg.matmul"]} in %arg1
      : (!transform.any_op) -> !transform.any_op


    %matmul_l1, %loops_l1 = transform.structured.tile_using_for %matmul tile_sizes [5] : (!transform.any_op) -> (!transform.any_op, !transform.any_op)

    %matmul_padded, %0, %copy_back = transform.structured.pad %matmul_l1 {
      padding_values=[0.0: f32, 0.0 : f32, 0.0 : f32],
      padding_dimensions=[0, 1, 2],
      copy_back_op = "none"
    } : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)

    %pad = transform.get_producer_of_operand %matmul_padded[2]
      : (!transform.any_op) -> !transform.op<"tensor.pad">

    transform.structured.hoist_pad %pad by 1 loops
       : (!transform.op<"tensor.pad">) -> !transform.any_op
       transform.yield
  }
}"#, r#"transform.structured.hoist_pad failed to apply"#);
}

#[test]
fn case_32() {
    err::<transform::MapForallToBlocks>(r#"func.func public @improperly_sized_grid_dims(%arg0: memref<32x32xf32>, %arg1: memref<32x32xf32>, %arg2: memref<32x32xf32>) {
  scf.forall (%arg3, %arg4) in (1, 1) {
    linalg.matmul ins(%arg0, %arg1 : memref<32x32xf32>, memref<32x32xf32>) outs(%arg2 : memref<32x32xf32>)
  } {mapping = [#gpu.block<x>, #gpu.block<y>]}
  return
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.consumed}) {
    %arg0 = transform.structured.match ops{["func.func"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %5 = transform.gpu.map_forall_to_blocks %arg1 generate_gpu_launch grid_dims = [50, 16] : (!transform.any_op) -> !transform.any_op
    transform.yield
  }
}"#, r#"transform requires empty or size-3 grid_dims"#);
}
