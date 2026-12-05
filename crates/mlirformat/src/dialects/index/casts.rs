use super::*;

#[mlir::op(
    "index.casts",
    format = "$input attr-dict `:` type($input) `to` type($output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "input" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "output" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ])
    )
)]
pub struct CastSOp<'a> {
    #[slot(in_ty)]
    pub input: ValueId,
    pub in_ty: Type<'a>,
    pub output: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for CastSOp<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        crate::cast_elementwise(inputs, outputs, crate::cast_index_int)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept casts_accept_0 {
            input: r#"func.func @combined() -> f32 {
  %c0_f32 = arith.constant 0.0 : f32
  %c1_f32 = arith.constant 1.0 : f32
  %c0_i32 = arith.constant 0 : i32
  %c4_i32 = arith.constant 4 : i32
  %lb = index.casts %c0_i32 : i32 to index
  %ub = index.casts %c4_i32 : i32 to index
  %step = arith.constant 1 : index
  %buf = vector.broadcast %c1_f32 : f32 to vector<4xf32>
  scf.for %iv = %lb to %ub step %step iter_args(%sum_iter = %c0_f32) -> f32 {
    %t = vector.extract %buf[0] : f32 from vector<4xf32>
    %sum_next = arith.addf %sum_iter, %t : f32
    vector.insert %sum_next, %buf[0] : f32 into vector<4xf32>
    scf.yield %sum_next : f32
  }
  %ret = ub.poison : f32
  return %ret : f32
}
"#,
            custom: r#"module {
  func.func @combined() -> f32 {
    %cst = arith.constant 0.000000e+00 : f32
    %cst_0 = arith.constant 1.000000e+00 : f32
    %c0_i32 = arith.constant 0 : i32
    %c4_i32 = arith.constant 4 : i32
    %0 = index.casts %c0_i32 : i32 to index
    %1 = index.casts %c4_i32 : i32 to index
    %c1 = arith.constant 1 : index
    %2 = vector.broadcast %cst_0 : f32 to vector<4xf32>
    %3 = scf.for %arg0 = %0 to %1 step %c1 iter_args(%arg1 = %cst) -> (f32) {
      %5 = vector.extract %2[0] : f32 from vector<4xf32>
      %6 = arith.addf %arg1, %5 : f32
      %7 = vector.insert %6, %2 [0] : f32 into vector<4xf32>
      scf.yield %6 : f32
    }
    %4 = ub.poison : f32
    return %4 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> f32, sym_name = "combined"}> ({
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %2 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = 4 : i32}> : () -> i32
    %4 = "index.casts"(%2) : (i32) -> index
    %5 = "index.casts"(%3) : (i32) -> index
    %6 = "arith.constant"() <{value = 1 : index}> : () -> index
    %7 = "vector.broadcast"(%1) : (f32) -> vector<4xf32>
    %8 = "scf.for"(%4, %5, %6, %0) ({
    ^bb0(%arg0: index, %arg1: f32):
      %10 = "vector.extract"(%7) <{static_position = array<i64: 0>}> : (vector<4xf32>) -> f32
      %11 = "arith.addf"(%arg1, %10) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %12 = "vector.insert"(%11, %7) <{static_position = array<i64: 0>}> : (f32, vector<4xf32>) -> vector<4xf32>
      "scf.yield"(%11) : (f32) -> ()
    }) : (index, index, index, f32) -> f32
    %9 = "ub.poison"() <{value = #ub.poison}> : () -> f32
    "func.return"(%9) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept casts_accept_1 {
            input: r#"func.func @binary_ops(%a: index, %b: index) {
  %0 = index.add %a, %b
  %1 = index.sub %a, %b
  %2 = index.mul %a, %b
  %3 = index.divs %a, %b
  %4 = index.divu %a, %b
  %5 = index.ceildivs %a, %b
  %6 = index.ceildivu %a, %b
  %7 = index.floordivs %a, %b
  %8 = index.rems %a, %b
  %9 = index.remu %a, %b
  %10 = index.maxs %a, %b
  %11 = index.maxu %a, %b
  %12 = index.mins %a, %b
  %13 = index.minu %a, %b
  %14 = index.shl %a, %b
  %15 = index.shrs %a, %b
  %16 = index.shru %a, %b
  %17 = index.and %a, %b
  %18 = index.or %a, %b
  %19 = index.xor %a, %b
  return
}

func.func @cmp_op(%a: index, %b: index) {
  %0 = index.cmp eq(%a, %b)
  %1 = index.cmp ne(%a, %b)
  %2 = index.cmp slt(%a, %b)
  %3 = index.cmp sle(%a, %b)
  %4 = index.cmp sgt(%a, %b)
  %5 = index.cmp sge(%a, %b)
  %6 = index.cmp ult(%a, %b)
  %7 = index.cmp ule(%a, %b)
  %8 = index.cmp ugt(%a, %b)
  %9 = index.cmp uge(%a, %b)
  return
}

func.func @sizeof_op() {
  %0 = index.sizeof
  return
}

func.func @constant_op() {
  %0 = index.constant 0
  %1 = index.constant 1
  %2 = index.constant 42
  return
}

func.func @bool_constant_op() {
  %0 = index.bool.constant true
  %1 = index.bool.constant false
  return
}

func.func @cast_op(%a: index, %b: i32, %c: i64) {
  %0 = index.casts %a : index to i64
  %1 = index.casts %b : i32 to index
  %2 = index.casts %c : i64 to index
  %3 = index.castu %a : index to i64
  %4 = index.castu %b : i32 to index
  %5 = index.castu %c : i64 to index
  return
}
"#,
            custom: r#"module {
  func.func @binary_ops(%arg0: index, %arg1: index) {
    %0 = index.add %arg0, %arg1
    %1 = index.sub %arg0, %arg1
    %2 = index.mul %arg0, %arg1
    %3 = index.divs %arg0, %arg1
    %4 = index.divu %arg0, %arg1
    %5 = index.ceildivs %arg0, %arg1
    %6 = index.ceildivu %arg0, %arg1
    %7 = index.floordivs %arg0, %arg1
    %8 = index.rems %arg0, %arg1
    %9 = index.remu %arg0, %arg1
    %10 = index.maxs %arg0, %arg1
    %11 = index.maxu %arg0, %arg1
    %12 = index.mins %arg0, %arg1
    %13 = index.minu %arg0, %arg1
    %14 = index.shl %arg0, %arg1
    %15 = index.shrs %arg0, %arg1
    %16 = index.shru %arg0, %arg1
    %17 = index.and %arg0, %arg1
    %18 = index.or %arg0, %arg1
    %19 = index.xor %arg0, %arg1
    return
  }
  func.func @cmp_op(%arg0: index, %arg1: index) {
    %0 = index.cmp eq(%arg0, %arg1)
    %1 = index.cmp ne(%arg0, %arg1)
    %2 = index.cmp slt(%arg0, %arg1)
    %3 = index.cmp sle(%arg0, %arg1)
    %4 = index.cmp sgt(%arg0, %arg1)
    %5 = index.cmp sge(%arg0, %arg1)
    %6 = index.cmp ult(%arg0, %arg1)
    %7 = index.cmp ule(%arg0, %arg1)
    %8 = index.cmp ugt(%arg0, %arg1)
    %9 = index.cmp uge(%arg0, %arg1)
    return
  }
  func.func @sizeof_op() {
    %0 = index.sizeof
    return
  }
  func.func @constant_op() {
    %idx0 = index.constant 0
    %idx1 = index.constant 1
    %idx42 = index.constant 42
    return
  }
  func.func @bool_constant_op() {
    %true = index.bool.constant true
    %false = index.bool.constant false
    return
  }
  func.func @cast_op(%arg0: index, %arg1: i32, %arg2: i64) {
    %0 = index.casts %arg0 : index to i64
    %1 = index.casts %arg1 : i32 to index
    %2 = index.casts %arg2 : i64 to index
    %3 = index.castu %arg0 : index to i64
    %4 = index.castu %arg1 : i32 to index
    %5 = index.castu %arg2 : i64 to index
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "binary_ops"}> ({
  ^bb0(%arg5: index, %arg6: index):
    %22 = "index.add"(%arg5, %arg6) : (index, index) -> index
    %23 = "index.sub"(%arg5, %arg6) : (index, index) -> index
    %24 = "index.mul"(%arg5, %arg6) : (index, index) -> index
    %25 = "index.divs"(%arg5, %arg6) : (index, index) -> index
    %26 = "index.divu"(%arg5, %arg6) : (index, index) -> index
    %27 = "index.ceildivs"(%arg5, %arg6) : (index, index) -> index
    %28 = "index.ceildivu"(%arg5, %arg6) : (index, index) -> index
    %29 = "index.floordivs"(%arg5, %arg6) : (index, index) -> index
    %30 = "index.rems"(%arg5, %arg6) : (index, index) -> index
    %31 = "index.remu"(%arg5, %arg6) : (index, index) -> index
    %32 = "index.maxs"(%arg5, %arg6) : (index, index) -> index
    %33 = "index.maxu"(%arg5, %arg6) : (index, index) -> index
    %34 = "index.mins"(%arg5, %arg6) : (index, index) -> index
    %35 = "index.minu"(%arg5, %arg6) : (index, index) -> index
    %36 = "index.shl"(%arg5, %arg6) : (index, index) -> index
    %37 = "index.shrs"(%arg5, %arg6) : (index, index) -> index
    %38 = "index.shru"(%arg5, %arg6) : (index, index) -> index
    %39 = "index.and"(%arg5, %arg6) : (index, index) -> index
    %40 = "index.or"(%arg5, %arg6) : (index, index) -> index
    %41 = "index.xor"(%arg5, %arg6) : (index, index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> (), sym_name = "cmp_op"}> ({
  ^bb0(%arg3: index, %arg4: index):
    %12 = "index.cmp"(%arg3, %arg4) <{pred = #index<cmp_predicate eq>}> : (index, index) -> i1
    %13 = "index.cmp"(%arg3, %arg4) <{pred = #index<cmp_predicate ne>}> : (index, index) -> i1
    %14 = "index.cmp"(%arg3, %arg4) <{pred = #index<cmp_predicate slt>}> : (index, index) -> i1
    %15 = "index.cmp"(%arg3, %arg4) <{pred = #index<cmp_predicate sle>}> : (index, index) -> i1
    %16 = "index.cmp"(%arg3, %arg4) <{pred = #index<cmp_predicate sgt>}> : (index, index) -> i1
    %17 = "index.cmp"(%arg3, %arg4) <{pred = #index<cmp_predicate sge>}> : (index, index) -> i1
    %18 = "index.cmp"(%arg3, %arg4) <{pred = #index<cmp_predicate ult>}> : (index, index) -> i1
    %19 = "index.cmp"(%arg3, %arg4) <{pred = #index<cmp_predicate ule>}> : (index, index) -> i1
    %20 = "index.cmp"(%arg3, %arg4) <{pred = #index<cmp_predicate ugt>}> : (index, index) -> i1
    %21 = "index.cmp"(%arg3, %arg4) <{pred = #index<cmp_predicate uge>}> : (index, index) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "sizeof_op"}> ({
    %11 = "index.sizeof"() : () -> index
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "constant_op"}> ({
    %8 = "index.constant"() <{value = 0 : index}> : () -> index
    %9 = "index.constant"() <{value = 1 : index}> : () -> index
    %10 = "index.constant"() <{value = 42 : index}> : () -> index
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "bool_constant_op"}> ({
    %6 = "index.bool.constant"() <{value = true}> : () -> i1
    %7 = "index.bool.constant"() <{value = false}> : () -> i1
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, i32, i64) -> (), sym_name = "cast_op"}> ({
  ^bb0(%arg0: index, %arg1: i32, %arg2: i64):
    %0 = "index.casts"(%arg0) : (index) -> i64
    %1 = "index.casts"(%arg1) : (i32) -> index
    %2 = "index.casts"(%arg2) : (i64) -> index
    %3 = "index.castu"(%arg0) : (index) -> i64
    %4 = "index.castu"(%arg1) : (i32) -> index
    %5 = "index.castu"(%arg2) : (i64) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
