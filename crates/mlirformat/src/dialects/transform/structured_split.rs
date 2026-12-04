#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `transform.structured.split %t after 42 {dimension = 0} : !transform.any_op`, or
/// `after %p {..} : t, tp` (LinalgTransformOps.cpp): the inherent attributes but the chunk size in
/// the dictionary
#[mlir::op(
    "transform.structured.split",
    custom,
    results(split_list)
)]
pub struct SplitOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(dynamic_chunk_sizes_ty)]
    pub dynamic_chunk_sizes: Vec<ValueId>,
    #[attr(int = "i64")]
    pub dimension: Attribute<'a>,
    #[attr(int = "i64")]
    pub static_chunk_sizes: Attribute<'a>,
    pub multiway: bool,
    pub target_ty: Type<'a>,
    pub dynamic_chunk_sizes_ty: Vec<Type<'a>>,
    pub split_list: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for SplitOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.target)?;
        p.write_str(" after ")?;
        let dynamic = self.static_chunk_sizes.int().map_err(|_| fmt::Error)? == i64::MIN as i128;
        match self.dynamic_chunk_sizes.first() {
            Some(v) if dynamic => p.value(*v)?,
            _ => write!(p, "{}", self.static_chunk_sizes.int().map_err(|_| fmt::Error)?)?,
        }
        p.write_char(' ')?;
        let mut all = alloc::vec![NamedAttr::of("dimension", self.dimension.clone())];
        if self.multiway {
            all.push(NamedAttr { name: Str::Borrowed("multiway"), value: None });
        }
        all.extend(self.attrs.iter().cloned());
        all.sort_by(|a, b| a.name.cmp(&b.name));
        p.attr_dict("", &all, &[])?;
        write!(p, " : {}", self.target_ty)?;
        if let (true, Some(t)) = (dynamic, self.dynamic_chunk_sizes_ty.first()) {
            write!(p, ", {t}")?;
        }
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for SplitOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for SplitOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let target = p.value()?;
        p.expect_lit("after")?;
        p.ws();
        let i64_attr = |v: i128| Attribute::Int { lit: Str::Owned(alloc::format!("{v}")), ty: Some(Type::int(64)) };
        let (dynamic_chunk_sizes, static_chunk_sizes) = if p.at(b'%') {
            (alloc::vec![p.value()?], i64_attr(i64::MIN as i128))
        } else {
            let neg = p.eat("-");
            let n: i128 = p.number()?;
            (Vec::new(), i64_attr(if neg { -n } else { n }))
        };
        let mut attrs = p.opt_dict()?;
        p.expect(":")?;
        let target_ty = p.ty()?;
        let dynamic_chunk_sizes_ty = if dynamic_chunk_sizes.is_empty() {
            Vec::new()
        } else {
            p.expect(",")?;
            alloc::vec![p.ty()?]
        };
        let mut take = |name: &str| attrs.iter().position(|a| a.name == name).map(|i| attrs.remove(i));
        let dimension = match take("dimension").and_then(|a| a.value) {
            Some(a) => i64_attr(a.int().or_else(|e| p.err(e.0))?),
            None => return p.err("`transform.structured.split` needs `dimension`"),
        };
        let multiway = take("multiway").is_some();
        let (__target, __dynamic_chunk_sizes, __dimension, __static_chunk_sizes, __multiway, __split_list, __target_ty, __dynamic_chunk_sizes_ty, __attrs, __loc,) = (target, dynamic_chunk_sizes, dimension, static_chunk_sizes, multiway, target_ty.clone(), target_ty, dynamic_chunk_sizes_ty, attrs, p.opt_loc()?,);
        let op = SplitOp { dimension: __dimension, static_chunk_sizes: __static_chunk_sizes, multiway: __multiway, ..Default::default() };
        let state = SplitOp::state(p, SplitOpParts { target: __target, dynamic_chunk_sizes: __dynamic_chunk_sizes, target_ty: __target_ty, dynamic_chunk_sizes_ty: __dynamic_chunk_sizes_ty, split_list: __split_list }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_split_accept_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %tiles, %splits = transform.structured.continuous_tile_sizes %0 { dimension = 1, target_size = 9} : (!transform.any_op) -> !transform.any_op
    %splits2 = transform.structured.split %0 after %splits { dimension = 1, multiway } : !transform.any_op, !transform.any_op
    transform.yield
  }
}

func.func @continuous_tile_linalg_matmul(
  %arg0: tensor<25x34xf32>, %arg1: tensor<34x25xf32>, %arg2: tensor<25x25xf32>)
    -> tensor<25x25xf32> {
  %0 = linalg.matmul  ins(%arg0, %arg1: tensor<25x34xf32>, tensor<34x25xf32>)
                     outs(%arg2: tensor<25x25xf32>)
    -> tensor<25x25xf32>

  return %0 : tensor<25x25xf32>
}
"#,
            custom: r#"module {
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %tile_sizes, %chunk_sizes = transform.structured.continuous_tile_sizes %0 {dimension = 1 : i64, target_size = 9 : i64} : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.split %0 after %chunk_sizes  {dimension = 1 : i64, multiway} : !transform.any_op, !transform.any_op
      transform.yield 
    }
  }
  func.func @continuous_tile_linalg_matmul(%arg0: tensor<25x34xf32>, %arg1: tensor<34x25xf32>, %arg2: tensor<25x25xf32>) -> tensor<25x25xf32> {
    %0 = linalg.matmul ins(%arg0, %arg1 : tensor<25x34xf32>, tensor<34x25xf32>) outs(%arg2 : tensor<25x25xf32>) -> tensor<25x25xf32>
    return %0 : tensor<25x25xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg6: !transform.any_op):
      %3 = "transform.structured.match"(%arg6) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
      %4:2 = "transform.structured.continuous_tile_sizes"(%3) <{dimension = 1 : i64, target_size = 9 : i64}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %5 = "transform.structured.split"(%3, %4#1) <{dimension = 1 : i64, multiway, static_chunk_sizes = -9223372036854775808 : i64}> : (!transform.any_op, !transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
  "func.func"() <{function_type = (tensor<25x34xf32>, tensor<34x25xf32>, tensor<25x25xf32>) -> tensor<25x25xf32>, sym_name = "continuous_tile_linalg_matmul"}> ({
  ^bb0(%arg0: tensor<25x34xf32>, %arg1: tensor<34x25xf32>, %arg2: tensor<25x25xf32>):
    %0 = "linalg.matmul"(%arg0, %arg1, %arg2) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %1 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %2 = "arith.addf"(%arg5, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%2) : (f32) -> ()
    }) : (tensor<25x34xf32>, tensor<34x25xf32>, tensor<25x25xf32>) -> tensor<25x25xf32>
    "func.return"(%0) : (tensor<25x25xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept structured_split_accept_1 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %tiles, %splits = transform.structured.continuous_tile_sizes %0 { dimension = 1, target_size = 9} : (!transform.any_op) -> !transform.param<i64>
    %splits2 = transform.structured.split %0 after %splits { dimension = 1, multiway } : !transform.any_op, !transform.param<i64>
    transform.yield
  }
}

func.func @continuous_tile_static_linalg_matmul(
  %arg0: tensor<25x34xf32>, %arg1: tensor<34x25xf32>, %arg2: tensor<25x25xf32>)
    -> tensor<25x25xf32> {
  %0 = linalg.matmul  ins(%arg0, %arg1: tensor<25x34xf32>, tensor<34x25xf32>)
                     outs(%arg2: tensor<25x25xf32>)
    -> tensor<25x25xf32>

  return %0 : tensor<25x25xf32>
}
"#,
            custom: r#"module {
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %tile_sizes, %chunk_sizes = transform.structured.continuous_tile_sizes %0 {dimension = 1 : i64, target_size = 9 : i64} : (!transform.any_op) -> !transform.param<i64>
      %1 = transform.structured.split %0 after %chunk_sizes  {dimension = 1 : i64, multiway} : !transform.any_op, !transform.param<i64>
      transform.yield 
    }
  }
  func.func @continuous_tile_static_linalg_matmul(%arg0: tensor<25x34xf32>, %arg1: tensor<34x25xf32>, %arg2: tensor<25x25xf32>) -> tensor<25x25xf32> {
    %0 = linalg.matmul ins(%arg0, %arg1 : tensor<25x34xf32>, tensor<34x25xf32>) outs(%arg2 : tensor<25x25xf32>) -> tensor<25x25xf32>
    return %0 : tensor<25x25xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg6: !transform.any_op):
      %3 = "transform.structured.match"(%arg6) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
      %4:2 = "transform.structured.continuous_tile_sizes"(%3) <{dimension = 1 : i64, target_size = 9 : i64}> : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>)
      %5 = "transform.structured.split"(%3, %4#1) <{dimension = 1 : i64, multiway, static_chunk_sizes = -9223372036854775808 : i64}> : (!transform.any_op, !transform.param<i64>) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
  "func.func"() <{function_type = (tensor<25x34xf32>, tensor<34x25xf32>, tensor<25x25xf32>) -> tensor<25x25xf32>, sym_name = "continuous_tile_static_linalg_matmul"}> ({
  ^bb0(%arg0: tensor<25x34xf32>, %arg1: tensor<34x25xf32>, %arg2: tensor<25x25xf32>):
    %0 = "linalg.matmul"(%arg0, %arg1, %arg2) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %1 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %2 = "arith.addf"(%arg5, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%2) : (f32) -> ()
    }) : (tensor<25x34xf32>, tensor<34x25xf32>, tensor<25x25xf32>) -> tensor<25x25xf32>
    "func.return"(%0) : (tensor<25x25xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept structured_split_accept_2 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %tile_sizes, %chunk_sizes = transform.structured.continuous_tile_sizes %0 { dimension = 0, target_size = 9 } : (!transform.any_op) -> !transform.any_op
    %linalg_splits = transform.structured.split %0 after %chunk_sizes { dimension = 0, multiway } : !transform.any_op, !transform.any_op
    transform.foreach %linalg_splits, %tile_sizes : !transform.any_op, !transform.any_op {
    ^bb1(%linalg_split: !transform.any_op, %tile_size: !transform.any_op):
      %tiled_linalg_split, %dim0_loop = transform.structured.tile_using_for %linalg_split tile_sizes [%tile_size] : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
      transform.yield
    }
    transform.yield
  }
}

func.func @continuous_tile_linalg_matmul(
  %arg0: tensor<25x34xf32>, %arg1: tensor<34x25xf32>, %arg2: tensor<25x25xf32>)
    -> tensor<25x25xf32> {
  %0 = linalg.matmul  ins(%arg0, %arg1: tensor<25x34xf32>, tensor<34x25xf32>)
                     outs(%arg2: tensor<25x25xf32>)
    -> tensor<25x25xf32>

  return %0 : tensor<25x25xf32>
}
"#,
            custom: r#"module {
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %tile_sizes, %chunk_sizes = transform.structured.continuous_tile_sizes %0 {dimension = 0 : i64, target_size = 9 : i64} : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.split %0 after %chunk_sizes  {dimension = 0 : i64, multiway} : !transform.any_op, !transform.any_op
      transform.foreach %1, %tile_sizes : !transform.any_op, !transform.any_op {
      ^bb0(%arg1: !transform.any_op, %arg2: !transform.any_op):
        %tiled_linalg_op, %loops = transform.structured.tile_using_for %arg1 tile_sizes [%arg2] : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
      }
      transform.yield 
    }
  }
  func.func @continuous_tile_linalg_matmul(%arg0: tensor<25x34xf32>, %arg1: tensor<34x25xf32>, %arg2: tensor<25x25xf32>) -> tensor<25x25xf32> {
    %0 = linalg.matmul ins(%arg0, %arg1 : tensor<25x34xf32>, tensor<34x25xf32>) outs(%arg2 : tensor<25x25xf32>) -> tensor<25x25xf32>
    return %0 : tensor<25x25xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg6: !transform.any_op):
      %3 = "transform.structured.match"(%arg6) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
      %4:2 = "transform.structured.continuous_tile_sizes"(%3) <{dimension = 0 : i64, target_size = 9 : i64}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %5 = "transform.structured.split"(%3, %4#1) <{dimension = 0 : i64, multiway, static_chunk_sizes = -9223372036854775808 : i64}> : (!transform.any_op, !transform.any_op) -> !transform.any_op
      "transform.foreach"(%5, %4#0) ({
      ^bb0(%arg7: !transform.any_op, %arg8: !transform.any_op):
        %6:2 = "transform.structured.tile_using_for"(%arg7, %arg8) <{scalable_sizes = array<i1: false>, static_sizes = array<i64: -9223372036854775808>}> : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
        "transform.yield"() : () -> ()
      }) : (!transform.any_op, !transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
  "func.func"() <{function_type = (tensor<25x34xf32>, tensor<34x25xf32>, tensor<25x25xf32>) -> tensor<25x25xf32>, sym_name = "continuous_tile_linalg_matmul"}> ({
  ^bb0(%arg0: tensor<25x34xf32>, %arg1: tensor<34x25xf32>, %arg2: tensor<25x25xf32>):
    %0 = "linalg.matmul"(%arg0, %arg1, %arg2) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %1 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %2 = "arith.addf"(%arg5, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%2) : (f32) -> ()
    }) : (tensor<25x34xf32>, tensor<34x25xf32>, tensor<25x25xf32>) -> tensor<25x25xf32>
    "func.return"(%0) : (tensor<25x25xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept structured_split_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.generic"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.split %0 after 42 { dimension = 0 } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.generic"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.split %0 after 42  {dimension = 0 : i64} : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.generic"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.structured.split"(%0) <{dimension = 0 : i64, static_chunk_sizes = 42 : i64}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
