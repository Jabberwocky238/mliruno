use super::*;

#[mlir::op(
    "arith.minui",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
        IsCommutative,
        SameOperandsAndResultType,
        Scalarizable,
        Tensorizable,
        Vectorizable
    ),
    effects(),
    types(
        "lhs" = Tp::Or(&[
            Tp::And(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::Not(&Tp::Int(
                    Some(0),
                    None
                ))
            ]),
            Tp::Index,
            Tp::Elem(&Tp::Or(&[
                Tp::And(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::Not(&Tp::Int(
                        Some(0),
                        None
                    ))
                ]),
                Tp::Index
            ]))
        ]),
        "rhs" = Tp::Or(&[
            Tp::And(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::Not(&Tp::Int(
                    Some(0),
                    None
                ))
            ]),
            Tp::Index,
            Tp::Elem(&Tp::Or(&[
                Tp::And(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::Not(&Tp::Int(
                        Some(0),
                        None
                    ))
                ]),
                Tp::Index
            ]))
        ]),
        "result" = Tp::Or(&[
            Tp::And(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::Not(&Tp::Int(
                    Some(0),
                    None
                ))
            ]),
            Tp::Index,
            Tp::Elem(&Tp::Or(&[
                Tp::And(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::Not(&Tp::Int(
                        Some(0),
                        None
                    ))
                ]),
                Tp::Index
            ]))
        ])
    )
)]
pub struct MinUI<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept minui_accept_0 {
            input: r#"func.func @vecdim_reduction_minui(%in: memref<256x512xi32>, %out: memref<256xi32>) {
 %cst = arith.constant -1 : i32
 affine.for %i = 0 to 256 {
   %final_red = affine.for %j = 0 to 512 iter_args(%red_iter = %cst) -> (i32) {
     %ld = affine.load %in[%i, %j] : memref<256x512xi32>
     %min = arith.minui %red_iter, %ld : i32
     affine.yield %min : i32
   }
   affine.store %final_red, %out[%i] : memref<256xi32>
 }
 return
}
"#,
            custom: r#"module {
  func.func @vecdim_reduction_minui(%arg0: memref<256x512xi32>, %arg1: memref<256xi32>) {
    %c-1_i32 = arith.constant -1 : i32
    affine.for %arg2 = 0 to 256 {
      %0 = affine.for %arg3 = 0 to 512 iter_args(%arg4 = %c-1_i32) -> (i32) {
        %1 = affine.load %arg0[%arg2, %arg3] : memref<256x512xi32>
        %2 = arith.minui %arg4, %1 : i32
        affine.yield %2 : i32
      }
      affine.store %0, %arg1[%arg2] : memref<256xi32>
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<() -> (0)>
#map2 = affine_map<() -> (512)>
#map3 = affine_map<(d0) -> (d0)>
#map4 = affine_map<() -> (256)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<256x512xi32>, memref<256xi32>) -> (), sym_name = "vecdim_reduction_minui"}> ({
  ^bb0(%arg0: memref<256x512xi32>, %arg1: memref<256xi32>):
    %0 = "arith.constant"() <{value = -1 : i32}> : () -> i32
    "affine.for"() <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map4}> ({
    ^bb0(%arg2: index):
      %1 = "affine.for"(%0) <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 1>, step = 1 : index, upperBoundMap = #map2}> ({
      ^bb0(%arg3: index, %arg4: i32):
        %2 = "affine.load"(%arg0, %arg2, %arg3) <{map = #map}> : (memref<256x512xi32>, index, index) -> i32
        %3 = "arith.minui"(%arg4, %2) : (i32, i32) -> i32
        "affine.yield"(%3) : (i32) -> ()
      }) : (i32) -> i32
      "affine.store"(%1, %arg1, %arg2) <{map = #map3}> : (i32, memref<256xi32>, index) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept minui_accept_1 {
            input: r#"func.func @minmaxi(%arg0 : i32, %arg1 : i32) -> i32 {
  %0 = arith.minsi %arg0, %arg1 : i32
  %1 = arith.maxsi %arg0, %arg1 : i32
  %2 = arith.minui %arg0, %arg1 : i32
  %3 = arith.maxui %arg0, %arg1 : i32
  return %0 : i32
}

func.func @minmaxf(%arg0 : f32, %arg1 : f32) -> f32 {
  %0 = arith.minimumf %arg0, %arg1 : f32
  %1 = arith.maximumf %arg0, %arg1 : f32
  %2 = arith.minnumf %arg0, %arg1 : f32
  %3 = arith.maxnumf %arg0, %arg1 : f32
  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @minmaxi(%arg0: i32, %arg1: i32) -> i32 {
    %0 = arith.minsi %arg0, %arg1 : i32
    %1 = arith.maxsi %arg0, %arg1 : i32
    %2 = arith.minui %arg0, %arg1 : i32
    %3 = arith.maxui %arg0, %arg1 : i32
    return %0 : i32
  }
  func.func @minmaxf(%arg0: f32, %arg1: f32) -> f32 {
    %0 = arith.minimumf %arg0, %arg1 : f32
    %1 = arith.maximumf %arg0, %arg1 : f32
    %2 = arith.minnumf %arg0, %arg1 : f32
    %3 = arith.maxnumf %arg0, %arg1 : f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "minmaxi"}> ({
  ^bb0(%arg2: i32, %arg3: i32):
    %4 = "arith.minsi"(%arg2, %arg3) : (i32, i32) -> i32
    %5 = "arith.maxsi"(%arg2, %arg3) : (i32, i32) -> i32
    %6 = "arith.minui"(%arg2, %arg3) : (i32, i32) -> i32
    %7 = "arith.maxui"(%arg2, %arg3) : (i32, i32) -> i32
    "func.return"(%4) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> f32, sym_name = "minmaxf"}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "arith.minimumf"(%arg0, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %1 = "arith.maximumf"(%arg0, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %2 = "arith.minnumf"(%arg0, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %3 = "arith.maxnumf"(%arg0, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept minui_accept_2 {
            input: r#"module attributes {
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [], []>, #spirv.resource_limits<>>
} {

func.func @bool_shift_div_rem_scalar(%arg0 : i1, %arg1 : i1) {
  %0 = arith.shli %arg0, %arg1 : i1
  %1 = arith.shrui %arg0, %arg1 : i1
  %2 = arith.shrsi %arg0, %arg1 : i1
  %3 = arith.divui %arg0, %arg1 : i1
  %4 = arith.divsi %arg0, %arg1 : i1
  %5 = arith.remui %arg0, %arg1 : i1
  %6 = arith.remsi %arg0, %arg1 : i1
  return
}

func.func @bool_minmax_scalar(%arg0 : i1, %arg1 : i1) {
  %0 = arith.maxui %arg0, %arg1 : i1
  %1 = arith.maxsi %arg0, %arg1 : i1
  %2 = arith.minui %arg0, %arg1 : i1
  %3 = arith.minsi %arg0, %arg1 : i1
  return
}

} // end module
"#,
            custom: r#"module attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [], []>, #spirv.resource_limits<>>} {
  func.func @bool_shift_div_rem_scalar(%arg0: i1, %arg1: i1) {
    %0 = arith.shli %arg0, %arg1 : i1
    %1 = arith.shrui %arg0, %arg1 : i1
    %2 = arith.shrsi %arg0, %arg1 : i1
    %3 = arith.divui %arg0, %arg1 : i1
    %4 = arith.divsi %arg0, %arg1 : i1
    %5 = arith.remui %arg0, %arg1 : i1
    %6 = arith.remsi %arg0, %arg1 : i1
    return
  }
  func.func @bool_minmax_scalar(%arg0: i1, %arg1: i1) {
    %0 = arith.maxui %arg0, %arg1 : i1
    %1 = arith.maxsi %arg0, %arg1 : i1
    %2 = arith.minui %arg0, %arg1 : i1
    %3 = arith.minsi %arg0, %arg1 : i1
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, i1) -> (), sym_name = "bool_shift_div_rem_scalar"}> ({
  ^bb0(%arg2: i1, %arg3: i1):
    %4 = "arith.shli"(%arg2, %arg3) <{overflowFlags = #arith.overflow<none>}> : (i1, i1) -> i1
    %5 = "arith.shrui"(%arg2, %arg3) : (i1, i1) -> i1
    %6 = "arith.shrsi"(%arg2, %arg3) : (i1, i1) -> i1
    %7 = "arith.divui"(%arg2, %arg3) : (i1, i1) -> i1
    %8 = "arith.divsi"(%arg2, %arg3) : (i1, i1) -> i1
    %9 = "arith.remui"(%arg2, %arg3) : (i1, i1) -> i1
    %10 = "arith.remsi"(%arg2, %arg3) : (i1, i1) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, i1) -> (), sym_name = "bool_minmax_scalar"}> ({
  ^bb0(%arg0: i1, %arg1: i1):
    %0 = "arith.maxui"(%arg0, %arg1) : (i1, i1) -> i1
    %1 = "arith.maxsi"(%arg0, %arg1) : (i1, i1) -> i1
    %2 = "arith.minui"(%arg0, %arg1) : (i1, i1) -> i1
    %3 = "arith.minsi"(%arg0, %arg1) : (i1, i1) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
}) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
    }
}
