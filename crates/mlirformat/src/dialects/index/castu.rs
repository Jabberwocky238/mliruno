use super::*;

#[mlir::op(
    "index.castu",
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
pub struct CastUOp<'a> {
    #[slot(in_ty)]
    pub input: ValueId,
    pub in_ty: Type<'a>,
    pub output: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for CastUOp<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        crate::cast_elementwise(inputs, outputs, crate::cast_index_int)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept castu_accept_0 {
            input: r#"func.func @test_materialize_failure() -> i64 {
  %const = index.constant 1234
  %u = index.castu %const : index to i64
  return %u: i64
}
"#,
            custom: r#"module {
  func.func @test_materialize_failure() -> i64 {
    %idx1234 = index.constant 1234
    %0 = index.castu %idx1234 : index to i64
    return %0 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i64, sym_name = "test_materialize_failure"}> ({
    %0 = "index.constant"() <{value = 1234 : index}> : () -> index
    %1 = "index.castu"(%0) : (index) -> i64
    "func.return"(%1) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept castu_accept_1 {
            input: r#"func.func @main(%arg0: i32) -> index {
  %0 = call @f(%arg0) : (i32) -> index
  return %0 : index
}

func.func @f(%arg0: i32) -> index {
  %0 = index.castu %arg0 : i32 to index
  return %0 : index
}
"#,
            custom: r#"module {
  func.func @main(%arg0: i32) -> index {
    %0 = call @f(%arg0) : (i32) -> index
    return %0 : index
  }
  func.func @f(%arg0: i32) -> index {
    %0 = index.castu %arg0 : i32 to index
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> index, sym_name = "main"}> ({
  ^bb0(%arg1: i32):
    %1 = "func.call"(%arg1) <{callee = @f}> : (i32) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> index, sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    %0 = "index.castu"(%arg0) : (i32) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept castu_accept_2 {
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
