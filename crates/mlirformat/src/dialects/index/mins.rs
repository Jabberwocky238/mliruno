use super::*;

#[mlir::op(
    "index.mins",
    format = "$lhs `,` $rhs attr-dict",
    results(ty),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsCommutative
    ),
    effects(),
    kinds(
        operands = [
            K::Index,
            K::Index
        ],
        results = [K::Index]
    ),
    types(
        "lhs" = Tp::Index,
        "rhs" = Tp::Index,
        "result" = Tp::Index
    )
)]
pub struct MinSOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mins_accept_0 {
            input: r#"module attributes {
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Kernel, Int64], []>, #spirv.resource_limits<>>
} {
func.func @min_max_ops(%a: index, %b: index) {
  %0 = index.maxs %a, %b
  %1 = index.maxu %a, %b
  %2 = index.mins %a, %b
  %3 = index.minu %a, %b
  return
}
}
"#,
            custom: r#"module attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Kernel, Int64], []>, #spirv.resource_limits<>>} {
  func.func @min_max_ops(%arg0: index, %arg1: index) {
    %0 = index.maxs %arg0, %arg1
    %1 = index.maxu %arg0, %arg1
    %2 = index.mins %arg0, %arg1
    %3 = index.minu %arg0, %arg1
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "min_max_ops"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "index.maxs"(%arg0, %arg1) : (index, index) -> index
    %1 = "index.maxu"(%arg0, %arg1) : (index, index) -> index
    %2 = "index.mins"(%arg0, %arg1) : (index, index) -> index
    %3 = "index.minu"(%arg0, %arg1) : (index, index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Kernel, Int64], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept mins_accept_1 {
            input: r#"func.func @basic(%a: index, %b: index) {
  %0 = index.add %a, %b
  %1 = index.sub %a, %b
  %2 = index.mul %a, %b
  %3 = index.divs %a, %b
  %4 = index.divu %a, %b
  %5 = index.rems %a, %b
  %6 = index.remu %a, %b
  %7 = index.maxs %a, %b
  %8 = index.maxu %a, %b
  %9 = index.mins %a, %b
  %10 = index.minu %a, %b
  %11 = index.shl %a, %b
  %12 = index.shrs %a, %b
  %13 = index.shru %a, %b
  %14 = index.and %a, %b
  %15 = index.or %a, %b
  %16 = index.xor %a, %b
  return
}

func.func @cmp(%a : index, %b : index) {
  %0 = index.cmp eq(%a, %b)
  return
}

func.func @ceildivs(%n: index, %m: index) -> index {
  %result = index.ceildivs %n, %m
  return %result : index
}

func.func @ceildivu(%n: index, %m: index) -> index {
  %result = index.ceildivu %n, %m
  return %result : index
}
"#,
            custom: r#"module {
  func.func @basic(%arg0: index, %arg1: index) {
    %0 = index.add %arg0, %arg1
    %1 = index.sub %arg0, %arg1
    %2 = index.mul %arg0, %arg1
    %3 = index.divs %arg0, %arg1
    %4 = index.divu %arg0, %arg1
    %5 = index.rems %arg0, %arg1
    %6 = index.remu %arg0, %arg1
    %7 = index.maxs %arg0, %arg1
    %8 = index.maxu %arg0, %arg1
    %9 = index.mins %arg0, %arg1
    %10 = index.minu %arg0, %arg1
    %11 = index.shl %arg0, %arg1
    %12 = index.shrs %arg0, %arg1
    %13 = index.shru %arg0, %arg1
    %14 = index.and %arg0, %arg1
    %15 = index.or %arg0, %arg1
    %16 = index.xor %arg0, %arg1
    return
  }
  func.func @cmp(%arg0: index, %arg1: index) {
    %0 = index.cmp eq(%arg0, %arg1)
    return
  }
  func.func @ceildivs(%arg0: index, %arg1: index) -> index {
    %0 = index.ceildivs %arg0, %arg1
    return %0 : index
  }
  func.func @ceildivu(%arg0: index, %arg1: index) -> index {
    %0 = index.ceildivu %arg0, %arg1
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "basic"}> ({
  ^bb0(%arg6: index, %arg7: index):
    %3 = "index.add"(%arg6, %arg7) : (index, index) -> index
    %4 = "index.sub"(%arg6, %arg7) : (index, index) -> index
    %5 = "index.mul"(%arg6, %arg7) : (index, index) -> index
    %6 = "index.divs"(%arg6, %arg7) : (index, index) -> index
    %7 = "index.divu"(%arg6, %arg7) : (index, index) -> index
    %8 = "index.rems"(%arg6, %arg7) : (index, index) -> index
    %9 = "index.remu"(%arg6, %arg7) : (index, index) -> index
    %10 = "index.maxs"(%arg6, %arg7) : (index, index) -> index
    %11 = "index.maxu"(%arg6, %arg7) : (index, index) -> index
    %12 = "index.mins"(%arg6, %arg7) : (index, index) -> index
    %13 = "index.minu"(%arg6, %arg7) : (index, index) -> index
    %14 = "index.shl"(%arg6, %arg7) : (index, index) -> index
    %15 = "index.shrs"(%arg6, %arg7) : (index, index) -> index
    %16 = "index.shru"(%arg6, %arg7) : (index, index) -> index
    %17 = "index.and"(%arg6, %arg7) : (index, index) -> index
    %18 = "index.or"(%arg6, %arg7) : (index, index) -> index
    %19 = "index.xor"(%arg6, %arg7) : (index, index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> (), sym_name = "cmp"}> ({
  ^bb0(%arg4: index, %arg5: index):
    %2 = "index.cmp"(%arg4, %arg5) <{pred = #index<cmp_predicate eq>}> : (index, index) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> index, sym_name = "ceildivs"}> ({
  ^bb0(%arg2: index, %arg3: index):
    %1 = "index.ceildivs"(%arg2, %arg3) : (index, index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> index, sym_name = "ceildivu"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "index.ceildivu"(%arg0, %arg1) : (index, index) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mins_accept_2 {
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
