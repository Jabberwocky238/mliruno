use super::*;

#[mlir::op(
    "index.maxu",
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
pub struct MaxUOp<'a> {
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
        accept maxu_accept_0 {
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
        accept maxu_accept_1 {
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
        accept maxu_accept_2 {
            input: r#"func.func @add_same_for_both(%arg0 : index) -> i1 {
  %c1 = index.constant 1
  %calmostBig = index.constant 0xfffffffe
  %0 = index.minu %arg0, %calmostBig
  %1 = index.add %0, %c1
  %2 = index.cmp uge(%1, %c1)
  func.return %2 : i1
}

func.func @add_unsigned_ov(%arg0 : index) -> i1 {
  %c1 = index.constant 1
  %cu32_max = index.constant 0xffffffff
  %0 = index.minu %arg0, %cu32_max
  %1 = index.add %0, %c1
  %2 = index.cmp uge(%1, %c1)
  func.return %2 : i1
}

func.func @add_signed_ov(%arg0 : index) -> i1 {
  %c0 = index.constant 0
  %c1 = index.constant 1
  %ci32_max = index.constant 0x7fffffff
  %0 = index.minu %arg0, %ci32_max
  %1 = index.add %0, %c1
  %2 = index.cmp sge(%1, %c0)
  func.return %2 : i1
}

func.func @add_big(%arg0 : index) -> i1 {
  %c1 = index.constant 1
  %cmin = index.constant 0x300000000
  %cmax = index.constant 0x30000ffff
  %0 = index.maxu %arg0, %cmin
  %1 = index.minu %0, %cmax
  %2 = index.add %1, %c1
  %3 = index.cmp uge(%1, %cmin)
  func.return %3 : i1
}
"#,
            custom: r#"module {
  func.func @add_same_for_both(%arg0: index) -> i1 {
    %idx1 = index.constant 1
    %idx4294967294 = index.constant 4294967294
    %0 = index.minu %arg0, %idx4294967294
    %1 = index.add %0, %idx1
    %2 = index.cmp uge(%1, %idx1)
    return %2 : i1
  }
  func.func @add_unsigned_ov(%arg0: index) -> i1 {
    %idx1 = index.constant 1
    %idx4294967295 = index.constant 4294967295
    %0 = index.minu %arg0, %idx4294967295
    %1 = index.add %0, %idx1
    %2 = index.cmp uge(%1, %idx1)
    return %2 : i1
  }
  func.func @add_signed_ov(%arg0: index) -> i1 {
    %idx0 = index.constant 0
    %idx1 = index.constant 1
    %idx2147483647 = index.constant 2147483647
    %0 = index.minu %arg0, %idx2147483647
    %1 = index.add %0, %idx1
    %2 = index.cmp sge(%1, %idx0)
    return %2 : i1
  }
  func.func @add_big(%arg0: index) -> i1 {
    %idx1 = index.constant 1
    %idx12884901888 = index.constant 12884901888
    %idx12884967423 = index.constant 12884967423
    %0 = index.maxu %arg0, %idx12884901888
    %1 = index.minu %0, %idx12884967423
    %2 = index.add %1, %idx1
    %3 = index.cmp uge(%1, %idx12884901888)
    return %3 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> i1, sym_name = "add_same_for_both"}> ({
  ^bb0(%arg3: index):
    %18 = "index.constant"() <{value = 1 : index}> : () -> index
    %19 = "index.constant"() <{value = 4294967294 : index}> : () -> index
    %20 = "index.minu"(%arg3, %19) : (index, index) -> index
    %21 = "index.add"(%20, %18) : (index, index) -> index
    %22 = "index.cmp"(%21, %18) <{pred = #index<cmp_predicate uge>}> : (index, index) -> i1
    "func.return"(%22) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> i1, sym_name = "add_unsigned_ov"}> ({
  ^bb0(%arg2: index):
    %13 = "index.constant"() <{value = 1 : index}> : () -> index
    %14 = "index.constant"() <{value = 4294967295 : index}> : () -> index
    %15 = "index.minu"(%arg2, %14) : (index, index) -> index
    %16 = "index.add"(%15, %13) : (index, index) -> index
    %17 = "index.cmp"(%16, %13) <{pred = #index<cmp_predicate uge>}> : (index, index) -> i1
    "func.return"(%17) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> i1, sym_name = "add_signed_ov"}> ({
  ^bb0(%arg1: index):
    %7 = "index.constant"() <{value = 0 : index}> : () -> index
    %8 = "index.constant"() <{value = 1 : index}> : () -> index
    %9 = "index.constant"() <{value = 2147483647 : index}> : () -> index
    %10 = "index.minu"(%arg1, %9) : (index, index) -> index
    %11 = "index.add"(%10, %8) : (index, index) -> index
    %12 = "index.cmp"(%11, %7) <{pred = #index<cmp_predicate sge>}> : (index, index) -> i1
    "func.return"(%12) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> i1, sym_name = "add_big"}> ({
  ^bb0(%arg0: index):
    %0 = "index.constant"() <{value = 1 : index}> : () -> index
    %1 = "index.constant"() <{value = 12884901888 : index}> : () -> index
    %2 = "index.constant"() <{value = 12884967423 : index}> : () -> index
    %3 = "index.maxu"(%arg0, %1) : (index, index) -> index
    %4 = "index.minu"(%3, %2) : (index, index) -> index
    %5 = "index.add"(%4, %0) : (index, index) -> index
    %6 = "index.cmp"(%4, %1) <{pred = #index<cmp_predicate uge>}> : (index, index) -> i1
    "func.return"(%6) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
