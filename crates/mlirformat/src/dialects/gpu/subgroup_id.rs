#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Returns the subgroup id, i.e., the index of the current subgroup within the
/// workgroup.
///
/// Example:
///
/// ```mlir
/// %sgId = gpu.subgroup_id : index
/// ```
///
/// Executions where there are more than `upper_bound` subgroups per workgroup
/// cause undefined behavior. There is an implicit upper bound of `kMaxDim`
/// (currently uint32_t::max).
#[mlir::op(
    "gpu.subgroup_id",
    format = "(`upper_bound` $upper_bound^)? attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("upper_bound" = C::Index),
    kinds(results = [K::Index]),
    types("result" = Tp::Index)
)]
pub struct SubgroupIdOp<'a> {
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept subgroup_id_accept_0 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>
} {
  gpu.module @kernels {
    gpu.func @builtin_subgroup_id() kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %0 = gpu.subgroup_id : index
      gpu.return
    }
  }
}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>} {
  gpu.module @kernels {
    gpu.func @builtin_subgroup_id() kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %0 = gpu.subgroup_id : index
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "gpu.subgroup_id"() : () -> index
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>, sym_name = "builtin_subgroup_id"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept subgroup_id_accept_1 {
            input: r#"gpu.module @test_module {
func.func @subgroup_id() -> index {

  %subgroupId = gpu.subgroup_id : index
  func.return %subgroupId : index
}

func.func @subgroup_id_with_upper_bound() -> index {

  %subgroupId = gpu.subgroup_id upper_bound 4 : index
  func.return %subgroupId : index
}

func.func @subgroup_id_with_workgroup_sizes() -> index
    attributes {gpu.known_block_size = array<i32: 64, 4, 1>} {

  %subgroupId = gpu.subgroup_id upper_bound 4 : index
  func.return %subgroupId : index
}
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @subgroup_id() -> index {
      %0 = gpu.subgroup_id : index
      return %0 : index
    }
    func.func @subgroup_id_with_upper_bound() -> index {
      %0 = gpu.subgroup_id upper_bound 4 : index
      return %0 : index
    }
    func.func @subgroup_id_with_workgroup_sizes() -> index attributes {gpu.known_block_size = array<i32: 64, 4, 1>} {
      %0 = gpu.subgroup_id upper_bound 4 : index
      return %0 : index
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = () -> index, sym_name = "subgroup_id"}> ({
      %2 = "gpu.subgroup_id"() : () -> index
      "func.return"(%2) : (index) -> ()
    }) : () -> ()
    "func.func"() <{function_type = () -> index, sym_name = "subgroup_id_with_upper_bound"}> ({
      %1 = "gpu.subgroup_id"() <{upper_bound = 4 : index}> : () -> index
      "func.return"(%1) : (index) -> ()
    }) : () -> ()
    "func.func"() <{function_type = () -> index, sym_name = "subgroup_id_with_workgroup_sizes"}> ({
      %0 = "gpu.subgroup_id"() <{upper_bound = 4 : index}> : () -> index
      "func.return"(%0) : (index) -> ()
    }) {gpu.known_block_size = array<i32: 64, 4, 1>} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subgroup_id_accept_2 {
            input: r#"gpu.module @test {
gpu.func @load_gather_from_dyn_memref_subview(%dyn: memref<?xf16>, %offset: vector<1xindex>, %mask: vector<1xi1>, %dst: memref<1xf16>) {
  %c0 = arith.constant 0 : index
  %id = gpu.subgroup_id : index
  %src = memref.subview %dyn[%id][16][1] : memref<?xf16> to memref<16xf16, strided<[1], offset: ?>>


  %0 = xegpu.load %src[%offset], %mask <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>}>
      : memref<16xf16, strided<[1], offset: ?>>, vector<1xindex>, vector<1xi1> -> vector<1xf16>
  vector.store %0, %dst[%c0] : memref<1xf16>, vector<1xf16>
  gpu.return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    gpu.func @load_gather_from_dyn_memref_subview(%arg0: memref<?xf16>, %arg1: vector<1xindex>, %arg2: vector<1xi1>, %arg3: memref<1xf16>) {
      %c0 = arith.constant 0 : index
      %0 = gpu.subgroup_id : index
      %subview = memref.subview %arg0[%0] [16] [1] : memref<?xf16> to memref<16xf16, strided<[1], offset: ?>>
      %1 = xegpu.load %subview[%arg1], %arg2 <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>}> : memref<16xf16, strided<[1], offset: ?>>, vector<1xindex>, vector<1xi1> -> vector<1xf16>
      vector.store %1, %arg3[%c0] : memref<1xf16>, vector<1xf16>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "gpu.func"() <{function_type = (memref<?xf16>, vector<1xindex>, vector<1xi1>, memref<1xf16>) -> ()}> ({
    ^bb0(%arg0: memref<?xf16>, %arg1: vector<1xindex>, %arg2: vector<1xi1>, %arg3: memref<1xf16>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "gpu.subgroup_id"() : () -> index
      %2 = "memref.subview"(%arg0, %1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 16>, static_strides = array<i64: 1>}> : (memref<?xf16>, index) -> memref<16xf16, strided<[1], offset: ?>>
      %3 = "xegpu.load"(%2, %arg1, %arg2) <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>}> : (memref<16xf16, strided<[1], offset: ?>>, vector<1xindex>, vector<1xi1>) -> vector<1xf16>
      "vector.store"(%3, %arg3, %0) : (vector<1xf16>, memref<1xf16>, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "load_gather_from_dyn_memref_subview"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
