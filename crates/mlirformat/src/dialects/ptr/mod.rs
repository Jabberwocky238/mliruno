//! The `ptr` dialect, as upstream's `PtrOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::op::Op;
use crate::op::Parse;
use crate::op::Print;
use crate::Type;
use crate::mlir;
use crate::parse::Parser;
use crate::parse::R;
use crate::print::Printer;
use crate::ValueId;
use core::fmt;
use core::fmt::Write;
use mlirformat::Attribute;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::Str;
use mlirformat::__Vec as Vec;

mod _syntax;
pub use _syntax::*;
mod _types;
pub use _types::*;
mod constant;
pub use constant::*;
mod from_ptr;
pub use from_ptr::*;
mod gather;
pub use gather::*;
mod get_metadata;
pub use get_metadata::*;
mod load;
pub use load::*;
mod masked_load;
pub use masked_load::*;
mod masked_store;
pub use masked_store::*;
mod ptr_add;
pub use ptr_add::*;
mod ptr_diff;
pub use ptr_diff::*;
mod scatter;
pub use scatter::*;
mod store;
pub use store::*;
mod to_ptr;
pub use to_ptr::*;
mod type_offset;
pub use type_offset::*;

/// The `ptr` dialect.
#[mlir::dialect(
    "ptr",
    ops = [
        ConstantOp<'a>,
        crate::dialects::ptr::FromPtrOp<'a>,
        GatherOp<'a>,
        crate::dialects::ptr::GetMetadataOp<'a>,
        LoadOp<'a>,
        MaskedLoadOp<'a>,
        MaskedStoreOp<'a>,
        PtrAddOp<'a>,
        PtrDiffOp<'a>,
        ScatterOp<'a>,
        StoreOp<'a>,
        ToPtrOp<'a>,
        TypeOffsetOp<'a>
    ],
    verifier,
    interfaces = [
        MemoryEffectOpInterface(
            LoadOp,
            StoreOp,
            GatherOp,
            ScatterOp,
            MaskedLoadOp,
            MaskedStoreOp
        )
    ]
)]
pub enum PtrDialect<'a> {}

// the dialect's verification rules (registered with the dialect by MlirOpt::upstream)
mod _verify;

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ptr_dialect_cover_0 {
            input: r#"/// Check op assembly.
func.func @ptr_add_type_offset(%ptr: !ptr.ptr<#ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space> {
  %off = ptr.type_offset f32 : index
  %res = ptr.ptr_add %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  %res0 = ptr.ptr_add none %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  %res1 = ptr.ptr_add nusw %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  %res2 = ptr.ptr_add nuw %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  %res3 = ptr.ptr_add inbounds %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  return %res : !ptr.ptr<#ptr.generic_space>
}

/// Check cast ops assembly.
func.func @cast_ops(%mr: memref<f32, #ptr.generic_space>) -> memref<f32, #ptr.generic_space> {
  %ptr = ptr.to_ptr %mr : memref<f32, #ptr.generic_space> -> !ptr.ptr<#ptr.generic_space>
  %mda = ptr.get_metadata %mr : memref<f32, #ptr.generic_space>
  %res = ptr.from_ptr %ptr metadata %mda : !ptr.ptr<#ptr.generic_space> -> memref<f32, #ptr.generic_space>
  %mr0 = ptr.from_ptr %ptr : !ptr.ptr<#ptr.generic_space> -> memref<f32, #ptr.generic_space>
  return %res : memref<f32, #ptr.generic_space>
}

/// Check load ops assembly.
func.func @load_ops(%arg0: !ptr.ptr<#ptr.generic_space>) -> (f32, f32, f32, f32, f32, i64, i32) {
  %0 = ptr.load %arg0 : !ptr.ptr<#ptr.generic_space> -> f32
  %1 = ptr.load volatile %arg0 : !ptr.ptr<#ptr.generic_space> -> f32
  %2 = ptr.load %arg0 nontemporal : !ptr.ptr<#ptr.generic_space> -> f32
  %3 = ptr.load %arg0 invariant : !ptr.ptr<#ptr.generic_space> -> f32
  %4 = ptr.load %arg0 invariant_group : !ptr.ptr<#ptr.generic_space> -> f32
  %5 = ptr.load %arg0 atomic monotonic alignment = 8 : !ptr.ptr<#ptr.generic_space> -> i64
  %6 = ptr.load volatile %arg0 atomic syncscope("workgroup") acquire nontemporal alignment = 4 : !ptr.ptr<#ptr.generic_space> -> i32
  return %0, %1, %2, %3, %4, %5, %6 : f32, f32, f32, f32, f32, i64, i32
}

/// Check store ops assembly.
func.func @store_ops(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: f32, %arg2: i64, %arg3: i32) {
  ptr.store %arg1, %arg0 : f32, !ptr.ptr<#ptr.generic_space>
  ptr.store volatile %arg1, %arg0 : f32, !ptr.ptr<#ptr.generic_space>
  ptr.store %arg1, %arg0 nontemporal : f32, !ptr.ptr<#ptr.generic_space>
  ptr.store %arg1, %arg0 invariant_group : f32, !ptr.ptr<#ptr.generic_space>
  ptr.store %arg2, %arg0 atomic monotonic alignment = 8 : i64, !ptr.ptr<#ptr.generic_space>
  ptr.store volatile %arg3, %arg0 atomic syncscope("workgroup") release nontemporal alignment = 4 : i32, !ptr.ptr<#ptr.generic_space>
  return
}

/// Test load operations with llvm.address_space memory space
func.func @llvm_load(%arg0: !ptr.ptr<#llvm.address_space<1>>) -> (f32, i32) {
  %0 = ptr.load %arg0 : !ptr.ptr<#llvm.address_space<1>> -> f32
  %1 = ptr.load volatile %arg0 atomic acquire alignment = 4 : !ptr.ptr<#llvm.address_space<1>> -> i32
  return %0, %1 : f32, i32
}

/// Test store operations with llvm.address_space memory space
func.func @llvm_store(%arg0: !ptr.ptr<#llvm.address_space<2>>, %arg1: f32, %arg2: i64) {
  ptr.store %arg1, %arg0 : f32, !ptr.ptr<#llvm.address_space<2>>
  ptr.store %arg2, %arg0 atomic release alignment = 8 : i64, !ptr.ptr<#llvm.address_space<2>>
  return
}

/// Test gather operations
func.func @gather_ops(%ptrs: vector<4x!ptr.ptr<#ptr.generic_space>>, %mask: vector<4xi1>, %passthrough: vector<4xf32>) -> vector<4xf32> {
  %0 = ptr.gather %ptrs, %mask, %passthrough : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
  %1 = ptr.gather %ptrs, %mask, %passthrough alignment = 8 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
  return %0 : vector<4xf32>
}

/// Test gather operations with tensors
func.func @gather_ops_tensor(%ptrs: tensor<8x!ptr.ptr<#ptr.generic_space>>, %mask: tensor<8xi1>, %passthrough: tensor<8xi32>) -> tensor<8xi32> {
  %0 = ptr.gather %ptrs, %mask, %passthrough : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
  %1 = ptr.gather %ptrs, %mask, %passthrough alignment = 4 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
  return %0 : tensor<8xi32>
}

/// Test scatter operations
func.func @scatter_ops(%value: vector<4xf32>, %ptrs: vector<4x!ptr.ptr<#ptr.generic_space>>, %mask: vector<4xi1>) {
  ptr.scatter %value, %ptrs, %mask : vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
  ptr.scatter %value, %ptrs, %mask alignment = 16 : vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
  return
}

/// Test scatter operations with tensors
func.func @scatter_ops_tensor(%value: tensor<8xi64>, %ptrs: tensor<8x!ptr.ptr<#ptr.generic_space>>, %mask: tensor<8xi1>) {
  ptr.scatter %value, %ptrs, %mask : tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>
  ptr.scatter %value, %ptrs, %mask alignment = 8 : tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>
  return
}

/// Test masked load operations
func.func @masked_load_ops(%ptr: !ptr.ptr<#ptr.generic_space>, %mask: vector<4xi1>, %passthrough: vector<4xf32>) -> vector<4xf32> {
  %0 = ptr.masked_load %ptr, %mask, %passthrough : !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
  %1 = ptr.masked_load %ptr, %mask, %passthrough alignment = 16 : !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
  return %0 : vector<4xf32>
}

/// Test masked load operations with tensors
func.func @masked_load_ops_tensor(%ptr: !ptr.ptr<#ptr.generic_space>, %mask: tensor<8xi1>, %passthrough: tensor<8xi32>) -> tensor<8xi32> {
  %0 = ptr.masked_load %ptr, %mask, %passthrough : !ptr.ptr<#ptr.generic_space> -> tensor<8xi32>
  %1 = ptr.masked_load %ptr, %mask, %passthrough alignment = 4 : !ptr.ptr<#ptr.generic_space> -> tensor<8xi32>
  return %0 : tensor<8xi32>
}

/// Test masked store operations
func.func @masked_store_ops(%value: vector<4xf32>, %ptr: !ptr.ptr<#ptr.generic_space>, %mask: vector<4xi1>) {
  ptr.masked_store %value, %ptr, %mask : vector<4xf32>, !ptr.ptr<#ptr.generic_space>
  ptr.masked_store %value, %ptr, %mask alignment = 32 : vector<4xf32>, !ptr.ptr<#ptr.generic_space>
  return
}

/// Test masked store operations with tensors
func.func @masked_store_ops_tensor(%value: tensor<8xi64>, %ptr: !ptr.ptr<#ptr.generic_space>, %mask: tensor<8xi1>) {
  ptr.masked_store %value, %ptr, %mask : tensor<8xi64>, !ptr.ptr<#ptr.generic_space>
  ptr.masked_store %value, %ptr, %mask alignment = 8 : tensor<8xi64>, !ptr.ptr<#ptr.generic_space>
  return
}

/// Test operations with LLVM address space
func.func @llvm_masked_ops(%ptr: !ptr.ptr<#llvm.address_space<3>>, %ptrs: vector<4x!ptr.ptr<#llvm.address_space<3>>>,
                           %mask: vector<4xi1>, %value: vector<4xf32>, %passthrough: vector<4xf32>) -> vector<4xf32> {
  // Gather from shared memory (address space 3)
  %0 = ptr.gather %ptrs, %mask, %passthrough alignment = 4 : vector<4x!ptr.ptr<#llvm.address_space<3>>> -> vector<4xf32>
  // Scatter to shared memory
  ptr.scatter %value, %ptrs, %mask alignment = 4 : vector<4xf32>, vector<4x!ptr.ptr<#llvm.address_space<3>>>
  // Masked load from shared memory
  %1 = ptr.masked_load %ptr, %mask, %passthrough alignment = 4 : !ptr.ptr<#llvm.address_space<3>> -> vector<4xf32>
  // Masked store to shared memory
  ptr.masked_store %value, %ptr, %mask alignment = 4 : vector<4xf32>, !ptr.ptr<#llvm.address_space<3>>
  return %0 : vector<4xf32>
}

/// Test ptr_add with shaped operands (vectors)
func.func @ptr_add_vector(%ptrs: vector<4x!ptr.ptr<#ptr.generic_space>>, %offsets: vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  %res0 = ptr.ptr_add none %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  %res1 = ptr.ptr_add nusw %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  %res2 = ptr.ptr_add nuw %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  %res3 = ptr.ptr_add inbounds %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  return %res : vector<4x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with shaped operands (tensors)
func.func @ptr_add_tensor(%ptrs: tensor<8x!ptr.ptr<#ptr.generic_space>>, %offsets: tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offsets : tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi64>
  return %res : tensor<8x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with 2D tensors
func.func @ptr_add_tensor_2d(%ptrs: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %offsets: tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offsets : tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>
  %res1 = ptr.ptr_add nuw %ptrs, %offsets : tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>
  return %res : tensor<4x8x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with scalar base and shaped offsets (vectors)
func.func @ptr_add_scalar_base_vector_offsets(%ptr: !ptr.ptr<#ptr.generic_space>, %offsets: vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  %res0 = ptr.ptr_add none %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  %res1 = ptr.ptr_add nusw %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  %res2 = ptr.ptr_add nuw %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  %res3 = ptr.ptr_add inbounds %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  return %res : vector<4x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with scalar base and shaped offsets (tensors)
func.func @ptr_add_scalar_base_tensor_offsets(%ptr: !ptr.ptr<#ptr.generic_space>, %offsets: tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  %res0 = ptr.ptr_add none %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  %res1 = ptr.ptr_add nusw %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  %res2 = ptr.ptr_add nuw %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  %res3 = ptr.ptr_add inbounds %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  return %res : tensor<8x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with shaped base and scalar offset (vectors)
func.func @ptr_add_vector_base_scalar_offset(%ptrs: vector<4x!ptr.ptr<#ptr.generic_space>>, %offset: index) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  %res0 = ptr.ptr_add none %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  %res1 = ptr.ptr_add nusw %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  %res2 = ptr.ptr_add nuw %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  %res3 = ptr.ptr_add inbounds %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  return %res : vector<4x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with shaped base and scalar offset (tensors)
func.func @ptr_add_tensor_base_scalar_offset(%ptrs: tensor<8x!ptr.ptr<#ptr.generic_space>>, %offset: i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  %res0 = ptr.ptr_add none %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  %res1 = ptr.ptr_add nusw %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  %res2 = ptr.ptr_add nuw %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  %res3 = ptr.ptr_add inbounds %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  return %res : tensor<8x!ptr.ptr<#ptr.generic_space>>
}

/// Test constant operations with null pointer
func.func @constant_null_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>) {
  %null_generic = ptr.constant #ptr.null : !ptr.ptr<#ptr.generic_space>
  %null_as1 = ptr.constant #ptr.null : !ptr.ptr<#llvm.address_space<1>>
  return %null_generic, %null_as1 : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>
}

/// Test constant operations with address values
func.func @constant_address_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>) {
  %addr_0 = ptr.constant #ptr.address<0> : !ptr.ptr<#ptr.generic_space>
  %addr_1000 = ptr.constant #ptr.address<0x1000> : !ptr.ptr<#llvm.address_space<1>>
  %addr_deadbeef = ptr.constant #ptr.address<0xDEADBEEF> : !ptr.ptr<#llvm.address_space<3>>
  return %addr_0, %addr_1000, %addr_deadbeef : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>
}

/// Test constant operations with large address values
func.func @constant_large_address_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>) {
  %addr_max32 = ptr.constant #ptr.address<0xFFFFFFFF> : !ptr.ptr<#ptr.generic_space>
  %addr_large = ptr.constant #ptr.address<0x123456789ABCDEF0> : !ptr.ptr<#llvm.address_space<0>>
  return %addr_max32, %addr_large : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>
}

/// Test ptr_diff operations with scalar pointers
func.func @ptr_diff_scalar_ops(%ptr1: !ptr.ptr<#ptr.generic_space>, %ptr2: !ptr.ptr<#ptr.generic_space>) -> (i64, index, i32) {
  %diff_i64 = ptr.ptr_diff %ptr1, %ptr2 : !ptr.ptr<#ptr.generic_space> -> i64
  %diff_index = ptr.ptr_diff %ptr1, %ptr2 : !ptr.ptr<#ptr.generic_space> -> index
  %diff_i32 = ptr.ptr_diff nuw %ptr1, %ptr2 : !ptr.ptr<#ptr.generic_space> -> i32
  return %diff_i64, %diff_index, %diff_i32 : i64, index, i32
}

/// Test ptr_diff operations with vector pointers
func.func @ptr_diff_vector_ops(%ptrs1: vector<4x!ptr.ptr<#ptr.generic_space>>, %ptrs2: vector<4x!ptr.ptr<#ptr.generic_space>>) -> (vector<4xi64>, vector<4xindex>) {
  %diff_i64 = ptr.ptr_diff none %ptrs1, %ptrs2 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xi64>
  %diff_index = ptr.ptr_diff %ptrs1, %ptrs2 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xindex>
  return %diff_i64, %diff_index : vector<4xi64>, vector<4xindex>
}

/// Test ptr_diff operations with tensor pointers
func.func @ptr_diff_tensor_ops(%ptrs1: tensor<8x!ptr.ptr<#ptr.generic_space>>, %ptrs2: tensor<8x!ptr.ptr<#ptr.generic_space>>) -> (tensor<8xi64>, tensor<8xi32>) {
  %diff_i64 = ptr.ptr_diff nsw %ptrs1, %ptrs2 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi64>
  %diff_i32 = ptr.ptr_diff nsw | nuw %ptrs1, %ptrs2 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
  return %diff_i64, %diff_i32 : tensor<8xi64>, tensor<8xi32>
}

/// Test ptr_diff operations with 2D tensor pointers
func.func @ptr_diff_tensor_2d_ops(%ptrs1: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %ptrs2: tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> tensor<4x8xi64> {
  %diff = ptr.ptr_diff %ptrs1, %ptrs2 : tensor<4x8x!ptr.ptr<#ptr.generic_space>> -> tensor<4x8xi64>
  return %diff : tensor<4x8xi64>
}
"#,
            custom: r#"module {
  func.func @ptr_add_type_offset(%arg0: !ptr.ptr<#ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space> {
    %0 = ptr.type_offset f32 : index
    %1 = ptr.ptr_add %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    %2 = ptr.ptr_add %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    %3 = ptr.ptr_add nusw %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    %4 = ptr.ptr_add nuw %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    %5 = ptr.ptr_add inbounds %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    return %1 : !ptr.ptr<#ptr.generic_space>
  }
  func.func @cast_ops(%arg0: memref<f32, #ptr.generic_space>) -> memref<f32, #ptr.generic_space> {
    %0 = ptr.to_ptr %arg0 : memref<f32, #ptr.generic_space> -> <#ptr.generic_space>
    %1 = ptr.get_metadata %arg0 : memref<f32, #ptr.generic_space>
    %2 = ptr.from_ptr %0 metadata %1 : <#ptr.generic_space> -> memref<f32, #ptr.generic_space>
    %3 = ptr.from_ptr %0 : <#ptr.generic_space> -> memref<f32, #ptr.generic_space>
    return %2 : memref<f32, #ptr.generic_space>
  }
  func.func @load_ops(%arg0: !ptr.ptr<#ptr.generic_space>) -> (f32, f32, f32, f32, f32, i64, i32) {
    %0 = ptr.load %arg0 : !ptr.ptr<#ptr.generic_space> -> f32
    %1 = ptr.load volatile %arg0 : !ptr.ptr<#ptr.generic_space> -> f32
    %2 = ptr.load %arg0 nontemporal : !ptr.ptr<#ptr.generic_space> -> f32
    %3 = ptr.load %arg0 invariant : !ptr.ptr<#ptr.generic_space> -> f32
    %4 = ptr.load %arg0 invariant_group : !ptr.ptr<#ptr.generic_space> -> f32
    %5 = ptr.load %arg0 atomic monotonic alignment = 8 : !ptr.ptr<#ptr.generic_space> -> i64
    %6 = ptr.load volatile %arg0 atomic syncscope("workgroup") acquire nontemporal alignment = 4 : !ptr.ptr<#ptr.generic_space> -> i32
    return %0, %1, %2, %3, %4, %5, %6 : f32, f32, f32, f32, f32, i64, i32
  }
  func.func @store_ops(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: f32, %arg2: i64, %arg3: i32) {
    ptr.store %arg1, %arg0 : f32, !ptr.ptr<#ptr.generic_space>
    ptr.store volatile %arg1, %arg0 : f32, !ptr.ptr<#ptr.generic_space>
    ptr.store %arg1, %arg0 nontemporal : f32, !ptr.ptr<#ptr.generic_space>
    ptr.store %arg1, %arg0 invariant_group : f32, !ptr.ptr<#ptr.generic_space>
    ptr.store %arg2, %arg0 atomic monotonic alignment = 8 : i64, !ptr.ptr<#ptr.generic_space>
    ptr.store volatile %arg3, %arg0 atomic syncscope("workgroup") release nontemporal alignment = 4 : i32, !ptr.ptr<#ptr.generic_space>
    return
  }
  func.func @llvm_load(%arg0: !ptr.ptr<#llvm.address_space<1>>) -> (f32, i32) {
    %0 = ptr.load %arg0 : !ptr.ptr<#llvm.address_space<1>> -> f32
    %1 = ptr.load volatile %arg0 atomic acquire alignment = 4 : !ptr.ptr<#llvm.address_space<1>> -> i32
    return %0, %1 : f32, i32
  }
  func.func @llvm_store(%arg0: !ptr.ptr<#llvm.address_space<2>>, %arg1: f32, %arg2: i64) {
    ptr.store %arg1, %arg0 : f32, !ptr.ptr<#llvm.address_space<2>>
    ptr.store %arg2, %arg0 atomic release alignment = 8 : i64, !ptr.ptr<#llvm.address_space<2>>
    return
  }
  func.func @gather_ops(%arg0: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg1: vector<4xi1>, %arg2: vector<4xf32>) -> vector<4xf32> {
    %0 = ptr.gather %arg0, %arg1, %arg2 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
    %1 = ptr.gather %arg0, %arg1, %arg2 alignment = 8 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @gather_ops_tensor(%arg0: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<8xi1>, %arg2: tensor<8xi32>) -> tensor<8xi32> {
    %0 = ptr.gather %arg0, %arg1, %arg2 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
    %1 = ptr.gather %arg0, %arg1, %arg2 alignment = 4 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
    return %0 : tensor<8xi32>
  }
  func.func @scatter_ops(%arg0: vector<4xf32>, %arg1: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg2: vector<4xi1>) {
    ptr.scatter %arg0, %arg1, %arg2 : vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
    ptr.scatter %arg0, %arg1, %arg2 alignment = 16 : vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
    return
  }
  func.func @scatter_ops_tensor(%arg0: tensor<8xi64>, %arg1: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg2: tensor<8xi1>) {
    ptr.scatter %arg0, %arg1, %arg2 : tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>
    ptr.scatter %arg0, %arg1, %arg2 alignment = 8 : tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>
    return
  }
  func.func @masked_load_ops(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: vector<4xi1>, %arg2: vector<4xf32>) -> vector<4xf32> {
    %0 = ptr.masked_load %arg0, %arg1, %arg2 : !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
    %1 = ptr.masked_load %arg0, %arg1, %arg2 alignment = 16 : !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @masked_load_ops_tensor(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: tensor<8xi1>, %arg2: tensor<8xi32>) -> tensor<8xi32> {
    %0 = ptr.masked_load %arg0, %arg1, %arg2 : !ptr.ptr<#ptr.generic_space> -> tensor<8xi32>
    %1 = ptr.masked_load %arg0, %arg1, %arg2 alignment = 4 : !ptr.ptr<#ptr.generic_space> -> tensor<8xi32>
    return %0 : tensor<8xi32>
  }
  func.func @masked_store_ops(%arg0: vector<4xf32>, %arg1: !ptr.ptr<#ptr.generic_space>, %arg2: vector<4xi1>) {
    ptr.masked_store %arg0, %arg1, %arg2 : vector<4xf32>, !ptr.ptr<#ptr.generic_space>
    ptr.masked_store %arg0, %arg1, %arg2 alignment = 32 : vector<4xf32>, !ptr.ptr<#ptr.generic_space>
    return
  }
  func.func @masked_store_ops_tensor(%arg0: tensor<8xi64>, %arg1: !ptr.ptr<#ptr.generic_space>, %arg2: tensor<8xi1>) {
    ptr.masked_store %arg0, %arg1, %arg2 : tensor<8xi64>, !ptr.ptr<#ptr.generic_space>
    ptr.masked_store %arg0, %arg1, %arg2 alignment = 8 : tensor<8xi64>, !ptr.ptr<#ptr.generic_space>
    return
  }
  func.func @llvm_masked_ops(%arg0: !ptr.ptr<#llvm.address_space<3>>, %arg1: vector<4x!ptr.ptr<#llvm.address_space<3>>>, %arg2: vector<4xi1>, %arg3: vector<4xf32>, %arg4: vector<4xf32>) -> vector<4xf32> {
    %0 = ptr.gather %arg1, %arg2, %arg4 alignment = 4 : vector<4x!ptr.ptr<#llvm.address_space<3>>> -> vector<4xf32>
    ptr.scatter %arg3, %arg1, %arg2 alignment = 4 : vector<4xf32>, vector<4x!ptr.ptr<#llvm.address_space<3>>>
    %1 = ptr.masked_load %arg0, %arg2, %arg4 alignment = 4 : !ptr.ptr<#llvm.address_space<3>> -> vector<4xf32>
    ptr.masked_store %arg3, %arg0, %arg2 alignment = 4 : vector<4xf32>, !ptr.ptr<#llvm.address_space<3>>
    return %0 : vector<4xf32>
  }
  func.func @ptr_add_vector(%arg0: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg1: vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    %1 = ptr.ptr_add %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    %2 = ptr.ptr_add nusw %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    %3 = ptr.ptr_add nuw %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    return %0 : vector<4x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_tensor(%arg0: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi64>
    return %0 : tensor<8x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_tensor_2d(%arg0: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>
    %1 = ptr.ptr_add nuw %arg0, %arg1 : tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>
    return %0 : tensor<4x8x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_scalar_base_vector_offsets(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    %1 = ptr.ptr_add %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    %2 = ptr.ptr_add nusw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    %3 = ptr.ptr_add nuw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    return %0 : vector<4x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_scalar_base_tensor_offsets(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    %1 = ptr.ptr_add %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    %2 = ptr.ptr_add nusw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    %3 = ptr.ptr_add nuw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    return %0 : tensor<8x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_vector_base_scalar_offset(%arg0: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg1: index) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    %1 = ptr.ptr_add %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    %2 = ptr.ptr_add nusw %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    %3 = ptr.ptr_add nuw %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    return %0 : vector<4x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_tensor_base_scalar_offset(%arg0: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg1: i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    %1 = ptr.ptr_add %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    %2 = ptr.ptr_add nusw %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    %3 = ptr.ptr_add nuw %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    return %0 : tensor<8x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @constant_null_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>) {
    %0 = ptr.constant #ptr.null : !ptr.ptr<#ptr.generic_space>
    %1 = ptr.constant #ptr.null : !ptr.ptr<#llvm.address_space<1>>
    return %0, %1 : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>
  }
  func.func @constant_address_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>) {
    %0 = ptr.constant #ptr.address<0> : !ptr.ptr<#ptr.generic_space>
    %1 = ptr.constant #ptr.address<4096> : !ptr.ptr<#llvm.address_space<1>>
    %2 = ptr.constant #ptr.address<3735928559> : !ptr.ptr<#llvm.address_space<3>>
    return %0, %1, %2 : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>
  }
  func.func @constant_large_address_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>) {
    %0 = ptr.constant #ptr.address<4294967295> : !ptr.ptr<#ptr.generic_space>
    %1 = ptr.constant #ptr.address<1311768467463790320> : !ptr.ptr<#llvm.address_space<0>>
    return %0, %1 : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>
  }
  func.func @ptr_diff_scalar_ops(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: !ptr.ptr<#ptr.generic_space>) -> (i64, index, i32) {
    %0 = ptr.ptr_diff %arg0, %arg1 : !ptr.ptr<#ptr.generic_space> -> i64
    %1 = ptr.ptr_diff %arg0, %arg1 : !ptr.ptr<#ptr.generic_space> -> index
    %2 = ptr.ptr_diff nuw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space> -> i32
    return %0, %1, %2 : i64, index, i32
  }
  func.func @ptr_diff_vector_ops(%arg0: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg1: vector<4x!ptr.ptr<#ptr.generic_space>>) -> (vector<4xi64>, vector<4xindex>) {
    %0 = ptr.ptr_diff %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xi64>
    %1 = ptr.ptr_diff %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xindex>
    return %0, %1 : vector<4xi64>, vector<4xindex>
  }
  func.func @ptr_diff_tensor_ops(%arg0: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<8x!ptr.ptr<#ptr.generic_space>>) -> (tensor<8xi64>, tensor<8xi32>) {
    %0 = ptr.ptr_diff nsw %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi64>
    %1 = ptr.ptr_diff nuw|nsw %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
    return %0, %1 : tensor<8xi64>, tensor<8xi32>
  }
  func.func @ptr_diff_tensor_2d_ops(%arg0: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> tensor<4x8xi64> {
    %0 = ptr.ptr_diff %arg0, %arg1 : tensor<4x8x!ptr.ptr<#ptr.generic_space>> -> tensor<4x8xi64>
    return %0 : tensor<4x8xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space>, sym_name = "ptr_add_type_offset"}> ({
  ^bb0(%arg61: !ptr.ptr<#ptr.generic_space>):
    %66 = "ptr.type_offset"() <{elementType = f32}> : () -> index
    %67 = "ptr.ptr_add"(%arg61, %66) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %68 = "ptr.ptr_add"(%arg61, %66) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %69 = "ptr.ptr_add"(%arg61, %66) <{flags = 1 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %70 = "ptr.ptr_add"(%arg61, %66) <{flags = 2 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %71 = "ptr.ptr_add"(%arg61, %66) <{flags = 3 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    "func.return"(%67) : (!ptr.ptr<#ptr.generic_space>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<f32, #ptr.generic_space>) -> memref<f32, #ptr.generic_space>, sym_name = "cast_ops"}> ({
  ^bb0(%arg60: memref<f32, #ptr.generic_space>):
    %62 = "ptr.to_ptr"(%arg60) : (memref<f32, #ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space>
    %63 = "ptr.get_metadata"(%arg60) : (memref<f32, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<f32, #ptr.generic_space>>
    %64 = "ptr.from_ptr"(%62, %63) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr_metadata<memref<f32, #ptr.generic_space>>) -> memref<f32, #ptr.generic_space>
    %65 = "ptr.from_ptr"(%62) : (!ptr.ptr<#ptr.generic_space>) -> memref<f32, #ptr.generic_space>
    "func.return"(%64) : (memref<f32, #ptr.generic_space>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>) -> (f32, f32, f32, f32, f32, i64, i32), sym_name = "load_ops"}> ({
  ^bb0(%arg59: !ptr.ptr<#ptr.generic_space>):
    %55 = "ptr.load"(%arg59) <{alignment = [], invariant = false, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %56 = "ptr.load"(%arg59) <{alignment = [], invariant = false, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %57 = "ptr.load"(%arg59) <{alignment = [], invariant = false, invariantGroup = false, nontemporal, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %58 = "ptr.load"(%arg59) <{alignment = [], invariant, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %59 = "ptr.load"(%arg59) <{alignment = [], invariant = false, invariantGroup, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %60 = "ptr.load"(%arg59) <{alignment = [8], invariant = false, invariantGroup = false, nontemporal = false, ordering = 2 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> i64
    %61 = "ptr.load"(%arg59) <{alignment = [4], invariant = false, invariantGroup = false, nontemporal, ordering = 3 : i32, syncscope = "workgroup", volatile_}> : (!ptr.ptr<#ptr.generic_space>) -> i32
    "func.return"(%55, %56, %57, %58, %59, %60, %61) : (f32, f32, f32, f32, f32, i64, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, f32, i64, i32) -> (), sym_name = "store_ops"}> ({
  ^bb0(%arg55: !ptr.ptr<#ptr.generic_space>, %arg56: f32, %arg57: i64, %arg58: i32):
    "ptr.store"(%arg56, %arg55) <{alignment = [], invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg56, %arg55) <{alignment = [], invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_}> : (f32, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg56, %arg55) <{alignment = [], invariantGroup = false, nontemporal, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg56, %arg55) <{alignment = [], invariantGroup, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg57, %arg55) <{alignment = [8], invariantGroup = false, nontemporal = false, ordering = 2 : i32, volatile_ = false}> : (i64, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg58, %arg55) <{alignment = [4], invariantGroup = false, nontemporal, ordering = 4 : i32, syncscope = "workgroup", volatile_}> : (i32, !ptr.ptr<#ptr.generic_space>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#llvm.address_space<1>>) -> (f32, i32), sym_name = "llvm_load"}> ({
  ^bb0(%arg54: !ptr.ptr<#llvm.address_space<1>>):
    %53 = "ptr.load"(%arg54) <{alignment = [], invariant = false, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#llvm.address_space<1>>) -> f32
    %54 = "ptr.load"(%arg54) <{alignment = [4], invariant = false, invariantGroup = false, nontemporal = false, ordering = 3 : i32, volatile_}> : (!ptr.ptr<#llvm.address_space<1>>) -> i32
    "func.return"(%53, %54) : (f32, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#llvm.address_space<2>>, f32, i64) -> (), sym_name = "llvm_store"}> ({
  ^bb0(%arg51: !ptr.ptr<#llvm.address_space<2>>, %arg52: f32, %arg53: i64):
    "ptr.store"(%arg52, %arg51) <{alignment = [], invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#llvm.address_space<2>>) -> ()
    "ptr.store"(%arg53, %arg51) <{alignment = [8], invariantGroup = false, nontemporal = false, ordering = 4 : i32, volatile_ = false}> : (i64, !ptr.ptr<#llvm.address_space<2>>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>, sym_name = "gather_ops"}> ({
  ^bb0(%arg48: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg49: vector<4xi1>, %arg50: vector<4xf32>):
    %51 = "ptr.gather"(%arg48, %arg49, %arg50) <{alignment = []}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    %52 = "ptr.gather"(%arg48, %arg49, %arg50) <{alignment = [8]}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "func.return"(%51) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>, sym_name = "gather_ops_tensor"}> ({
  ^bb0(%arg45: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg46: tensor<8xi1>, %arg47: tensor<8xi32>):
    %49 = "ptr.gather"(%arg45, %arg46, %arg47) <{alignment = []}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>
    %50 = "ptr.gather"(%arg45, %arg46, %arg47) <{alignment = [4]}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>
    "func.return"(%49) : (tensor<8xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>) -> (), sym_name = "scatter_ops"}> ({
  ^bb0(%arg42: vector<4xf32>, %arg43: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg44: vector<4xi1>):
    "ptr.scatter"(%arg42, %arg43, %arg44) <{alignment = []}> : (vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>) -> ()
    "ptr.scatter"(%arg42, %arg43, %arg44) <{alignment = [16]}> : (vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>) -> (), sym_name = "scatter_ops_tensor"}> ({
  ^bb0(%arg39: tensor<8xi64>, %arg40: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg41: tensor<8xi1>):
    "ptr.scatter"(%arg39, %arg40, %arg41) <{alignment = []}> : (tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>) -> ()
    "ptr.scatter"(%arg39, %arg40, %arg41) <{alignment = [8]}> : (tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>, sym_name = "masked_load_ops"}> ({
  ^bb0(%arg36: !ptr.ptr<#ptr.generic_space>, %arg37: vector<4xi1>, %arg38: vector<4xf32>):
    %47 = "ptr.masked_load"(%arg36, %arg37, %arg38) <{alignment = []}> : (!ptr.ptr<#ptr.generic_space>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    %48 = "ptr.masked_load"(%arg36, %arg37, %arg38) <{alignment = [16]}> : (!ptr.ptr<#ptr.generic_space>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "func.return"(%47) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>, sym_name = "masked_load_ops_tensor"}> ({
  ^bb0(%arg33: !ptr.ptr<#ptr.generic_space>, %arg34: tensor<8xi1>, %arg35: tensor<8xi32>):
    %45 = "ptr.masked_load"(%arg33, %arg34, %arg35) <{alignment = []}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>
    %46 = "ptr.masked_load"(%arg33, %arg34, %arg35) <{alignment = [4]}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>
    "func.return"(%45) : (tensor<8xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>, !ptr.ptr<#ptr.generic_space>, vector<4xi1>) -> (), sym_name = "masked_store_ops"}> ({
  ^bb0(%arg30: vector<4xf32>, %arg31: !ptr.ptr<#ptr.generic_space>, %arg32: vector<4xi1>):
    "ptr.masked_store"(%arg30, %arg31, %arg32) <{alignment = []}> : (vector<4xf32>, !ptr.ptr<#ptr.generic_space>, vector<4xi1>) -> ()
    "ptr.masked_store"(%arg30, %arg31, %arg32) <{alignment = [32]}> : (vector<4xf32>, !ptr.ptr<#ptr.generic_space>, vector<4xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8xi64>, !ptr.ptr<#ptr.generic_space>, tensor<8xi1>) -> (), sym_name = "masked_store_ops_tensor"}> ({
  ^bb0(%arg27: tensor<8xi64>, %arg28: !ptr.ptr<#ptr.generic_space>, %arg29: tensor<8xi1>):
    "ptr.masked_store"(%arg27, %arg28, %arg29) <{alignment = []}> : (tensor<8xi64>, !ptr.ptr<#ptr.generic_space>, tensor<8xi1>) -> ()
    "ptr.masked_store"(%arg27, %arg28, %arg29) <{alignment = [8]}> : (tensor<8xi64>, !ptr.ptr<#ptr.generic_space>, tensor<8xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#llvm.address_space<3>>, vector<4x!ptr.ptr<#llvm.address_space<3>>>, vector<4xi1>, vector<4xf32>, vector<4xf32>) -> vector<4xf32>, sym_name = "llvm_masked_ops"}> ({
  ^bb0(%arg22: !ptr.ptr<#llvm.address_space<3>>, %arg23: vector<4x!ptr.ptr<#llvm.address_space<3>>>, %arg24: vector<4xi1>, %arg25: vector<4xf32>, %arg26: vector<4xf32>):
    %43 = "ptr.gather"(%arg23, %arg24, %arg26) <{alignment = [4]}> : (vector<4x!ptr.ptr<#llvm.address_space<3>>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "ptr.scatter"(%arg25, %arg23, %arg24) <{alignment = [4]}> : (vector<4xf32>, vector<4x!ptr.ptr<#llvm.address_space<3>>>, vector<4xi1>) -> ()
    %44 = "ptr.masked_load"(%arg22, %arg24, %arg26) <{alignment = [4]}> : (!ptr.ptr<#llvm.address_space<3>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "ptr.masked_store"(%arg25, %arg22, %arg24) <{alignment = [4]}> : (vector<4xf32>, !ptr.ptr<#llvm.address_space<3>>, vector<4xi1>) -> ()
    "func.return"(%43) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_vector"}> ({
  ^bb0(%arg20: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg21: vector<4xindex>):
    %38 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 0 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %39 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 0 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %40 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 1 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %41 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 2 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %42 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 3 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%38) : (vector<4x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_tensor"}> ({
  ^bb0(%arg18: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg19: tensor<8xi64>):
    %37 = "ptr.ptr_add"(%arg18, %arg19) <{flags = 0 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%37) : (tensor<8x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_tensor_2d"}> ({
  ^bb0(%arg16: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %arg17: tensor<4x8xindex>):
    %35 = "ptr.ptr_add"(%arg16, %arg17) <{flags = 0 : i32}> : (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>>
    %36 = "ptr.ptr_add"(%arg16, %arg17) <{flags = 2 : i32}> : (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%35) : (tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_scalar_base_vector_offsets"}> ({
  ^bb0(%arg14: !ptr.ptr<#ptr.generic_space>, %arg15: vector<4xindex>):
    %30 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %31 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %32 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 1 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %33 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 2 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %34 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 3 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%30) : (vector<4x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_scalar_base_tensor_offsets"}> ({
  ^bb0(%arg12: !ptr.ptr<#ptr.generic_space>, %arg13: tensor<8xi64>):
    %25 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %26 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %27 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 1 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %28 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 2 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %29 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 3 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%25) : (tensor<8x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_vector_base_scalar_offset"}> ({
  ^bb0(%arg10: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg11: index):
    %20 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 0 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %21 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 0 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %22 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 1 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %23 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 2 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %24 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 3 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%20) : (vector<4x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_tensor_base_scalar_offset"}> ({
  ^bb0(%arg8: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg9: i64):
    %15 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 0 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %16 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 0 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %17 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 1 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %18 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 2 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %19 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 3 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%15) : (tensor<8x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>), sym_name = "constant_null_ops"}> ({
    %13 = "ptr.constant"() <{value = #ptr.null : !ptr.ptr<#ptr.generic_space>}> : () -> !ptr.ptr<#ptr.generic_space>
    %14 = "ptr.constant"() <{value = #ptr.null : !ptr.ptr<#llvm.address_space<1>>}> : () -> !ptr.ptr<#llvm.address_space<1>>
    "func.return"(%13, %14) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>), sym_name = "constant_address_ops"}> ({
    %10 = "ptr.constant"() <{value = #ptr.address<0> : !ptr.ptr<#ptr.generic_space>}> : () -> !ptr.ptr<#ptr.generic_space>
    %11 = "ptr.constant"() <{value = #ptr.address<4096> : !ptr.ptr<#llvm.address_space<1>>}> : () -> !ptr.ptr<#llvm.address_space<1>>
    %12 = "ptr.constant"() <{value = #ptr.address<3735928559> : !ptr.ptr<#llvm.address_space<3>>}> : () -> !ptr.ptr<#llvm.address_space<3>>
    "func.return"(%10, %11, %12) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>), sym_name = "constant_large_address_ops"}> ({
    %8 = "ptr.constant"() <{value = #ptr.address<4294967295> : !ptr.ptr<#ptr.generic_space>}> : () -> !ptr.ptr<#ptr.generic_space>
    %9 = "ptr.constant"() <{value = #ptr.address<1311768467463790320> : !ptr.ptr<#llvm.address_space<0>>}> : () -> !ptr.ptr<#llvm.address_space<0>>
    "func.return"(%8, %9) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) -> (i64, index, i32), sym_name = "ptr_diff_scalar_ops"}> ({
  ^bb0(%arg6: !ptr.ptr<#ptr.generic_space>, %arg7: !ptr.ptr<#ptr.generic_space>):
    %5 = "ptr.ptr_diff"(%arg6, %arg7) <{flags = 0 : i8}> : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) -> i64
    %6 = "ptr.ptr_diff"(%arg6, %arg7) <{flags = 0 : i8}> : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) -> index
    %7 = "ptr.ptr_diff"(%arg6, %arg7) <{flags = 1 : i8}> : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) -> i32
    "func.return"(%5, %6, %7) : (i64, index, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4x!ptr.ptr<#ptr.generic_space>>) -> (vector<4xi64>, vector<4xindex>), sym_name = "ptr_diff_vector_ops"}> ({
  ^bb0(%arg4: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg5: vector<4x!ptr.ptr<#ptr.generic_space>>):
    %3 = "ptr.ptr_diff"(%arg4, %arg5) <{flags = 0 : i8}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4x!ptr.ptr<#ptr.generic_space>>) -> vector<4xi64>
    %4 = "ptr.ptr_diff"(%arg4, %arg5) <{flags = 0 : i8}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4x!ptr.ptr<#ptr.generic_space>>) -> vector<4xindex>
    "func.return"(%3, %4) : (vector<4xi64>, vector<4xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8x!ptr.ptr<#ptr.generic_space>>) -> (tensor<8xi64>, tensor<8xi32>), sym_name = "ptr_diff_tensor_ops"}> ({
  ^bb0(%arg2: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg3: tensor<8x!ptr.ptr<#ptr.generic_space>>):
    %1 = "ptr.ptr_diff"(%arg2, %arg3) <{flags = 2 : i8}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8x!ptr.ptr<#ptr.generic_space>>) -> tensor<8xi64>
    %2 = "ptr.ptr_diff"(%arg2, %arg3) <{flags = 3 : i8}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8x!ptr.ptr<#ptr.generic_space>>) -> tensor<8xi32>
    "func.return"(%1, %2) : (tensor<8xi64>, tensor<8xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> tensor<4x8xi64>, sym_name = "ptr_diff_tensor_2d_ops"}> ({
  ^bb0(%arg0: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<4x8x!ptr.ptr<#ptr.generic_space>>):
    %0 = "ptr.ptr_diff"(%arg0, %arg1) <{flags = 0 : i8}> : (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> tensor<4x8xi64>
    "func.return"(%0) : (tensor<4x8xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ptr_types_cover_0 {
            input: r#"/// Check op assembly.
func.func @ptr_add_type_offset(%ptr: !ptr.ptr<#ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space> {
  %off = ptr.type_offset f32 : index
  %res = ptr.ptr_add %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  %res0 = ptr.ptr_add none %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  %res1 = ptr.ptr_add nusw %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  %res2 = ptr.ptr_add nuw %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  %res3 = ptr.ptr_add inbounds %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  return %res : !ptr.ptr<#ptr.generic_space>
}

/// Check cast ops assembly.
func.func @cast_ops(%mr: memref<f32, #ptr.generic_space>) -> memref<f32, #ptr.generic_space> {
  %ptr = ptr.to_ptr %mr : memref<f32, #ptr.generic_space> -> !ptr.ptr<#ptr.generic_space>
  %mda = ptr.get_metadata %mr : memref<f32, #ptr.generic_space>
  %res = ptr.from_ptr %ptr metadata %mda : !ptr.ptr<#ptr.generic_space> -> memref<f32, #ptr.generic_space>
  %mr0 = ptr.from_ptr %ptr : !ptr.ptr<#ptr.generic_space> -> memref<f32, #ptr.generic_space>
  return %res : memref<f32, #ptr.generic_space>
}

/// Check load ops assembly.
func.func @load_ops(%arg0: !ptr.ptr<#ptr.generic_space>) -> (f32, f32, f32, f32, f32, i64, i32) {
  %0 = ptr.load %arg0 : !ptr.ptr<#ptr.generic_space> -> f32
  %1 = ptr.load volatile %arg0 : !ptr.ptr<#ptr.generic_space> -> f32
  %2 = ptr.load %arg0 nontemporal : !ptr.ptr<#ptr.generic_space> -> f32
  %3 = ptr.load %arg0 invariant : !ptr.ptr<#ptr.generic_space> -> f32
  %4 = ptr.load %arg0 invariant_group : !ptr.ptr<#ptr.generic_space> -> f32
  %5 = ptr.load %arg0 atomic not_atomic alignment = 8 : !ptr.ptr<#ptr.generic_space> -> i64
  %6 = ptr.load volatile %arg0 atomic syncscope("workgroup") acquire nontemporal alignment = 4 : !ptr.ptr<#ptr.generic_space> -> i32
  return %0, %1, %2, %3, %4, %5, %6 : f32, f32, f32, f32, f32, i64, i32
}

/// Check store ops assembly.
func.func @store_ops(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: f32, %arg2: i64, %arg3: i32) {
  ptr.store %arg1, %arg0 : f32, !ptr.ptr<#ptr.generic_space>
  ptr.store volatile %arg1, %arg0 : f32, !ptr.ptr<#ptr.generic_space>
  ptr.store %arg1, %arg0 nontemporal : f32, !ptr.ptr<#ptr.generic_space>
  ptr.store %arg1, %arg0 invariant_group : f32, !ptr.ptr<#ptr.generic_space>
  ptr.store %arg2, %arg0 atomic monotonic alignment = 8 : i64, !ptr.ptr<#ptr.generic_space>
  ptr.store volatile %arg3, %arg0 atomic syncscope("workgroup") release nontemporal alignment = 4 : i32, !ptr.ptr<#ptr.generic_space>
  return
}

/// Test load operations with llvm.address_space memory space
func.func @llvm_load(%arg0: !ptr.ptr<#llvm.address_space<1>>) -> (f32, i32) {
  %0 = ptr.load %arg0 : !ptr.ptr<#llvm.address_space<1>> -> f32
  %1 = ptr.load volatile %arg0 atomic acquire alignment = 4 : !ptr.ptr<#llvm.address_space<1>> -> i32
  return %0, %1 : f32, i32
}

/// Test store operations with llvm.address_space memory space
func.func @llvm_store(%arg0: !ptr.ptr<#llvm.address_space<2>>, %arg1: f32, %arg2: i64) {
  ptr.store %arg1, %arg0 : f32, !ptr.ptr<#llvm.address_space<2>>
  ptr.store %arg2, %arg0 atomic release alignment = 8 : i64, !ptr.ptr<#llvm.address_space<2>>
  return
}

/// Test gather operations
func.func @gather_ops(%ptrs: vector<4x!ptr.ptr<#ptr.generic_space>>, %mask: vector<4xi1>, %passthrough: vector<4xf32>) -> vector<4xf32> {
  %0 = ptr.gather %ptrs, %mask, %passthrough : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
  %1 = ptr.gather %ptrs, %mask, %passthrough alignment = 8 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
  return %0 : vector<4xf32>
}

/// Test gather operations with tensors
func.func @gather_ops_tensor(%ptrs: tensor<8x!ptr.ptr<#ptr.generic_space>>, %mask: tensor<8xi1>, %passthrough: tensor<8xi32>) -> tensor<8xi32> {
  %0 = ptr.gather %ptrs, %mask, %passthrough : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
  %1 = ptr.gather %ptrs, %mask, %passthrough alignment = 4 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
  return %0 : tensor<8xi32>
}

/// Test scatter operations
func.func @scatter_ops(%value: vector<4xf32>, %ptrs: vector<4x!ptr.ptr<#ptr.generic_space>>, %mask: vector<4xi1>) {
  ptr.scatter %value, %ptrs, %mask : vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
  ptr.scatter %value, %ptrs, %mask alignment = 16 : vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
  return
}

/// Test scatter operations with tensors
func.func @scatter_ops_tensor(%value: tensor<8xi64>, %ptrs: tensor<8x!ptr.ptr<#ptr.generic_space>>, %mask: tensor<8xi1>) {
  ptr.scatter %value, %ptrs, %mask : tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>
  ptr.scatter %value, %ptrs, %mask alignment = 8 : tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>
  return
}

/// Test masked load operations
func.func @masked_load_ops(%ptr: !ptr.ptr<#ptr.generic_space>, %mask: vector<4xi1>, %passthrough: vector<4xf32>) -> vector<4xf32> {
  %0 = ptr.masked_load %ptr, %mask, %passthrough : !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
  %1 = ptr.masked_load %ptr, %mask, %passthrough alignment = 16 : !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
  return %0 : vector<4xf32>
}

/// Test masked load operations with tensors
func.func @masked_load_ops_tensor(%ptr: !ptr.ptr<#ptr.generic_space>, %mask: tensor<8xi1>, %passthrough: tensor<8xi32>) -> tensor<8xi32> {
  %0 = ptr.masked_load %ptr, %mask, %passthrough : !ptr.ptr<#ptr.generic_space> -> tensor<8xi32>
  %1 = ptr.masked_load %ptr, %mask, %passthrough alignment = 4 : !ptr.ptr<#ptr.generic_space> -> tensor<8xi32>
  return %0 : tensor<8xi32>
}

/// Test masked store operations
func.func @masked_store_ops(%value: vector<4xf32>, %ptr: !ptr.ptr<#ptr.generic_space>, %mask: vector<4xi1>) {
  ptr.masked_store %value, %ptr, %mask : vector<4xf32>, !ptr.ptr<#ptr.generic_space>
  ptr.masked_store %value, %ptr, %mask alignment = 32 : vector<4xf32>, !ptr.ptr<#ptr.generic_space>
  return
}

/// Test masked store operations with tensors
func.func @masked_store_ops_tensor(%value: tensor<8xi64>, %ptr: !ptr.ptr<#ptr.generic_space>, %mask: tensor<8xi1>) {
  ptr.masked_store %value, %ptr, %mask : tensor<8xi64>, !ptr.ptr<#ptr.generic_space>
  ptr.masked_store %value, %ptr, %mask alignment = 8 : tensor<8xi64>, !ptr.ptr<#ptr.generic_space>
  return
}

/// Test operations with LLVM address space
func.func @llvm_masked_ops(%ptr: !ptr.ptr<#llvm.address_space<3>>, %ptrs: vector<4x!ptr.ptr<#llvm.address_space<3>>>,
                           %mask: vector<4xi1>, %value: vector<4xf32>, %passthrough: vector<4xf32>) -> vector<4xf32> {
  // Gather from shared memory (address space 3)
  %0 = ptr.gather %ptrs, %mask, %passthrough alignment = 4 : vector<4x!ptr.ptr<#llvm.address_space<3>>> -> vector<4xf32>
  // Scatter to shared memory
  ptr.scatter %value, %ptrs, %mask alignment = 4 : vector<4xf32>, vector<4x!ptr.ptr<#llvm.address_space<3>>>
  // Masked load from shared memory
  %1 = ptr.masked_load %ptr, %mask, %passthrough alignment = 4 : !ptr.ptr<#llvm.address_space<3>> -> vector<4xf32>
  // Masked store to shared memory
  ptr.masked_store %value, %ptr, %mask alignment = 4 : vector<4xf32>, !ptr.ptr<#llvm.address_space<3>>
  return %0 : vector<4xf32>
}

/// Test ptr_add with shaped operands (vectors)
func.func @ptr_add_vector(%ptrs: vector<4x!ptr.ptr<#ptr.generic_space>>, %offsets: vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  %res0 = ptr.ptr_add none %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  %res1 = ptr.ptr_add nusw %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  %res2 = ptr.ptr_add nuw %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  %res3 = ptr.ptr_add inbounds %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  return %res : vector<4x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with shaped operands (tensors)
func.func @ptr_add_tensor(%ptrs: tensor<8x!ptr.ptr<#ptr.generic_space>>, %offsets: tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offsets : tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi64>
  return %res : tensor<8x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with 2D tensors
func.func @ptr_add_tensor_2d(%ptrs: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %offsets: tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offsets : tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>
  %res1 = ptr.ptr_add nuw %ptrs, %offsets : tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>
  return %res : tensor<4x8x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with scalar base and shaped offsets (vectors)
func.func @ptr_add_scalar_base_vector_offsets(%ptr: !ptr.ptr<#ptr.generic_space>, %offsets: vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  %res0 = ptr.ptr_add none %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  %res1 = ptr.ptr_add nusw %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  %res2 = ptr.ptr_add nuw %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  %res3 = ptr.ptr_add inbounds %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  return %res : vector<4x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with scalar base and shaped offsets (tensors)
func.func @ptr_add_scalar_base_tensor_offsets(%ptr: !ptr.ptr<#ptr.generic_space>, %offsets: tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  %res0 = ptr.ptr_add none %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  %res1 = ptr.ptr_add nusw %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  %res2 = ptr.ptr_add nuw %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  %res3 = ptr.ptr_add inbounds %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  return %res : tensor<8x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with shaped base and scalar offset (vectors)
func.func @ptr_add_vector_base_scalar_offset(%ptrs: vector<4x!ptr.ptr<#ptr.generic_space>>, %offset: index) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  %res0 = ptr.ptr_add none %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  %res1 = ptr.ptr_add nusw %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  %res2 = ptr.ptr_add nuw %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  %res3 = ptr.ptr_add inbounds %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  return %res : vector<4x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with shaped base and scalar offset (tensors)
func.func @ptr_add_tensor_base_scalar_offset(%ptrs: tensor<8x!ptr.ptr<#ptr.generic_space>>, %offset: i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  %res0 = ptr.ptr_add none %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  %res1 = ptr.ptr_add nusw %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  %res2 = ptr.ptr_add nuw %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  %res3 = ptr.ptr_add inbounds %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  return %res : tensor<8x!ptr.ptr<#ptr.generic_space>>
}

/// Test constant operations with null pointer
func.func @constant_null_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>) {
  %null_generic = ptr.constant #ptr.null : !ptr.ptr<#ptr.generic_space>
  %null_as1 = ptr.constant #ptr.null : !ptr.ptr<#llvm.address_space<1>>
  return %null_generic, %null_as1 : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>
}

/// Test constant operations with address values
func.func @constant_address_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>) {
  %addr_0 = ptr.constant #ptr.address<0> : !ptr.ptr<#ptr.generic_space>
  %addr_1000 = ptr.constant #ptr.address<0x1000> : !ptr.ptr<#llvm.address_space<1>>
  %addr_deadbeef = ptr.constant #ptr.address<0xDEADBEEF> : !ptr.ptr<#llvm.address_space<3>>
  return %addr_0, %addr_1000, %addr_deadbeef : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>
}

/// Test constant operations with large address values
func.func @constant_large_address_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>) {
  %addr_max32 = ptr.constant #ptr.address<0xFFFFFFFF> : !ptr.ptr<#ptr.generic_space>
  %addr_large = ptr.constant #ptr.address<0x123456789ABCDEF0> : !ptr.ptr<#llvm.address_space<0>>
  return %addr_max32, %addr_large : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>
}

/// Test ptr_diff operations with scalar pointers
func.func @ptr_diff_scalar_ops(%ptr1: !ptr.ptr<#ptr.generic_space>, %ptr2: !ptr.ptr<#ptr.generic_space>) -> (i64, index, i32) {
  %diff_i64 = ptr.ptr_diff %ptr1, %ptr2 : !ptr.ptr<#ptr.generic_space> -> i64
  %diff_index = ptr.ptr_diff %ptr1, %ptr2 : !ptr.ptr<#ptr.generic_space> -> index
  %diff_i32 = ptr.ptr_diff nuw %ptr1, %ptr2 : !ptr.ptr<#ptr.generic_space> -> i32
  return %diff_i64, %diff_index, %diff_i32 : i64, index, i32
}

/// Test ptr_diff operations with vector pointers
func.func @ptr_diff_vector_ops(%ptrs1: vector<4x!ptr.ptr<#ptr.generic_space>>, %ptrs2: vector<4x!ptr.ptr<#ptr.generic_space>>) -> (vector<4xi64>, vector<4xindex>) {
  %diff_i64 = ptr.ptr_diff none %ptrs1, %ptrs2 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xi64>
  %diff_index = ptr.ptr_diff %ptrs1, %ptrs2 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xindex>
  return %diff_i64, %diff_index : vector<4xi64>, vector<4xindex>
}

/// Test ptr_diff operations with tensor pointers
func.func @ptr_diff_tensor_ops(%ptrs1: tensor<8x!ptr.ptr<#ptr.generic_space>>, %ptrs2: tensor<8x!ptr.ptr<#ptr.generic_space>>) -> (tensor<8xi64>, tensor<8xi32>) {
  %diff_i64 = ptr.ptr_diff nsw %ptrs1, %ptrs2 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi64>
  %diff_i32 = ptr.ptr_diff nsw | nuw %ptrs1, %ptrs2 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
  return %diff_i64, %diff_i32 : tensor<8xi64>, tensor<8xi32>
}

/// Test ptr_diff operations with 2D tensor pointers
func.func @ptr_diff_tensor_2d_ops(%ptrs1: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %ptrs2: tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> tensor<4x8xi64> {
  %diff = ptr.ptr_diff %ptrs1, %ptrs2 : tensor<4x8x!ptr.ptr<#ptr.generic_space>> -> tensor<4x8xi64>
  return %diff : tensor<4x8xi64>
}
"#,
            custom: r#"module {
  func.func @ptr_add_type_offset(%arg0: !ptr.ptr<#ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space> {
    %0 = ptr.type_offset f32 : index
    %1 = ptr.ptr_add %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    %2 = ptr.ptr_add %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    %3 = ptr.ptr_add nusw %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    %4 = ptr.ptr_add nuw %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    %5 = ptr.ptr_add inbounds %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    return %1 : !ptr.ptr<#ptr.generic_space>
  }
  func.func @cast_ops(%arg0: memref<f32, #ptr.generic_space>) -> memref<f32, #ptr.generic_space> {
    %0 = ptr.to_ptr %arg0 : memref<f32, #ptr.generic_space> -> <#ptr.generic_space>
    %1 = ptr.get_metadata %arg0 : memref<f32, #ptr.generic_space>
    %2 = ptr.from_ptr %0 metadata %1 : <#ptr.generic_space> -> memref<f32, #ptr.generic_space>
    %3 = ptr.from_ptr %0 : <#ptr.generic_space> -> memref<f32, #ptr.generic_space>
    return %2 : memref<f32, #ptr.generic_space>
  }
  func.func @load_ops(%arg0: !ptr.ptr<#ptr.generic_space>) -> (f32, f32, f32, f32, f32, i64, i32) {
    %0 = ptr.load %arg0 : !ptr.ptr<#ptr.generic_space> -> f32
    %1 = ptr.load volatile %arg0 : !ptr.ptr<#ptr.generic_space> -> f32
    %2 = ptr.load %arg0 nontemporal : !ptr.ptr<#ptr.generic_space> -> f32
    %3 = ptr.load %arg0 invariant : !ptr.ptr<#ptr.generic_space> -> f32
    %4 = ptr.load %arg0 invariant_group : !ptr.ptr<#ptr.generic_space> -> f32
    %5 = ptr.load %arg0 alignment = 8 : !ptr.ptr<#ptr.generic_space> -> i64
    %6 = ptr.load volatile %arg0 atomic syncscope("workgroup") acquire nontemporal alignment = 4 : !ptr.ptr<#ptr.generic_space> -> i32
    return %0, %1, %2, %3, %4, %5, %6 : f32, f32, f32, f32, f32, i64, i32
  }
  func.func @store_ops(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: f32, %arg2: i64, %arg3: i32) {
    ptr.store %arg1, %arg0 : f32, !ptr.ptr<#ptr.generic_space>
    ptr.store volatile %arg1, %arg0 : f32, !ptr.ptr<#ptr.generic_space>
    ptr.store %arg1, %arg0 nontemporal : f32, !ptr.ptr<#ptr.generic_space>
    ptr.store %arg1, %arg0 invariant_group : f32, !ptr.ptr<#ptr.generic_space>
    ptr.store %arg2, %arg0 atomic monotonic alignment = 8 : i64, !ptr.ptr<#ptr.generic_space>
    ptr.store volatile %arg3, %arg0 atomic syncscope("workgroup") release nontemporal alignment = 4 : i32, !ptr.ptr<#ptr.generic_space>
    return
  }
  func.func @llvm_load(%arg0: !ptr.ptr<#llvm.address_space<1>>) -> (f32, i32) {
    %0 = ptr.load %arg0 : !ptr.ptr<#llvm.address_space<1>> -> f32
    %1 = ptr.load volatile %arg0 atomic acquire alignment = 4 : !ptr.ptr<#llvm.address_space<1>> -> i32
    return %0, %1 : f32, i32
  }
  func.func @llvm_store(%arg0: !ptr.ptr<#llvm.address_space<2>>, %arg1: f32, %arg2: i64) {
    ptr.store %arg1, %arg0 : f32, !ptr.ptr<#llvm.address_space<2>>
    ptr.store %arg2, %arg0 atomic release alignment = 8 : i64, !ptr.ptr<#llvm.address_space<2>>
    return
  }
  func.func @gather_ops(%arg0: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg1: vector<4xi1>, %arg2: vector<4xf32>) -> vector<4xf32> {
    %0 = ptr.gather %arg0, %arg1, %arg2 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
    %1 = ptr.gather %arg0, %arg1, %arg2 alignment = 8 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @gather_ops_tensor(%arg0: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<8xi1>, %arg2: tensor<8xi32>) -> tensor<8xi32> {
    %0 = ptr.gather %arg0, %arg1, %arg2 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
    %1 = ptr.gather %arg0, %arg1, %arg2 alignment = 4 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
    return %0 : tensor<8xi32>
  }
  func.func @scatter_ops(%arg0: vector<4xf32>, %arg1: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg2: vector<4xi1>) {
    ptr.scatter %arg0, %arg1, %arg2 : vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
    ptr.scatter %arg0, %arg1, %arg2 alignment = 16 : vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
    return
  }
  func.func @scatter_ops_tensor(%arg0: tensor<8xi64>, %arg1: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg2: tensor<8xi1>) {
    ptr.scatter %arg0, %arg1, %arg2 : tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>
    ptr.scatter %arg0, %arg1, %arg2 alignment = 8 : tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>
    return
  }
  func.func @masked_load_ops(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: vector<4xi1>, %arg2: vector<4xf32>) -> vector<4xf32> {
    %0 = ptr.masked_load %arg0, %arg1, %arg2 : !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
    %1 = ptr.masked_load %arg0, %arg1, %arg2 alignment = 16 : !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @masked_load_ops_tensor(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: tensor<8xi1>, %arg2: tensor<8xi32>) -> tensor<8xi32> {
    %0 = ptr.masked_load %arg0, %arg1, %arg2 : !ptr.ptr<#ptr.generic_space> -> tensor<8xi32>
    %1 = ptr.masked_load %arg0, %arg1, %arg2 alignment = 4 : !ptr.ptr<#ptr.generic_space> -> tensor<8xi32>
    return %0 : tensor<8xi32>
  }
  func.func @masked_store_ops(%arg0: vector<4xf32>, %arg1: !ptr.ptr<#ptr.generic_space>, %arg2: vector<4xi1>) {
    ptr.masked_store %arg0, %arg1, %arg2 : vector<4xf32>, !ptr.ptr<#ptr.generic_space>
    ptr.masked_store %arg0, %arg1, %arg2 alignment = 32 : vector<4xf32>, !ptr.ptr<#ptr.generic_space>
    return
  }
  func.func @masked_store_ops_tensor(%arg0: tensor<8xi64>, %arg1: !ptr.ptr<#ptr.generic_space>, %arg2: tensor<8xi1>) {
    ptr.masked_store %arg0, %arg1, %arg2 : tensor<8xi64>, !ptr.ptr<#ptr.generic_space>
    ptr.masked_store %arg0, %arg1, %arg2 alignment = 8 : tensor<8xi64>, !ptr.ptr<#ptr.generic_space>
    return
  }
  func.func @llvm_masked_ops(%arg0: !ptr.ptr<#llvm.address_space<3>>, %arg1: vector<4x!ptr.ptr<#llvm.address_space<3>>>, %arg2: vector<4xi1>, %arg3: vector<4xf32>, %arg4: vector<4xf32>) -> vector<4xf32> {
    %0 = ptr.gather %arg1, %arg2, %arg4 alignment = 4 : vector<4x!ptr.ptr<#llvm.address_space<3>>> -> vector<4xf32>
    ptr.scatter %arg3, %arg1, %arg2 alignment = 4 : vector<4xf32>, vector<4x!ptr.ptr<#llvm.address_space<3>>>
    %1 = ptr.masked_load %arg0, %arg2, %arg4 alignment = 4 : !ptr.ptr<#llvm.address_space<3>> -> vector<4xf32>
    ptr.masked_store %arg3, %arg0, %arg2 alignment = 4 : vector<4xf32>, !ptr.ptr<#llvm.address_space<3>>
    return %0 : vector<4xf32>
  }
  func.func @ptr_add_vector(%arg0: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg1: vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    %1 = ptr.ptr_add %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    %2 = ptr.ptr_add nusw %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    %3 = ptr.ptr_add nuw %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    return %0 : vector<4x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_tensor(%arg0: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi64>
    return %0 : tensor<8x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_tensor_2d(%arg0: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>
    %1 = ptr.ptr_add nuw %arg0, %arg1 : tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>
    return %0 : tensor<4x8x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_scalar_base_vector_offsets(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    %1 = ptr.ptr_add %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    %2 = ptr.ptr_add nusw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    %3 = ptr.ptr_add nuw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    return %0 : vector<4x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_scalar_base_tensor_offsets(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    %1 = ptr.ptr_add %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    %2 = ptr.ptr_add nusw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    %3 = ptr.ptr_add nuw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    return %0 : tensor<8x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_vector_base_scalar_offset(%arg0: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg1: index) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    %1 = ptr.ptr_add %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    %2 = ptr.ptr_add nusw %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    %3 = ptr.ptr_add nuw %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    return %0 : vector<4x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_tensor_base_scalar_offset(%arg0: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg1: i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    %1 = ptr.ptr_add %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    %2 = ptr.ptr_add nusw %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    %3 = ptr.ptr_add nuw %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    return %0 : tensor<8x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @constant_null_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>) {
    %0 = ptr.constant #ptr.null : !ptr.ptr<#ptr.generic_space>
    %1 = ptr.constant #ptr.null : !ptr.ptr<#llvm.address_space<1>>
    return %0, %1 : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>
  }
  func.func @constant_address_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>) {
    %0 = ptr.constant #ptr.address<0> : !ptr.ptr<#ptr.generic_space>
    %1 = ptr.constant #ptr.address<4096> : !ptr.ptr<#llvm.address_space<1>>
    %2 = ptr.constant #ptr.address<3735928559> : !ptr.ptr<#llvm.address_space<3>>
    return %0, %1, %2 : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>
  }
  func.func @constant_large_address_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>) {
    %0 = ptr.constant #ptr.address<4294967295> : !ptr.ptr<#ptr.generic_space>
    %1 = ptr.constant #ptr.address<1311768467463790320> : !ptr.ptr<#llvm.address_space<0>>
    return %0, %1 : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>
  }
  func.func @ptr_diff_scalar_ops(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: !ptr.ptr<#ptr.generic_space>) -> (i64, index, i32) {
    %0 = ptr.ptr_diff %arg0, %arg1 : !ptr.ptr<#ptr.generic_space> -> i64
    %1 = ptr.ptr_diff %arg0, %arg1 : !ptr.ptr<#ptr.generic_space> -> index
    %2 = ptr.ptr_diff nuw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space> -> i32
    return %0, %1, %2 : i64, index, i32
  }
  func.func @ptr_diff_vector_ops(%arg0: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg1: vector<4x!ptr.ptr<#ptr.generic_space>>) -> (vector<4xi64>, vector<4xindex>) {
    %0 = ptr.ptr_diff %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xi64>
    %1 = ptr.ptr_diff %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xindex>
    return %0, %1 : vector<4xi64>, vector<4xindex>
  }
  func.func @ptr_diff_tensor_ops(%arg0: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<8x!ptr.ptr<#ptr.generic_space>>) -> (tensor<8xi64>, tensor<8xi32>) {
    %0 = ptr.ptr_diff nsw %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi64>
    %1 = ptr.ptr_diff nuw|nsw %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
    return %0, %1 : tensor<8xi64>, tensor<8xi32>
  }
  func.func @ptr_diff_tensor_2d_ops(%arg0: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> tensor<4x8xi64> {
    %0 = ptr.ptr_diff %arg0, %arg1 : tensor<4x8x!ptr.ptr<#ptr.generic_space>> -> tensor<4x8xi64>
    return %0 : tensor<4x8xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space>, sym_name = "ptr_add_type_offset"}> ({
  ^bb0(%arg61: !ptr.ptr<#ptr.generic_space>):
    %66 = "ptr.type_offset"() <{elementType = f32}> : () -> index
    %67 = "ptr.ptr_add"(%arg61, %66) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %68 = "ptr.ptr_add"(%arg61, %66) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %69 = "ptr.ptr_add"(%arg61, %66) <{flags = 1 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %70 = "ptr.ptr_add"(%arg61, %66) <{flags = 2 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %71 = "ptr.ptr_add"(%arg61, %66) <{flags = 3 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    "func.return"(%67) : (!ptr.ptr<#ptr.generic_space>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<f32, #ptr.generic_space>) -> memref<f32, #ptr.generic_space>, sym_name = "cast_ops"}> ({
  ^bb0(%arg60: memref<f32, #ptr.generic_space>):
    %62 = "ptr.to_ptr"(%arg60) : (memref<f32, #ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space>
    %63 = "ptr.get_metadata"(%arg60) : (memref<f32, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<f32, #ptr.generic_space>>
    %64 = "ptr.from_ptr"(%62, %63) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr_metadata<memref<f32, #ptr.generic_space>>) -> memref<f32, #ptr.generic_space>
    %65 = "ptr.from_ptr"(%62) : (!ptr.ptr<#ptr.generic_space>) -> memref<f32, #ptr.generic_space>
    "func.return"(%64) : (memref<f32, #ptr.generic_space>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>) -> (f32, f32, f32, f32, f32, i64, i32), sym_name = "load_ops"}> ({
  ^bb0(%arg59: !ptr.ptr<#ptr.generic_space>):
    %55 = "ptr.load"(%arg59) <{alignment = [], invariant = false, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %56 = "ptr.load"(%arg59) <{alignment = [], invariant = false, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %57 = "ptr.load"(%arg59) <{alignment = [], invariant = false, invariantGroup = false, nontemporal, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %58 = "ptr.load"(%arg59) <{alignment = [], invariant, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %59 = "ptr.load"(%arg59) <{alignment = [], invariant = false, invariantGroup, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %60 = "ptr.load"(%arg59) <{alignment = [8], invariant = false, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> i64
    %61 = "ptr.load"(%arg59) <{alignment = [4], invariant = false, invariantGroup = false, nontemporal, ordering = 3 : i32, syncscope = "workgroup", volatile_}> : (!ptr.ptr<#ptr.generic_space>) -> i32
    "func.return"(%55, %56, %57, %58, %59, %60, %61) : (f32, f32, f32, f32, f32, i64, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, f32, i64, i32) -> (), sym_name = "store_ops"}> ({
  ^bb0(%arg55: !ptr.ptr<#ptr.generic_space>, %arg56: f32, %arg57: i64, %arg58: i32):
    "ptr.store"(%arg56, %arg55) <{alignment = [], invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg56, %arg55) <{alignment = [], invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_}> : (f32, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg56, %arg55) <{alignment = [], invariantGroup = false, nontemporal, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg56, %arg55) <{alignment = [], invariantGroup, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg57, %arg55) <{alignment = [8], invariantGroup = false, nontemporal = false, ordering = 2 : i32, volatile_ = false}> : (i64, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg58, %arg55) <{alignment = [4], invariantGroup = false, nontemporal, ordering = 4 : i32, syncscope = "workgroup", volatile_}> : (i32, !ptr.ptr<#ptr.generic_space>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#llvm.address_space<1>>) -> (f32, i32), sym_name = "llvm_load"}> ({
  ^bb0(%arg54: !ptr.ptr<#llvm.address_space<1>>):
    %53 = "ptr.load"(%arg54) <{alignment = [], invariant = false, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#llvm.address_space<1>>) -> f32
    %54 = "ptr.load"(%arg54) <{alignment = [4], invariant = false, invariantGroup = false, nontemporal = false, ordering = 3 : i32, volatile_}> : (!ptr.ptr<#llvm.address_space<1>>) -> i32
    "func.return"(%53, %54) : (f32, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#llvm.address_space<2>>, f32, i64) -> (), sym_name = "llvm_store"}> ({
  ^bb0(%arg51: !ptr.ptr<#llvm.address_space<2>>, %arg52: f32, %arg53: i64):
    "ptr.store"(%arg52, %arg51) <{alignment = [], invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#llvm.address_space<2>>) -> ()
    "ptr.store"(%arg53, %arg51) <{alignment = [8], invariantGroup = false, nontemporal = false, ordering = 4 : i32, volatile_ = false}> : (i64, !ptr.ptr<#llvm.address_space<2>>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>, sym_name = "gather_ops"}> ({
  ^bb0(%arg48: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg49: vector<4xi1>, %arg50: vector<4xf32>):
    %51 = "ptr.gather"(%arg48, %arg49, %arg50) <{alignment = []}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    %52 = "ptr.gather"(%arg48, %arg49, %arg50) <{alignment = [8]}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "func.return"(%51) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>, sym_name = "gather_ops_tensor"}> ({
  ^bb0(%arg45: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg46: tensor<8xi1>, %arg47: tensor<8xi32>):
    %49 = "ptr.gather"(%arg45, %arg46, %arg47) <{alignment = []}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>
    %50 = "ptr.gather"(%arg45, %arg46, %arg47) <{alignment = [4]}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>
    "func.return"(%49) : (tensor<8xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>) -> (), sym_name = "scatter_ops"}> ({
  ^bb0(%arg42: vector<4xf32>, %arg43: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg44: vector<4xi1>):
    "ptr.scatter"(%arg42, %arg43, %arg44) <{alignment = []}> : (vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>) -> ()
    "ptr.scatter"(%arg42, %arg43, %arg44) <{alignment = [16]}> : (vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>) -> (), sym_name = "scatter_ops_tensor"}> ({
  ^bb0(%arg39: tensor<8xi64>, %arg40: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg41: tensor<8xi1>):
    "ptr.scatter"(%arg39, %arg40, %arg41) <{alignment = []}> : (tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>) -> ()
    "ptr.scatter"(%arg39, %arg40, %arg41) <{alignment = [8]}> : (tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>, sym_name = "masked_load_ops"}> ({
  ^bb0(%arg36: !ptr.ptr<#ptr.generic_space>, %arg37: vector<4xi1>, %arg38: vector<4xf32>):
    %47 = "ptr.masked_load"(%arg36, %arg37, %arg38) <{alignment = []}> : (!ptr.ptr<#ptr.generic_space>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    %48 = "ptr.masked_load"(%arg36, %arg37, %arg38) <{alignment = [16]}> : (!ptr.ptr<#ptr.generic_space>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "func.return"(%47) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>, sym_name = "masked_load_ops_tensor"}> ({
  ^bb0(%arg33: !ptr.ptr<#ptr.generic_space>, %arg34: tensor<8xi1>, %arg35: tensor<8xi32>):
    %45 = "ptr.masked_load"(%arg33, %arg34, %arg35) <{alignment = []}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>
    %46 = "ptr.masked_load"(%arg33, %arg34, %arg35) <{alignment = [4]}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>
    "func.return"(%45) : (tensor<8xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>, !ptr.ptr<#ptr.generic_space>, vector<4xi1>) -> (), sym_name = "masked_store_ops"}> ({
  ^bb0(%arg30: vector<4xf32>, %arg31: !ptr.ptr<#ptr.generic_space>, %arg32: vector<4xi1>):
    "ptr.masked_store"(%arg30, %arg31, %arg32) <{alignment = []}> : (vector<4xf32>, !ptr.ptr<#ptr.generic_space>, vector<4xi1>) -> ()
    "ptr.masked_store"(%arg30, %arg31, %arg32) <{alignment = [32]}> : (vector<4xf32>, !ptr.ptr<#ptr.generic_space>, vector<4xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8xi64>, !ptr.ptr<#ptr.generic_space>, tensor<8xi1>) -> (), sym_name = "masked_store_ops_tensor"}> ({
  ^bb0(%arg27: tensor<8xi64>, %arg28: !ptr.ptr<#ptr.generic_space>, %arg29: tensor<8xi1>):
    "ptr.masked_store"(%arg27, %arg28, %arg29) <{alignment = []}> : (tensor<8xi64>, !ptr.ptr<#ptr.generic_space>, tensor<8xi1>) -> ()
    "ptr.masked_store"(%arg27, %arg28, %arg29) <{alignment = [8]}> : (tensor<8xi64>, !ptr.ptr<#ptr.generic_space>, tensor<8xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#llvm.address_space<3>>, vector<4x!ptr.ptr<#llvm.address_space<3>>>, vector<4xi1>, vector<4xf32>, vector<4xf32>) -> vector<4xf32>, sym_name = "llvm_masked_ops"}> ({
  ^bb0(%arg22: !ptr.ptr<#llvm.address_space<3>>, %arg23: vector<4x!ptr.ptr<#llvm.address_space<3>>>, %arg24: vector<4xi1>, %arg25: vector<4xf32>, %arg26: vector<4xf32>):
    %43 = "ptr.gather"(%arg23, %arg24, %arg26) <{alignment = [4]}> : (vector<4x!ptr.ptr<#llvm.address_space<3>>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "ptr.scatter"(%arg25, %arg23, %arg24) <{alignment = [4]}> : (vector<4xf32>, vector<4x!ptr.ptr<#llvm.address_space<3>>>, vector<4xi1>) -> ()
    %44 = "ptr.masked_load"(%arg22, %arg24, %arg26) <{alignment = [4]}> : (!ptr.ptr<#llvm.address_space<3>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "ptr.masked_store"(%arg25, %arg22, %arg24) <{alignment = [4]}> : (vector<4xf32>, !ptr.ptr<#llvm.address_space<3>>, vector<4xi1>) -> ()
    "func.return"(%43) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_vector"}> ({
  ^bb0(%arg20: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg21: vector<4xindex>):
    %38 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 0 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %39 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 0 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %40 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 1 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %41 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 2 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %42 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 3 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%38) : (vector<4x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_tensor"}> ({
  ^bb0(%arg18: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg19: tensor<8xi64>):
    %37 = "ptr.ptr_add"(%arg18, %arg19) <{flags = 0 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%37) : (tensor<8x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_tensor_2d"}> ({
  ^bb0(%arg16: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %arg17: tensor<4x8xindex>):
    %35 = "ptr.ptr_add"(%arg16, %arg17) <{flags = 0 : i32}> : (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>>
    %36 = "ptr.ptr_add"(%arg16, %arg17) <{flags = 2 : i32}> : (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%35) : (tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_scalar_base_vector_offsets"}> ({
  ^bb0(%arg14: !ptr.ptr<#ptr.generic_space>, %arg15: vector<4xindex>):
    %30 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %31 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %32 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 1 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %33 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 2 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %34 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 3 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%30) : (vector<4x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_scalar_base_tensor_offsets"}> ({
  ^bb0(%arg12: !ptr.ptr<#ptr.generic_space>, %arg13: tensor<8xi64>):
    %25 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %26 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %27 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 1 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %28 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 2 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %29 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 3 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%25) : (tensor<8x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_vector_base_scalar_offset"}> ({
  ^bb0(%arg10: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg11: index):
    %20 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 0 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %21 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 0 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %22 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 1 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %23 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 2 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %24 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 3 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%20) : (vector<4x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_tensor_base_scalar_offset"}> ({
  ^bb0(%arg8: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg9: i64):
    %15 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 0 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %16 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 0 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %17 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 1 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %18 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 2 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %19 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 3 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%15) : (tensor<8x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>), sym_name = "constant_null_ops"}> ({
    %13 = "ptr.constant"() <{value = #ptr.null : !ptr.ptr<#ptr.generic_space>}> : () -> !ptr.ptr<#ptr.generic_space>
    %14 = "ptr.constant"() <{value = #ptr.null : !ptr.ptr<#llvm.address_space<1>>}> : () -> !ptr.ptr<#llvm.address_space<1>>
    "func.return"(%13, %14) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>), sym_name = "constant_address_ops"}> ({
    %10 = "ptr.constant"() <{value = #ptr.address<0> : !ptr.ptr<#ptr.generic_space>}> : () -> !ptr.ptr<#ptr.generic_space>
    %11 = "ptr.constant"() <{value = #ptr.address<4096> : !ptr.ptr<#llvm.address_space<1>>}> : () -> !ptr.ptr<#llvm.address_space<1>>
    %12 = "ptr.constant"() <{value = #ptr.address<3735928559> : !ptr.ptr<#llvm.address_space<3>>}> : () -> !ptr.ptr<#llvm.address_space<3>>
    "func.return"(%10, %11, %12) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>), sym_name = "constant_large_address_ops"}> ({
    %8 = "ptr.constant"() <{value = #ptr.address<4294967295> : !ptr.ptr<#ptr.generic_space>}> : () -> !ptr.ptr<#ptr.generic_space>
    %9 = "ptr.constant"() <{value = #ptr.address<1311768467463790320> : !ptr.ptr<#llvm.address_space<0>>}> : () -> !ptr.ptr<#llvm.address_space<0>>
    "func.return"(%8, %9) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) -> (i64, index, i32), sym_name = "ptr_diff_scalar_ops"}> ({
  ^bb0(%arg6: !ptr.ptr<#ptr.generic_space>, %arg7: !ptr.ptr<#ptr.generic_space>):
    %5 = "ptr.ptr_diff"(%arg6, %arg7) <{flags = 0 : i8}> : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) -> i64
    %6 = "ptr.ptr_diff"(%arg6, %arg7) <{flags = 0 : i8}> : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) -> index
    %7 = "ptr.ptr_diff"(%arg6, %arg7) <{flags = 1 : i8}> : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) -> i32
    "func.return"(%5, %6, %7) : (i64, index, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4x!ptr.ptr<#ptr.generic_space>>) -> (vector<4xi64>, vector<4xindex>), sym_name = "ptr_diff_vector_ops"}> ({
  ^bb0(%arg4: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg5: vector<4x!ptr.ptr<#ptr.generic_space>>):
    %3 = "ptr.ptr_diff"(%arg4, %arg5) <{flags = 0 : i8}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4x!ptr.ptr<#ptr.generic_space>>) -> vector<4xi64>
    %4 = "ptr.ptr_diff"(%arg4, %arg5) <{flags = 0 : i8}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4x!ptr.ptr<#ptr.generic_space>>) -> vector<4xindex>
    "func.return"(%3, %4) : (vector<4xi64>, vector<4xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8x!ptr.ptr<#ptr.generic_space>>) -> (tensor<8xi64>, tensor<8xi32>), sym_name = "ptr_diff_tensor_ops"}> ({
  ^bb0(%arg2: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg3: tensor<8x!ptr.ptr<#ptr.generic_space>>):
    %1 = "ptr.ptr_diff"(%arg2, %arg3) <{flags = 2 : i8}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8x!ptr.ptr<#ptr.generic_space>>) -> tensor<8xi64>
    %2 = "ptr.ptr_diff"(%arg2, %arg3) <{flags = 3 : i8}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8x!ptr.ptr<#ptr.generic_space>>) -> tensor<8xi32>
    "func.return"(%1, %2) : (tensor<8xi64>, tensor<8xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> tensor<4x8xi64>, sym_name = "ptr_diff_tensor_2d_ops"}> ({
  ^bb0(%arg0: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<4x8x!ptr.ptr<#ptr.generic_space>>):
    %0 = "ptr.ptr_diff"(%arg0, %arg1) <{flags = 0 : i8}> : (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> tensor<4x8xi64>
    "func.return"(%0) : (tensor<4x8xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ptr_types_cover_1 {
            input: r#"/// Check op assembly.
func.func @ptr_add_type_offset(%ptr: !ptr.ptr<#ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space> {
  %off = ptr.type_offset f32 : index
  %res = ptr.ptr_add %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  %res0 = ptr.ptr_add none %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  %res1 = ptr.ptr_add nusw %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  %res2 = ptr.ptr_add nuw %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  %res3 = ptr.ptr_add inbounds %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  return %res : !ptr.ptr<#ptr.generic_space>
}

/// Check cast ops assembly.
func.func @cast_ops(%mr: memref<f32, #ptr.generic_space>) -> memref<f32, #ptr.generic_space> {
  %ptr = ptr.to_ptr %mr : memref<f32, #ptr.generic_space> -> !ptr.ptr<#ptr.generic_space>
  %mda = ptr.get_metadata %mr : memref<f32, #ptr.generic_space>
  %res = ptr.from_ptr %ptr metadata %mda : !ptr.ptr<#ptr.generic_space> -> memref<f32, #ptr.generic_space>
  %mr0 = ptr.from_ptr %ptr : !ptr.ptr<#ptr.generic_space> -> memref<f32, #ptr.generic_space>
  return %res : memref<f32, #ptr.generic_space>
}

/// Check load ops assembly.
func.func @load_ops(%arg0: !ptr.ptr<#ptr.generic_space>) -> (f32, f32, f32, f32, f32, i64, i32) {
  %0 = ptr.load %arg0 : !ptr.ptr<#ptr.generic_space> -> f32
  %1 = ptr.load volatile %arg0 : !ptr.ptr<#ptr.generic_space> -> f32
  %2 = ptr.load %arg0 nontemporal : !ptr.ptr<#ptr.generic_space> -> f32
  %3 = ptr.load %arg0 invariant : !ptr.ptr<#ptr.generic_space> -> f32
  %4 = ptr.load %arg0 invariant_group : !ptr.ptr<#ptr.generic_space> -> f32
  %5 = ptr.load %arg0 atomic monotonic alignment = 8 : !ptr.ptr<#ptr.generic_space> -> i64
  %6 = ptr.load volatile %arg0 atomic syncscope("workgroup") seq_cst nontemporal alignment = 4 : !ptr.ptr<#ptr.generic_space> -> i32
  return %0, %1, %2, %3, %4, %5, %6 : f32, f32, f32, f32, f32, i64, i32
}

/// Check store ops assembly.
func.func @store_ops(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: f32, %arg2: i64, %arg3: i32) {
  ptr.store %arg1, %arg0 : f32, !ptr.ptr<#ptr.generic_space>
  ptr.store volatile %arg1, %arg0 : f32, !ptr.ptr<#ptr.generic_space>
  ptr.store %arg1, %arg0 nontemporal : f32, !ptr.ptr<#ptr.generic_space>
  ptr.store %arg1, %arg0 invariant_group : f32, !ptr.ptr<#ptr.generic_space>
  ptr.store %arg2, %arg0 atomic monotonic alignment = 8 : i64, !ptr.ptr<#ptr.generic_space>
  ptr.store volatile %arg3, %arg0 atomic syncscope("workgroup") release nontemporal alignment = 4 : i32, !ptr.ptr<#ptr.generic_space>
  return
}

/// Test load operations with llvm.address_space memory space
func.func @llvm_load(%arg0: !ptr.ptr<#llvm.address_space<1>>) -> (f32, i32) {
  %0 = ptr.load %arg0 : !ptr.ptr<#llvm.address_space<1>> -> f32
  %1 = ptr.load volatile %arg0 atomic acquire alignment = 4 : !ptr.ptr<#llvm.address_space<1>> -> i32
  return %0, %1 : f32, i32
}

/// Test store operations with llvm.address_space memory space
func.func @llvm_store(%arg0: !ptr.ptr<#llvm.address_space<2>>, %arg1: f32, %arg2: i64) {
  ptr.store %arg1, %arg0 : f32, !ptr.ptr<#llvm.address_space<2>>
  ptr.store %arg2, %arg0 atomic release alignment = 8 : i64, !ptr.ptr<#llvm.address_space<2>>
  return
}

/// Test gather operations
func.func @gather_ops(%ptrs: vector<4x!ptr.ptr<#ptr.generic_space>>, %mask: vector<4xi1>, %passthrough: vector<4xf32>) -> vector<4xf32> {
  %0 = ptr.gather %ptrs, %mask, %passthrough : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
  %1 = ptr.gather %ptrs, %mask, %passthrough alignment = 8 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
  return %0 : vector<4xf32>
}

/// Test gather operations with tensors
func.func @gather_ops_tensor(%ptrs: tensor<8x!ptr.ptr<#ptr.generic_space>>, %mask: tensor<8xi1>, %passthrough: tensor<8xi32>) -> tensor<8xi32> {
  %0 = ptr.gather %ptrs, %mask, %passthrough : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
  %1 = ptr.gather %ptrs, %mask, %passthrough alignment = 4 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
  return %0 : tensor<8xi32>
}

/// Test scatter operations
func.func @scatter_ops(%value: vector<4xf32>, %ptrs: vector<4x!ptr.ptr<#ptr.generic_space>>, %mask: vector<4xi1>) {
  ptr.scatter %value, %ptrs, %mask : vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
  ptr.scatter %value, %ptrs, %mask alignment = 16 : vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
  return
}

/// Test scatter operations with tensors
func.func @scatter_ops_tensor(%value: tensor<8xi64>, %ptrs: tensor<8x!ptr.ptr<#ptr.generic_space>>, %mask: tensor<8xi1>) {
  ptr.scatter %value, %ptrs, %mask : tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>
  ptr.scatter %value, %ptrs, %mask alignment = 8 : tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>
  return
}

/// Test masked load operations
func.func @masked_load_ops(%ptr: !ptr.ptr<#ptr.generic_space>, %mask: vector<4xi1>, %passthrough: vector<4xf32>) -> vector<4xf32> {
  %0 = ptr.masked_load %ptr, %mask, %passthrough : !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
  %1 = ptr.masked_load %ptr, %mask, %passthrough alignment = 16 : !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
  return %0 : vector<4xf32>
}

/// Test masked load operations with tensors
func.func @masked_load_ops_tensor(%ptr: !ptr.ptr<#ptr.generic_space>, %mask: tensor<8xi1>, %passthrough: tensor<8xi32>) -> tensor<8xi32> {
  %0 = ptr.masked_load %ptr, %mask, %passthrough : !ptr.ptr<#ptr.generic_space> -> tensor<8xi32>
  %1 = ptr.masked_load %ptr, %mask, %passthrough alignment = 4 : !ptr.ptr<#ptr.generic_space> -> tensor<8xi32>
  return %0 : tensor<8xi32>
}

/// Test masked store operations
func.func @masked_store_ops(%value: vector<4xf32>, %ptr: !ptr.ptr<#ptr.generic_space>, %mask: vector<4xi1>) {
  ptr.masked_store %value, %ptr, %mask : vector<4xf32>, !ptr.ptr<#ptr.generic_space>
  ptr.masked_store %value, %ptr, %mask alignment = 32 : vector<4xf32>, !ptr.ptr<#ptr.generic_space>
  return
}

/// Test masked store operations with tensors
func.func @masked_store_ops_tensor(%value: tensor<8xi64>, %ptr: !ptr.ptr<#ptr.generic_space>, %mask: tensor<8xi1>) {
  ptr.masked_store %value, %ptr, %mask : tensor<8xi64>, !ptr.ptr<#ptr.generic_space>
  ptr.masked_store %value, %ptr, %mask alignment = 8 : tensor<8xi64>, !ptr.ptr<#ptr.generic_space>
  return
}

/// Test operations with LLVM address space
func.func @llvm_masked_ops(%ptr: !ptr.ptr<#llvm.address_space<3>>, %ptrs: vector<4x!ptr.ptr<#llvm.address_space<3>>>,
                           %mask: vector<4xi1>, %value: vector<4xf32>, %passthrough: vector<4xf32>) -> vector<4xf32> {
  // Gather from shared memory (address space 3)
  %0 = ptr.gather %ptrs, %mask, %passthrough alignment = 4 : vector<4x!ptr.ptr<#llvm.address_space<3>>> -> vector<4xf32>
  // Scatter to shared memory
  ptr.scatter %value, %ptrs, %mask alignment = 4 : vector<4xf32>, vector<4x!ptr.ptr<#llvm.address_space<3>>>
  // Masked load from shared memory
  %1 = ptr.masked_load %ptr, %mask, %passthrough alignment = 4 : !ptr.ptr<#llvm.address_space<3>> -> vector<4xf32>
  // Masked store to shared memory
  ptr.masked_store %value, %ptr, %mask alignment = 4 : vector<4xf32>, !ptr.ptr<#llvm.address_space<3>>
  return %0 : vector<4xf32>
}

/// Test ptr_add with shaped operands (vectors)
func.func @ptr_add_vector(%ptrs: vector<4x!ptr.ptr<#ptr.generic_space>>, %offsets: vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  %res0 = ptr.ptr_add none %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  %res1 = ptr.ptr_add nusw %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  %res2 = ptr.ptr_add nuw %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  %res3 = ptr.ptr_add inbounds %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  return %res : vector<4x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with shaped operands (tensors)
func.func @ptr_add_tensor(%ptrs: tensor<8x!ptr.ptr<#ptr.generic_space>>, %offsets: tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offsets : tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi64>
  return %res : tensor<8x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with 2D tensors
func.func @ptr_add_tensor_2d(%ptrs: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %offsets: tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offsets : tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>
  %res1 = ptr.ptr_add nuw %ptrs, %offsets : tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>
  return %res : tensor<4x8x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with scalar base and shaped offsets (vectors)
func.func @ptr_add_scalar_base_vector_offsets(%ptr: !ptr.ptr<#ptr.generic_space>, %offsets: vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  %res0 = ptr.ptr_add none %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  %res1 = ptr.ptr_add nusw %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  %res2 = ptr.ptr_add nuw %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  %res3 = ptr.ptr_add inbounds %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  return %res : vector<4x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with scalar base and shaped offsets (tensors)
func.func @ptr_add_scalar_base_tensor_offsets(%ptr: !ptr.ptr<#ptr.generic_space>, %offsets: tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  %res0 = ptr.ptr_add none %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  %res1 = ptr.ptr_add nusw %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  %res2 = ptr.ptr_add nuw %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  %res3 = ptr.ptr_add inbounds %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  return %res : tensor<8x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with shaped base and scalar offset (vectors)
func.func @ptr_add_vector_base_scalar_offset(%ptrs: vector<4x!ptr.ptr<#ptr.generic_space>>, %offset: index) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  %res0 = ptr.ptr_add none %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  %res1 = ptr.ptr_add nusw %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  %res2 = ptr.ptr_add nuw %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  %res3 = ptr.ptr_add inbounds %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  return %res : vector<4x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with shaped base and scalar offset (tensors)
func.func @ptr_add_tensor_base_scalar_offset(%ptrs: tensor<8x!ptr.ptr<#ptr.generic_space>>, %offset: i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  %res0 = ptr.ptr_add none %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  %res1 = ptr.ptr_add nusw %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  %res2 = ptr.ptr_add nuw %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  %res3 = ptr.ptr_add inbounds %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  return %res : tensor<8x!ptr.ptr<#ptr.generic_space>>
}

/// Test constant operations with null pointer
func.func @constant_null_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>) {
  %null_generic = ptr.constant #ptr.null : !ptr.ptr<#ptr.generic_space>
  %null_as1 = ptr.constant #ptr.null : !ptr.ptr<#llvm.address_space<1>>
  return %null_generic, %null_as1 : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>
}

/// Test constant operations with address values
func.func @constant_address_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>) {
  %addr_0 = ptr.constant #ptr.address<0> : !ptr.ptr<#ptr.generic_space>
  %addr_1000 = ptr.constant #ptr.address<0x1000> : !ptr.ptr<#llvm.address_space<1>>
  %addr_deadbeef = ptr.constant #ptr.address<0xDEADBEEF> : !ptr.ptr<#llvm.address_space<3>>
  return %addr_0, %addr_1000, %addr_deadbeef : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>
}

/// Test constant operations with large address values
func.func @constant_large_address_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>) {
  %addr_max32 = ptr.constant #ptr.address<0xFFFFFFFF> : !ptr.ptr<#ptr.generic_space>
  %addr_large = ptr.constant #ptr.address<0x123456789ABCDEF0> : !ptr.ptr<#llvm.address_space<0>>
  return %addr_max32, %addr_large : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>
}

/// Test ptr_diff operations with scalar pointers
func.func @ptr_diff_scalar_ops(%ptr1: !ptr.ptr<#ptr.generic_space>, %ptr2: !ptr.ptr<#ptr.generic_space>) -> (i64, index, i32) {
  %diff_i64 = ptr.ptr_diff %ptr1, %ptr2 : !ptr.ptr<#ptr.generic_space> -> i64
  %diff_index = ptr.ptr_diff %ptr1, %ptr2 : !ptr.ptr<#ptr.generic_space> -> index
  %diff_i32 = ptr.ptr_diff nuw %ptr1, %ptr2 : !ptr.ptr<#ptr.generic_space> -> i32
  return %diff_i64, %diff_index, %diff_i32 : i64, index, i32
}

/// Test ptr_diff operations with vector pointers
func.func @ptr_diff_vector_ops(%ptrs1: vector<4x!ptr.ptr<#ptr.generic_space>>, %ptrs2: vector<4x!ptr.ptr<#ptr.generic_space>>) -> (vector<4xi64>, vector<4xindex>) {
  %diff_i64 = ptr.ptr_diff none %ptrs1, %ptrs2 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xi64>
  %diff_index = ptr.ptr_diff %ptrs1, %ptrs2 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xindex>
  return %diff_i64, %diff_index : vector<4xi64>, vector<4xindex>
}

/// Test ptr_diff operations with tensor pointers
func.func @ptr_diff_tensor_ops(%ptrs1: tensor<8x!ptr.ptr<#ptr.generic_space>>, %ptrs2: tensor<8x!ptr.ptr<#ptr.generic_space>>) -> (tensor<8xi64>, tensor<8xi32>) {
  %diff_i64 = ptr.ptr_diff nsw %ptrs1, %ptrs2 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi64>
  %diff_i32 = ptr.ptr_diff nsw | nuw %ptrs1, %ptrs2 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
  return %diff_i64, %diff_i32 : tensor<8xi64>, tensor<8xi32>
}

/// Test ptr_diff operations with 2D tensor pointers
func.func @ptr_diff_tensor_2d_ops(%ptrs1: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %ptrs2: tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> tensor<4x8xi64> {
  %diff = ptr.ptr_diff %ptrs1, %ptrs2 : tensor<4x8x!ptr.ptr<#ptr.generic_space>> -> tensor<4x8xi64>
  return %diff : tensor<4x8xi64>
}
"#,
            custom: r#"module {
  func.func @ptr_add_type_offset(%arg0: !ptr.ptr<#ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space> {
    %0 = ptr.type_offset f32 : index
    %1 = ptr.ptr_add %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    %2 = ptr.ptr_add %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    %3 = ptr.ptr_add nusw %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    %4 = ptr.ptr_add nuw %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    %5 = ptr.ptr_add inbounds %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    return %1 : !ptr.ptr<#ptr.generic_space>
  }
  func.func @cast_ops(%arg0: memref<f32, #ptr.generic_space>) -> memref<f32, #ptr.generic_space> {
    %0 = ptr.to_ptr %arg0 : memref<f32, #ptr.generic_space> -> <#ptr.generic_space>
    %1 = ptr.get_metadata %arg0 : memref<f32, #ptr.generic_space>
    %2 = ptr.from_ptr %0 metadata %1 : <#ptr.generic_space> -> memref<f32, #ptr.generic_space>
    %3 = ptr.from_ptr %0 : <#ptr.generic_space> -> memref<f32, #ptr.generic_space>
    return %2 : memref<f32, #ptr.generic_space>
  }
  func.func @load_ops(%arg0: !ptr.ptr<#ptr.generic_space>) -> (f32, f32, f32, f32, f32, i64, i32) {
    %0 = ptr.load %arg0 : !ptr.ptr<#ptr.generic_space> -> f32
    %1 = ptr.load volatile %arg0 : !ptr.ptr<#ptr.generic_space> -> f32
    %2 = ptr.load %arg0 nontemporal : !ptr.ptr<#ptr.generic_space> -> f32
    %3 = ptr.load %arg0 invariant : !ptr.ptr<#ptr.generic_space> -> f32
    %4 = ptr.load %arg0 invariant_group : !ptr.ptr<#ptr.generic_space> -> f32
    %5 = ptr.load %arg0 atomic monotonic alignment = 8 : !ptr.ptr<#ptr.generic_space> -> i64
    %6 = ptr.load volatile %arg0 atomic syncscope("workgroup") seq_cst nontemporal alignment = 4 : !ptr.ptr<#ptr.generic_space> -> i32
    return %0, %1, %2, %3, %4, %5, %6 : f32, f32, f32, f32, f32, i64, i32
  }
  func.func @store_ops(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: f32, %arg2: i64, %arg3: i32) {
    ptr.store %arg1, %arg0 : f32, !ptr.ptr<#ptr.generic_space>
    ptr.store volatile %arg1, %arg0 : f32, !ptr.ptr<#ptr.generic_space>
    ptr.store %arg1, %arg0 nontemporal : f32, !ptr.ptr<#ptr.generic_space>
    ptr.store %arg1, %arg0 invariant_group : f32, !ptr.ptr<#ptr.generic_space>
    ptr.store %arg2, %arg0 atomic monotonic alignment = 8 : i64, !ptr.ptr<#ptr.generic_space>
    ptr.store volatile %arg3, %arg0 atomic syncscope("workgroup") release nontemporal alignment = 4 : i32, !ptr.ptr<#ptr.generic_space>
    return
  }
  func.func @llvm_load(%arg0: !ptr.ptr<#llvm.address_space<1>>) -> (f32, i32) {
    %0 = ptr.load %arg0 : !ptr.ptr<#llvm.address_space<1>> -> f32
    %1 = ptr.load volatile %arg0 atomic acquire alignment = 4 : !ptr.ptr<#llvm.address_space<1>> -> i32
    return %0, %1 : f32, i32
  }
  func.func @llvm_store(%arg0: !ptr.ptr<#llvm.address_space<2>>, %arg1: f32, %arg2: i64) {
    ptr.store %arg1, %arg0 : f32, !ptr.ptr<#llvm.address_space<2>>
    ptr.store %arg2, %arg0 atomic release alignment = 8 : i64, !ptr.ptr<#llvm.address_space<2>>
    return
  }
  func.func @gather_ops(%arg0: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg1: vector<4xi1>, %arg2: vector<4xf32>) -> vector<4xf32> {
    %0 = ptr.gather %arg0, %arg1, %arg2 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
    %1 = ptr.gather %arg0, %arg1, %arg2 alignment = 8 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @gather_ops_tensor(%arg0: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<8xi1>, %arg2: tensor<8xi32>) -> tensor<8xi32> {
    %0 = ptr.gather %arg0, %arg1, %arg2 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
    %1 = ptr.gather %arg0, %arg1, %arg2 alignment = 4 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
    return %0 : tensor<8xi32>
  }
  func.func @scatter_ops(%arg0: vector<4xf32>, %arg1: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg2: vector<4xi1>) {
    ptr.scatter %arg0, %arg1, %arg2 : vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
    ptr.scatter %arg0, %arg1, %arg2 alignment = 16 : vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
    return
  }
  func.func @scatter_ops_tensor(%arg0: tensor<8xi64>, %arg1: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg2: tensor<8xi1>) {
    ptr.scatter %arg0, %arg1, %arg2 : tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>
    ptr.scatter %arg0, %arg1, %arg2 alignment = 8 : tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>
    return
  }
  func.func @masked_load_ops(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: vector<4xi1>, %arg2: vector<4xf32>) -> vector<4xf32> {
    %0 = ptr.masked_load %arg0, %arg1, %arg2 : !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
    %1 = ptr.masked_load %arg0, %arg1, %arg2 alignment = 16 : !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @masked_load_ops_tensor(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: tensor<8xi1>, %arg2: tensor<8xi32>) -> tensor<8xi32> {
    %0 = ptr.masked_load %arg0, %arg1, %arg2 : !ptr.ptr<#ptr.generic_space> -> tensor<8xi32>
    %1 = ptr.masked_load %arg0, %arg1, %arg2 alignment = 4 : !ptr.ptr<#ptr.generic_space> -> tensor<8xi32>
    return %0 : tensor<8xi32>
  }
  func.func @masked_store_ops(%arg0: vector<4xf32>, %arg1: !ptr.ptr<#ptr.generic_space>, %arg2: vector<4xi1>) {
    ptr.masked_store %arg0, %arg1, %arg2 : vector<4xf32>, !ptr.ptr<#ptr.generic_space>
    ptr.masked_store %arg0, %arg1, %arg2 alignment = 32 : vector<4xf32>, !ptr.ptr<#ptr.generic_space>
    return
  }
  func.func @masked_store_ops_tensor(%arg0: tensor<8xi64>, %arg1: !ptr.ptr<#ptr.generic_space>, %arg2: tensor<8xi1>) {
    ptr.masked_store %arg0, %arg1, %arg2 : tensor<8xi64>, !ptr.ptr<#ptr.generic_space>
    ptr.masked_store %arg0, %arg1, %arg2 alignment = 8 : tensor<8xi64>, !ptr.ptr<#ptr.generic_space>
    return
  }
  func.func @llvm_masked_ops(%arg0: !ptr.ptr<#llvm.address_space<3>>, %arg1: vector<4x!ptr.ptr<#llvm.address_space<3>>>, %arg2: vector<4xi1>, %arg3: vector<4xf32>, %arg4: vector<4xf32>) -> vector<4xf32> {
    %0 = ptr.gather %arg1, %arg2, %arg4 alignment = 4 : vector<4x!ptr.ptr<#llvm.address_space<3>>> -> vector<4xf32>
    ptr.scatter %arg3, %arg1, %arg2 alignment = 4 : vector<4xf32>, vector<4x!ptr.ptr<#llvm.address_space<3>>>
    %1 = ptr.masked_load %arg0, %arg2, %arg4 alignment = 4 : !ptr.ptr<#llvm.address_space<3>> -> vector<4xf32>
    ptr.masked_store %arg3, %arg0, %arg2 alignment = 4 : vector<4xf32>, !ptr.ptr<#llvm.address_space<3>>
    return %0 : vector<4xf32>
  }
  func.func @ptr_add_vector(%arg0: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg1: vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    %1 = ptr.ptr_add %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    %2 = ptr.ptr_add nusw %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    %3 = ptr.ptr_add nuw %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    return %0 : vector<4x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_tensor(%arg0: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi64>
    return %0 : tensor<8x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_tensor_2d(%arg0: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>
    %1 = ptr.ptr_add nuw %arg0, %arg1 : tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>
    return %0 : tensor<4x8x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_scalar_base_vector_offsets(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    %1 = ptr.ptr_add %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    %2 = ptr.ptr_add nusw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    %3 = ptr.ptr_add nuw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    return %0 : vector<4x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_scalar_base_tensor_offsets(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    %1 = ptr.ptr_add %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    %2 = ptr.ptr_add nusw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    %3 = ptr.ptr_add nuw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    return %0 : tensor<8x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_vector_base_scalar_offset(%arg0: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg1: index) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    %1 = ptr.ptr_add %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    %2 = ptr.ptr_add nusw %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    %3 = ptr.ptr_add nuw %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    return %0 : vector<4x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_tensor_base_scalar_offset(%arg0: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg1: i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    %1 = ptr.ptr_add %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    %2 = ptr.ptr_add nusw %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    %3 = ptr.ptr_add nuw %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    return %0 : tensor<8x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @constant_null_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>) {
    %0 = ptr.constant #ptr.null : !ptr.ptr<#ptr.generic_space>
    %1 = ptr.constant #ptr.null : !ptr.ptr<#llvm.address_space<1>>
    return %0, %1 : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>
  }
  func.func @constant_address_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>) {
    %0 = ptr.constant #ptr.address<0> : !ptr.ptr<#ptr.generic_space>
    %1 = ptr.constant #ptr.address<4096> : !ptr.ptr<#llvm.address_space<1>>
    %2 = ptr.constant #ptr.address<3735928559> : !ptr.ptr<#llvm.address_space<3>>
    return %0, %1, %2 : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>
  }
  func.func @constant_large_address_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>) {
    %0 = ptr.constant #ptr.address<4294967295> : !ptr.ptr<#ptr.generic_space>
    %1 = ptr.constant #ptr.address<1311768467463790320> : !ptr.ptr<#llvm.address_space<0>>
    return %0, %1 : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>
  }
  func.func @ptr_diff_scalar_ops(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: !ptr.ptr<#ptr.generic_space>) -> (i64, index, i32) {
    %0 = ptr.ptr_diff %arg0, %arg1 : !ptr.ptr<#ptr.generic_space> -> i64
    %1 = ptr.ptr_diff %arg0, %arg1 : !ptr.ptr<#ptr.generic_space> -> index
    %2 = ptr.ptr_diff nuw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space> -> i32
    return %0, %1, %2 : i64, index, i32
  }
  func.func @ptr_diff_vector_ops(%arg0: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg1: vector<4x!ptr.ptr<#ptr.generic_space>>) -> (vector<4xi64>, vector<4xindex>) {
    %0 = ptr.ptr_diff %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xi64>
    %1 = ptr.ptr_diff %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xindex>
    return %0, %1 : vector<4xi64>, vector<4xindex>
  }
  func.func @ptr_diff_tensor_ops(%arg0: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<8x!ptr.ptr<#ptr.generic_space>>) -> (tensor<8xi64>, tensor<8xi32>) {
    %0 = ptr.ptr_diff nsw %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi64>
    %1 = ptr.ptr_diff nuw|nsw %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
    return %0, %1 : tensor<8xi64>, tensor<8xi32>
  }
  func.func @ptr_diff_tensor_2d_ops(%arg0: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> tensor<4x8xi64> {
    %0 = ptr.ptr_diff %arg0, %arg1 : tensor<4x8x!ptr.ptr<#ptr.generic_space>> -> tensor<4x8xi64>
    return %0 : tensor<4x8xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space>, sym_name = "ptr_add_type_offset"}> ({
  ^bb0(%arg61: !ptr.ptr<#ptr.generic_space>):
    %66 = "ptr.type_offset"() <{elementType = f32}> : () -> index
    %67 = "ptr.ptr_add"(%arg61, %66) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %68 = "ptr.ptr_add"(%arg61, %66) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %69 = "ptr.ptr_add"(%arg61, %66) <{flags = 1 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %70 = "ptr.ptr_add"(%arg61, %66) <{flags = 2 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %71 = "ptr.ptr_add"(%arg61, %66) <{flags = 3 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    "func.return"(%67) : (!ptr.ptr<#ptr.generic_space>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<f32, #ptr.generic_space>) -> memref<f32, #ptr.generic_space>, sym_name = "cast_ops"}> ({
  ^bb0(%arg60: memref<f32, #ptr.generic_space>):
    %62 = "ptr.to_ptr"(%arg60) : (memref<f32, #ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space>
    %63 = "ptr.get_metadata"(%arg60) : (memref<f32, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<f32, #ptr.generic_space>>
    %64 = "ptr.from_ptr"(%62, %63) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr_metadata<memref<f32, #ptr.generic_space>>) -> memref<f32, #ptr.generic_space>
    %65 = "ptr.from_ptr"(%62) : (!ptr.ptr<#ptr.generic_space>) -> memref<f32, #ptr.generic_space>
    "func.return"(%64) : (memref<f32, #ptr.generic_space>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>) -> (f32, f32, f32, f32, f32, i64, i32), sym_name = "load_ops"}> ({
  ^bb0(%arg59: !ptr.ptr<#ptr.generic_space>):
    %55 = "ptr.load"(%arg59) <{alignment = [], invariant = false, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %56 = "ptr.load"(%arg59) <{alignment = [], invariant = false, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %57 = "ptr.load"(%arg59) <{alignment = [], invariant = false, invariantGroup = false, nontemporal, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %58 = "ptr.load"(%arg59) <{alignment = [], invariant, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %59 = "ptr.load"(%arg59) <{alignment = [], invariant = false, invariantGroup, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %60 = "ptr.load"(%arg59) <{alignment = [8], invariant = false, invariantGroup = false, nontemporal = false, ordering = 2 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> i64
    %61 = "ptr.load"(%arg59) <{alignment = [4], invariant = false, invariantGroup = false, nontemporal, ordering = 6 : i32, syncscope = "workgroup", volatile_}> : (!ptr.ptr<#ptr.generic_space>) -> i32
    "func.return"(%55, %56, %57, %58, %59, %60, %61) : (f32, f32, f32, f32, f32, i64, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, f32, i64, i32) -> (), sym_name = "store_ops"}> ({
  ^bb0(%arg55: !ptr.ptr<#ptr.generic_space>, %arg56: f32, %arg57: i64, %arg58: i32):
    "ptr.store"(%arg56, %arg55) <{alignment = [], invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg56, %arg55) <{alignment = [], invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_}> : (f32, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg56, %arg55) <{alignment = [], invariantGroup = false, nontemporal, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg56, %arg55) <{alignment = [], invariantGroup, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg57, %arg55) <{alignment = [8], invariantGroup = false, nontemporal = false, ordering = 2 : i32, volatile_ = false}> : (i64, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg58, %arg55) <{alignment = [4], invariantGroup = false, nontemporal, ordering = 4 : i32, syncscope = "workgroup", volatile_}> : (i32, !ptr.ptr<#ptr.generic_space>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#llvm.address_space<1>>) -> (f32, i32), sym_name = "llvm_load"}> ({
  ^bb0(%arg54: !ptr.ptr<#llvm.address_space<1>>):
    %53 = "ptr.load"(%arg54) <{alignment = [], invariant = false, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#llvm.address_space<1>>) -> f32
    %54 = "ptr.load"(%arg54) <{alignment = [4], invariant = false, invariantGroup = false, nontemporal = false, ordering = 3 : i32, volatile_}> : (!ptr.ptr<#llvm.address_space<1>>) -> i32
    "func.return"(%53, %54) : (f32, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#llvm.address_space<2>>, f32, i64) -> (), sym_name = "llvm_store"}> ({
  ^bb0(%arg51: !ptr.ptr<#llvm.address_space<2>>, %arg52: f32, %arg53: i64):
    "ptr.store"(%arg52, %arg51) <{alignment = [], invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#llvm.address_space<2>>) -> ()
    "ptr.store"(%arg53, %arg51) <{alignment = [8], invariantGroup = false, nontemporal = false, ordering = 4 : i32, volatile_ = false}> : (i64, !ptr.ptr<#llvm.address_space<2>>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>, sym_name = "gather_ops"}> ({
  ^bb0(%arg48: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg49: vector<4xi1>, %arg50: vector<4xf32>):
    %51 = "ptr.gather"(%arg48, %arg49, %arg50) <{alignment = []}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    %52 = "ptr.gather"(%arg48, %arg49, %arg50) <{alignment = [8]}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "func.return"(%51) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>, sym_name = "gather_ops_tensor"}> ({
  ^bb0(%arg45: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg46: tensor<8xi1>, %arg47: tensor<8xi32>):
    %49 = "ptr.gather"(%arg45, %arg46, %arg47) <{alignment = []}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>
    %50 = "ptr.gather"(%arg45, %arg46, %arg47) <{alignment = [4]}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>
    "func.return"(%49) : (tensor<8xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>) -> (), sym_name = "scatter_ops"}> ({
  ^bb0(%arg42: vector<4xf32>, %arg43: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg44: vector<4xi1>):
    "ptr.scatter"(%arg42, %arg43, %arg44) <{alignment = []}> : (vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>) -> ()
    "ptr.scatter"(%arg42, %arg43, %arg44) <{alignment = [16]}> : (vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>) -> (), sym_name = "scatter_ops_tensor"}> ({
  ^bb0(%arg39: tensor<8xi64>, %arg40: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg41: tensor<8xi1>):
    "ptr.scatter"(%arg39, %arg40, %arg41) <{alignment = []}> : (tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>) -> ()
    "ptr.scatter"(%arg39, %arg40, %arg41) <{alignment = [8]}> : (tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>, sym_name = "masked_load_ops"}> ({
  ^bb0(%arg36: !ptr.ptr<#ptr.generic_space>, %arg37: vector<4xi1>, %arg38: vector<4xf32>):
    %47 = "ptr.masked_load"(%arg36, %arg37, %arg38) <{alignment = []}> : (!ptr.ptr<#ptr.generic_space>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    %48 = "ptr.masked_load"(%arg36, %arg37, %arg38) <{alignment = [16]}> : (!ptr.ptr<#ptr.generic_space>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "func.return"(%47) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>, sym_name = "masked_load_ops_tensor"}> ({
  ^bb0(%arg33: !ptr.ptr<#ptr.generic_space>, %arg34: tensor<8xi1>, %arg35: tensor<8xi32>):
    %45 = "ptr.masked_load"(%arg33, %arg34, %arg35) <{alignment = []}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>
    %46 = "ptr.masked_load"(%arg33, %arg34, %arg35) <{alignment = [4]}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>
    "func.return"(%45) : (tensor<8xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>, !ptr.ptr<#ptr.generic_space>, vector<4xi1>) -> (), sym_name = "masked_store_ops"}> ({
  ^bb0(%arg30: vector<4xf32>, %arg31: !ptr.ptr<#ptr.generic_space>, %arg32: vector<4xi1>):
    "ptr.masked_store"(%arg30, %arg31, %arg32) <{alignment = []}> : (vector<4xf32>, !ptr.ptr<#ptr.generic_space>, vector<4xi1>) -> ()
    "ptr.masked_store"(%arg30, %arg31, %arg32) <{alignment = [32]}> : (vector<4xf32>, !ptr.ptr<#ptr.generic_space>, vector<4xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8xi64>, !ptr.ptr<#ptr.generic_space>, tensor<8xi1>) -> (), sym_name = "masked_store_ops_tensor"}> ({
  ^bb0(%arg27: tensor<8xi64>, %arg28: !ptr.ptr<#ptr.generic_space>, %arg29: tensor<8xi1>):
    "ptr.masked_store"(%arg27, %arg28, %arg29) <{alignment = []}> : (tensor<8xi64>, !ptr.ptr<#ptr.generic_space>, tensor<8xi1>) -> ()
    "ptr.masked_store"(%arg27, %arg28, %arg29) <{alignment = [8]}> : (tensor<8xi64>, !ptr.ptr<#ptr.generic_space>, tensor<8xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#llvm.address_space<3>>, vector<4x!ptr.ptr<#llvm.address_space<3>>>, vector<4xi1>, vector<4xf32>, vector<4xf32>) -> vector<4xf32>, sym_name = "llvm_masked_ops"}> ({
  ^bb0(%arg22: !ptr.ptr<#llvm.address_space<3>>, %arg23: vector<4x!ptr.ptr<#llvm.address_space<3>>>, %arg24: vector<4xi1>, %arg25: vector<4xf32>, %arg26: vector<4xf32>):
    %43 = "ptr.gather"(%arg23, %arg24, %arg26) <{alignment = [4]}> : (vector<4x!ptr.ptr<#llvm.address_space<3>>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "ptr.scatter"(%arg25, %arg23, %arg24) <{alignment = [4]}> : (vector<4xf32>, vector<4x!ptr.ptr<#llvm.address_space<3>>>, vector<4xi1>) -> ()
    %44 = "ptr.masked_load"(%arg22, %arg24, %arg26) <{alignment = [4]}> : (!ptr.ptr<#llvm.address_space<3>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "ptr.masked_store"(%arg25, %arg22, %arg24) <{alignment = [4]}> : (vector<4xf32>, !ptr.ptr<#llvm.address_space<3>>, vector<4xi1>) -> ()
    "func.return"(%43) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_vector"}> ({
  ^bb0(%arg20: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg21: vector<4xindex>):
    %38 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 0 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %39 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 0 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %40 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 1 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %41 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 2 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %42 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 3 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%38) : (vector<4x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_tensor"}> ({
  ^bb0(%arg18: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg19: tensor<8xi64>):
    %37 = "ptr.ptr_add"(%arg18, %arg19) <{flags = 0 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%37) : (tensor<8x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_tensor_2d"}> ({
  ^bb0(%arg16: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %arg17: tensor<4x8xindex>):
    %35 = "ptr.ptr_add"(%arg16, %arg17) <{flags = 0 : i32}> : (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>>
    %36 = "ptr.ptr_add"(%arg16, %arg17) <{flags = 2 : i32}> : (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%35) : (tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_scalar_base_vector_offsets"}> ({
  ^bb0(%arg14: !ptr.ptr<#ptr.generic_space>, %arg15: vector<4xindex>):
    %30 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %31 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %32 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 1 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %33 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 2 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %34 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 3 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%30) : (vector<4x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_scalar_base_tensor_offsets"}> ({
  ^bb0(%arg12: !ptr.ptr<#ptr.generic_space>, %arg13: tensor<8xi64>):
    %25 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %26 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %27 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 1 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %28 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 2 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %29 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 3 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%25) : (tensor<8x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_vector_base_scalar_offset"}> ({
  ^bb0(%arg10: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg11: index):
    %20 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 0 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %21 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 0 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %22 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 1 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %23 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 2 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %24 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 3 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%20) : (vector<4x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_tensor_base_scalar_offset"}> ({
  ^bb0(%arg8: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg9: i64):
    %15 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 0 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %16 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 0 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %17 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 1 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %18 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 2 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %19 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 3 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%15) : (tensor<8x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>), sym_name = "constant_null_ops"}> ({
    %13 = "ptr.constant"() <{value = #ptr.null : !ptr.ptr<#ptr.generic_space>}> : () -> !ptr.ptr<#ptr.generic_space>
    %14 = "ptr.constant"() <{value = #ptr.null : !ptr.ptr<#llvm.address_space<1>>}> : () -> !ptr.ptr<#llvm.address_space<1>>
    "func.return"(%13, %14) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>), sym_name = "constant_address_ops"}> ({
    %10 = "ptr.constant"() <{value = #ptr.address<0> : !ptr.ptr<#ptr.generic_space>}> : () -> !ptr.ptr<#ptr.generic_space>
    %11 = "ptr.constant"() <{value = #ptr.address<4096> : !ptr.ptr<#llvm.address_space<1>>}> : () -> !ptr.ptr<#llvm.address_space<1>>
    %12 = "ptr.constant"() <{value = #ptr.address<3735928559> : !ptr.ptr<#llvm.address_space<3>>}> : () -> !ptr.ptr<#llvm.address_space<3>>
    "func.return"(%10, %11, %12) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>), sym_name = "constant_large_address_ops"}> ({
    %8 = "ptr.constant"() <{value = #ptr.address<4294967295> : !ptr.ptr<#ptr.generic_space>}> : () -> !ptr.ptr<#ptr.generic_space>
    %9 = "ptr.constant"() <{value = #ptr.address<1311768467463790320> : !ptr.ptr<#llvm.address_space<0>>}> : () -> !ptr.ptr<#llvm.address_space<0>>
    "func.return"(%8, %9) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) -> (i64, index, i32), sym_name = "ptr_diff_scalar_ops"}> ({
  ^bb0(%arg6: !ptr.ptr<#ptr.generic_space>, %arg7: !ptr.ptr<#ptr.generic_space>):
    %5 = "ptr.ptr_diff"(%arg6, %arg7) <{flags = 0 : i8}> : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) -> i64
    %6 = "ptr.ptr_diff"(%arg6, %arg7) <{flags = 0 : i8}> : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) -> index
    %7 = "ptr.ptr_diff"(%arg6, %arg7) <{flags = 1 : i8}> : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) -> i32
    "func.return"(%5, %6, %7) : (i64, index, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4x!ptr.ptr<#ptr.generic_space>>) -> (vector<4xi64>, vector<4xindex>), sym_name = "ptr_diff_vector_ops"}> ({
  ^bb0(%arg4: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg5: vector<4x!ptr.ptr<#ptr.generic_space>>):
    %3 = "ptr.ptr_diff"(%arg4, %arg5) <{flags = 0 : i8}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4x!ptr.ptr<#ptr.generic_space>>) -> vector<4xi64>
    %4 = "ptr.ptr_diff"(%arg4, %arg5) <{flags = 0 : i8}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4x!ptr.ptr<#ptr.generic_space>>) -> vector<4xindex>
    "func.return"(%3, %4) : (vector<4xi64>, vector<4xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8x!ptr.ptr<#ptr.generic_space>>) -> (tensor<8xi64>, tensor<8xi32>), sym_name = "ptr_diff_tensor_ops"}> ({
  ^bb0(%arg2: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg3: tensor<8x!ptr.ptr<#ptr.generic_space>>):
    %1 = "ptr.ptr_diff"(%arg2, %arg3) <{flags = 2 : i8}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8x!ptr.ptr<#ptr.generic_space>>) -> tensor<8xi64>
    %2 = "ptr.ptr_diff"(%arg2, %arg3) <{flags = 3 : i8}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8x!ptr.ptr<#ptr.generic_space>>) -> tensor<8xi32>
    "func.return"(%1, %2) : (tensor<8xi64>, tensor<8xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> tensor<4x8xi64>, sym_name = "ptr_diff_tensor_2d_ops"}> ({
  ^bb0(%arg0: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<4x8x!ptr.ptr<#ptr.generic_space>>):
    %0 = "ptr.ptr_diff"(%arg0, %arg1) <{flags = 0 : i8}> : (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> tensor<4x8xi64>
    "func.return"(%0) : (tensor<4x8xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ptr_types_cover_2 {
            input: r#"/// Check op assembly.
func.func @ptr_add_type_offset(%ptr: !ptr.ptr<#ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space> {
  %off = ptr.type_offset f32 : index
  %res = ptr.ptr_add %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  %res0 = ptr.ptr_add none %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  %res1 = ptr.ptr_add nusw %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  %res2 = ptr.ptr_add nuw %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  %res3 = ptr.ptr_add inbounds %ptr, %off : !ptr.ptr<#ptr.generic_space>, index
  return %res : !ptr.ptr<#ptr.generic_space>
}

/// Check cast ops assembly.
func.func @cast_ops(%mr: memref<f32, #ptr.generic_space>) -> memref<f32, #ptr.generic_space> {
  %ptr = ptr.to_ptr %mr : memref<f32, #ptr.generic_space> -> !ptr.ptr<#ptr.generic_space>
  %mda = ptr.get_metadata %mr : memref<f32, #ptr.generic_space>
  %res = ptr.from_ptr %ptr metadata %mda : !ptr.ptr<#ptr.generic_space> -> memref<f32, #ptr.generic_space>
  %mr0 = ptr.from_ptr %ptr : !ptr.ptr<#ptr.generic_space> -> memref<f32, #ptr.generic_space>
  return %res : memref<f32, #ptr.generic_space>
}

/// Check load ops assembly.
func.func @load_ops(%arg0: !ptr.ptr<#ptr.generic_space>) -> (f32, f32, f32, f32, f32, i64, i32) {
  %0 = ptr.load %arg0 : !ptr.ptr<#ptr.generic_space> -> f32
  %1 = ptr.load volatile %arg0 : !ptr.ptr<#ptr.generic_space> -> f32
  %2 = ptr.load %arg0 nontemporal : !ptr.ptr<#ptr.generic_space> -> f32
  %3 = ptr.load %arg0 invariant : !ptr.ptr<#ptr.generic_space> -> f32
  %4 = ptr.load %arg0 invariant_group : !ptr.ptr<#ptr.generic_space> -> f32
  %5 = ptr.load %arg0 atomic monotonic alignment = 8 : !ptr.ptr<#ptr.generic_space> -> i64
  %6 = ptr.load volatile %arg0 atomic syncscope("workgroup") unordered nontemporal alignment = 4 : !ptr.ptr<#ptr.generic_space> -> i32
  return %0, %1, %2, %3, %4, %5, %6 : f32, f32, f32, f32, f32, i64, i32
}

/// Check store ops assembly.
func.func @store_ops(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: f32, %arg2: i64, %arg3: i32) {
  ptr.store %arg1, %arg0 : f32, !ptr.ptr<#ptr.generic_space>
  ptr.store volatile %arg1, %arg0 : f32, !ptr.ptr<#ptr.generic_space>
  ptr.store %arg1, %arg0 nontemporal : f32, !ptr.ptr<#ptr.generic_space>
  ptr.store %arg1, %arg0 invariant_group : f32, !ptr.ptr<#ptr.generic_space>
  ptr.store %arg2, %arg0 atomic monotonic alignment = 8 : i64, !ptr.ptr<#ptr.generic_space>
  ptr.store volatile %arg3, %arg0 atomic syncscope("workgroup") release nontemporal alignment = 4 : i32, !ptr.ptr<#ptr.generic_space>
  return
}

/// Test load operations with llvm.address_space memory space
func.func @llvm_load(%arg0: !ptr.ptr<#llvm.address_space<1>>) -> (f32, i32) {
  %0 = ptr.load %arg0 : !ptr.ptr<#llvm.address_space<1>> -> f32
  %1 = ptr.load volatile %arg0 atomic acquire alignment = 4 : !ptr.ptr<#llvm.address_space<1>> -> i32
  return %0, %1 : f32, i32
}

/// Test store operations with llvm.address_space memory space
func.func @llvm_store(%arg0: !ptr.ptr<#llvm.address_space<2>>, %arg1: f32, %arg2: i64) {
  ptr.store %arg1, %arg0 : f32, !ptr.ptr<#llvm.address_space<2>>
  ptr.store %arg2, %arg0 atomic release alignment = 8 : i64, !ptr.ptr<#llvm.address_space<2>>
  return
}

/// Test gather operations
func.func @gather_ops(%ptrs: vector<4x!ptr.ptr<#ptr.generic_space>>, %mask: vector<4xi1>, %passthrough: vector<4xf32>) -> vector<4xf32> {
  %0 = ptr.gather %ptrs, %mask, %passthrough : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
  %1 = ptr.gather %ptrs, %mask, %passthrough alignment = 8 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
  return %0 : vector<4xf32>
}

/// Test gather operations with tensors
func.func @gather_ops_tensor(%ptrs: tensor<8x!ptr.ptr<#ptr.generic_space>>, %mask: tensor<8xi1>, %passthrough: tensor<8xi32>) -> tensor<8xi32> {
  %0 = ptr.gather %ptrs, %mask, %passthrough : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
  %1 = ptr.gather %ptrs, %mask, %passthrough alignment = 4 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
  return %0 : tensor<8xi32>
}

/// Test scatter operations
func.func @scatter_ops(%value: vector<4xf32>, %ptrs: vector<4x!ptr.ptr<#ptr.generic_space>>, %mask: vector<4xi1>) {
  ptr.scatter %value, %ptrs, %mask : vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
  ptr.scatter %value, %ptrs, %mask alignment = 16 : vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
  return
}

/// Test scatter operations with tensors
func.func @scatter_ops_tensor(%value: tensor<8xi64>, %ptrs: tensor<8x!ptr.ptr<#ptr.generic_space>>, %mask: tensor<8xi1>) {
  ptr.scatter %value, %ptrs, %mask : tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>
  ptr.scatter %value, %ptrs, %mask alignment = 8 : tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>
  return
}

/// Test masked load operations
func.func @masked_load_ops(%ptr: !ptr.ptr<#ptr.generic_space>, %mask: vector<4xi1>, %passthrough: vector<4xf32>) -> vector<4xf32> {
  %0 = ptr.masked_load %ptr, %mask, %passthrough : !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
  %1 = ptr.masked_load %ptr, %mask, %passthrough alignment = 16 : !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
  return %0 : vector<4xf32>
}

/// Test masked load operations with tensors
func.func @masked_load_ops_tensor(%ptr: !ptr.ptr<#ptr.generic_space>, %mask: tensor<8xi1>, %passthrough: tensor<8xi32>) -> tensor<8xi32> {
  %0 = ptr.masked_load %ptr, %mask, %passthrough : !ptr.ptr<#ptr.generic_space> -> tensor<8xi32>
  %1 = ptr.masked_load %ptr, %mask, %passthrough alignment = 4 : !ptr.ptr<#ptr.generic_space> -> tensor<8xi32>
  return %0 : tensor<8xi32>
}

/// Test masked store operations
func.func @masked_store_ops(%value: vector<4xf32>, %ptr: !ptr.ptr<#ptr.generic_space>, %mask: vector<4xi1>) {
  ptr.masked_store %value, %ptr, %mask : vector<4xf32>, !ptr.ptr<#ptr.generic_space>
  ptr.masked_store %value, %ptr, %mask alignment = 32 : vector<4xf32>, !ptr.ptr<#ptr.generic_space>
  return
}

/// Test masked store operations with tensors
func.func @masked_store_ops_tensor(%value: tensor<8xi64>, %ptr: !ptr.ptr<#ptr.generic_space>, %mask: tensor<8xi1>) {
  ptr.masked_store %value, %ptr, %mask : tensor<8xi64>, !ptr.ptr<#ptr.generic_space>
  ptr.masked_store %value, %ptr, %mask alignment = 8 : tensor<8xi64>, !ptr.ptr<#ptr.generic_space>
  return
}

/// Test operations with LLVM address space
func.func @llvm_masked_ops(%ptr: !ptr.ptr<#llvm.address_space<3>>, %ptrs: vector<4x!ptr.ptr<#llvm.address_space<3>>>,
                           %mask: vector<4xi1>, %value: vector<4xf32>, %passthrough: vector<4xf32>) -> vector<4xf32> {
  // Gather from shared memory (address space 3)
  %0 = ptr.gather %ptrs, %mask, %passthrough alignment = 4 : vector<4x!ptr.ptr<#llvm.address_space<3>>> -> vector<4xf32>
  // Scatter to shared memory
  ptr.scatter %value, %ptrs, %mask alignment = 4 : vector<4xf32>, vector<4x!ptr.ptr<#llvm.address_space<3>>>
  // Masked load from shared memory
  %1 = ptr.masked_load %ptr, %mask, %passthrough alignment = 4 : !ptr.ptr<#llvm.address_space<3>> -> vector<4xf32>
  // Masked store to shared memory
  ptr.masked_store %value, %ptr, %mask alignment = 4 : vector<4xf32>, !ptr.ptr<#llvm.address_space<3>>
  return %0 : vector<4xf32>
}

/// Test ptr_add with shaped operands (vectors)
func.func @ptr_add_vector(%ptrs: vector<4x!ptr.ptr<#ptr.generic_space>>, %offsets: vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  %res0 = ptr.ptr_add none %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  %res1 = ptr.ptr_add nusw %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  %res2 = ptr.ptr_add nuw %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  %res3 = ptr.ptr_add inbounds %ptrs, %offsets : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
  return %res : vector<4x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with shaped operands (tensors)
func.func @ptr_add_tensor(%ptrs: tensor<8x!ptr.ptr<#ptr.generic_space>>, %offsets: tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offsets : tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi64>
  return %res : tensor<8x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with 2D tensors
func.func @ptr_add_tensor_2d(%ptrs: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %offsets: tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offsets : tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>
  %res1 = ptr.ptr_add nuw %ptrs, %offsets : tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>
  return %res : tensor<4x8x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with scalar base and shaped offsets (vectors)
func.func @ptr_add_scalar_base_vector_offsets(%ptr: !ptr.ptr<#ptr.generic_space>, %offsets: vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  %res0 = ptr.ptr_add none %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  %res1 = ptr.ptr_add nusw %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  %res2 = ptr.ptr_add nuw %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  %res3 = ptr.ptr_add inbounds %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
  return %res : vector<4x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with scalar base and shaped offsets (tensors)
func.func @ptr_add_scalar_base_tensor_offsets(%ptr: !ptr.ptr<#ptr.generic_space>, %offsets: tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  %res0 = ptr.ptr_add none %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  %res1 = ptr.ptr_add nusw %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  %res2 = ptr.ptr_add nuw %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  %res3 = ptr.ptr_add inbounds %ptr, %offsets : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
  return %res : tensor<8x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with shaped base and scalar offset (vectors)
func.func @ptr_add_vector_base_scalar_offset(%ptrs: vector<4x!ptr.ptr<#ptr.generic_space>>, %offset: index) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  %res0 = ptr.ptr_add none %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  %res1 = ptr.ptr_add nusw %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  %res2 = ptr.ptr_add nuw %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  %res3 = ptr.ptr_add inbounds %ptrs, %offset : vector<4x!ptr.ptr<#ptr.generic_space>>, index
  return %res : vector<4x!ptr.ptr<#ptr.generic_space>>
}

/// Test ptr_add with shaped base and scalar offset (tensors)
func.func @ptr_add_tensor_base_scalar_offset(%ptrs: tensor<8x!ptr.ptr<#ptr.generic_space>>, %offset: i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
  %res = ptr.ptr_add %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  %res0 = ptr.ptr_add none %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  %res1 = ptr.ptr_add nusw %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  %res2 = ptr.ptr_add nuw %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  %res3 = ptr.ptr_add inbounds %ptrs, %offset : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
  return %res : tensor<8x!ptr.ptr<#ptr.generic_space>>
}

/// Test constant operations with null pointer
func.func @constant_null_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>) {
  %null_generic = ptr.constant #ptr.null : !ptr.ptr<#ptr.generic_space>
  %null_as1 = ptr.constant #ptr.null : !ptr.ptr<#llvm.address_space<1>>
  return %null_generic, %null_as1 : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>
}

/// Test constant operations with address values
func.func @constant_address_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>) {
  %addr_0 = ptr.constant #ptr.address<0> : !ptr.ptr<#ptr.generic_space>
  %addr_1000 = ptr.constant #ptr.address<0x1000> : !ptr.ptr<#llvm.address_space<1>>
  %addr_deadbeef = ptr.constant #ptr.address<0xDEADBEEF> : !ptr.ptr<#llvm.address_space<3>>
  return %addr_0, %addr_1000, %addr_deadbeef : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>
}

/// Test constant operations with large address values
func.func @constant_large_address_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>) {
  %addr_max32 = ptr.constant #ptr.address<0xFFFFFFFF> : !ptr.ptr<#ptr.generic_space>
  %addr_large = ptr.constant #ptr.address<0x123456789ABCDEF0> : !ptr.ptr<#llvm.address_space<0>>
  return %addr_max32, %addr_large : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>
}

/// Test ptr_diff operations with scalar pointers
func.func @ptr_diff_scalar_ops(%ptr1: !ptr.ptr<#ptr.generic_space>, %ptr2: !ptr.ptr<#ptr.generic_space>) -> (i64, index, i32) {
  %diff_i64 = ptr.ptr_diff %ptr1, %ptr2 : !ptr.ptr<#ptr.generic_space> -> i64
  %diff_index = ptr.ptr_diff %ptr1, %ptr2 : !ptr.ptr<#ptr.generic_space> -> index
  %diff_i32 = ptr.ptr_diff nuw %ptr1, %ptr2 : !ptr.ptr<#ptr.generic_space> -> i32
  return %diff_i64, %diff_index, %diff_i32 : i64, index, i32
}

/// Test ptr_diff operations with vector pointers
func.func @ptr_diff_vector_ops(%ptrs1: vector<4x!ptr.ptr<#ptr.generic_space>>, %ptrs2: vector<4x!ptr.ptr<#ptr.generic_space>>) -> (vector<4xi64>, vector<4xindex>) {
  %diff_i64 = ptr.ptr_diff none %ptrs1, %ptrs2 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xi64>
  %diff_index = ptr.ptr_diff %ptrs1, %ptrs2 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xindex>
  return %diff_i64, %diff_index : vector<4xi64>, vector<4xindex>
}

/// Test ptr_diff operations with tensor pointers
func.func @ptr_diff_tensor_ops(%ptrs1: tensor<8x!ptr.ptr<#ptr.generic_space>>, %ptrs2: tensor<8x!ptr.ptr<#ptr.generic_space>>) -> (tensor<8xi64>, tensor<8xi32>) {
  %diff_i64 = ptr.ptr_diff nsw %ptrs1, %ptrs2 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi64>
  %diff_i32 = ptr.ptr_diff nsw | nuw %ptrs1, %ptrs2 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
  return %diff_i64, %diff_i32 : tensor<8xi64>, tensor<8xi32>
}

/// Test ptr_diff operations with 2D tensor pointers
func.func @ptr_diff_tensor_2d_ops(%ptrs1: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %ptrs2: tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> tensor<4x8xi64> {
  %diff = ptr.ptr_diff %ptrs1, %ptrs2 : tensor<4x8x!ptr.ptr<#ptr.generic_space>> -> tensor<4x8xi64>
  return %diff : tensor<4x8xi64>
}
"#,
            custom: r#"module {
  func.func @ptr_add_type_offset(%arg0: !ptr.ptr<#ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space> {
    %0 = ptr.type_offset f32 : index
    %1 = ptr.ptr_add %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    %2 = ptr.ptr_add %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    %3 = ptr.ptr_add nusw %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    %4 = ptr.ptr_add nuw %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    %5 = ptr.ptr_add inbounds %arg0, %0 : !ptr.ptr<#ptr.generic_space>, index
    return %1 : !ptr.ptr<#ptr.generic_space>
  }
  func.func @cast_ops(%arg0: memref<f32, #ptr.generic_space>) -> memref<f32, #ptr.generic_space> {
    %0 = ptr.to_ptr %arg0 : memref<f32, #ptr.generic_space> -> <#ptr.generic_space>
    %1 = ptr.get_metadata %arg0 : memref<f32, #ptr.generic_space>
    %2 = ptr.from_ptr %0 metadata %1 : <#ptr.generic_space> -> memref<f32, #ptr.generic_space>
    %3 = ptr.from_ptr %0 : <#ptr.generic_space> -> memref<f32, #ptr.generic_space>
    return %2 : memref<f32, #ptr.generic_space>
  }
  func.func @load_ops(%arg0: !ptr.ptr<#ptr.generic_space>) -> (f32, f32, f32, f32, f32, i64, i32) {
    %0 = ptr.load %arg0 : !ptr.ptr<#ptr.generic_space> -> f32
    %1 = ptr.load volatile %arg0 : !ptr.ptr<#ptr.generic_space> -> f32
    %2 = ptr.load %arg0 nontemporal : !ptr.ptr<#ptr.generic_space> -> f32
    %3 = ptr.load %arg0 invariant : !ptr.ptr<#ptr.generic_space> -> f32
    %4 = ptr.load %arg0 invariant_group : !ptr.ptr<#ptr.generic_space> -> f32
    %5 = ptr.load %arg0 atomic monotonic alignment = 8 : !ptr.ptr<#ptr.generic_space> -> i64
    %6 = ptr.load volatile %arg0 atomic syncscope("workgroup") unordered nontemporal alignment = 4 : !ptr.ptr<#ptr.generic_space> -> i32
    return %0, %1, %2, %3, %4, %5, %6 : f32, f32, f32, f32, f32, i64, i32
  }
  func.func @store_ops(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: f32, %arg2: i64, %arg3: i32) {
    ptr.store %arg1, %arg0 : f32, !ptr.ptr<#ptr.generic_space>
    ptr.store volatile %arg1, %arg0 : f32, !ptr.ptr<#ptr.generic_space>
    ptr.store %arg1, %arg0 nontemporal : f32, !ptr.ptr<#ptr.generic_space>
    ptr.store %arg1, %arg0 invariant_group : f32, !ptr.ptr<#ptr.generic_space>
    ptr.store %arg2, %arg0 atomic monotonic alignment = 8 : i64, !ptr.ptr<#ptr.generic_space>
    ptr.store volatile %arg3, %arg0 atomic syncscope("workgroup") release nontemporal alignment = 4 : i32, !ptr.ptr<#ptr.generic_space>
    return
  }
  func.func @llvm_load(%arg0: !ptr.ptr<#llvm.address_space<1>>) -> (f32, i32) {
    %0 = ptr.load %arg0 : !ptr.ptr<#llvm.address_space<1>> -> f32
    %1 = ptr.load volatile %arg0 atomic acquire alignment = 4 : !ptr.ptr<#llvm.address_space<1>> -> i32
    return %0, %1 : f32, i32
  }
  func.func @llvm_store(%arg0: !ptr.ptr<#llvm.address_space<2>>, %arg1: f32, %arg2: i64) {
    ptr.store %arg1, %arg0 : f32, !ptr.ptr<#llvm.address_space<2>>
    ptr.store %arg2, %arg0 atomic release alignment = 8 : i64, !ptr.ptr<#llvm.address_space<2>>
    return
  }
  func.func @gather_ops(%arg0: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg1: vector<4xi1>, %arg2: vector<4xf32>) -> vector<4xf32> {
    %0 = ptr.gather %arg0, %arg1, %arg2 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
    %1 = ptr.gather %arg0, %arg1, %arg2 alignment = 8 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @gather_ops_tensor(%arg0: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<8xi1>, %arg2: tensor<8xi32>) -> tensor<8xi32> {
    %0 = ptr.gather %arg0, %arg1, %arg2 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
    %1 = ptr.gather %arg0, %arg1, %arg2 alignment = 4 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
    return %0 : tensor<8xi32>
  }
  func.func @scatter_ops(%arg0: vector<4xf32>, %arg1: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg2: vector<4xi1>) {
    ptr.scatter %arg0, %arg1, %arg2 : vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
    ptr.scatter %arg0, %arg1, %arg2 alignment = 16 : vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>
    return
  }
  func.func @scatter_ops_tensor(%arg0: tensor<8xi64>, %arg1: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg2: tensor<8xi1>) {
    ptr.scatter %arg0, %arg1, %arg2 : tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>
    ptr.scatter %arg0, %arg1, %arg2 alignment = 8 : tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>
    return
  }
  func.func @masked_load_ops(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: vector<4xi1>, %arg2: vector<4xf32>) -> vector<4xf32> {
    %0 = ptr.masked_load %arg0, %arg1, %arg2 : !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
    %1 = ptr.masked_load %arg0, %arg1, %arg2 alignment = 16 : !ptr.ptr<#ptr.generic_space> -> vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @masked_load_ops_tensor(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: tensor<8xi1>, %arg2: tensor<8xi32>) -> tensor<8xi32> {
    %0 = ptr.masked_load %arg0, %arg1, %arg2 : !ptr.ptr<#ptr.generic_space> -> tensor<8xi32>
    %1 = ptr.masked_load %arg0, %arg1, %arg2 alignment = 4 : !ptr.ptr<#ptr.generic_space> -> tensor<8xi32>
    return %0 : tensor<8xi32>
  }
  func.func @masked_store_ops(%arg0: vector<4xf32>, %arg1: !ptr.ptr<#ptr.generic_space>, %arg2: vector<4xi1>) {
    ptr.masked_store %arg0, %arg1, %arg2 : vector<4xf32>, !ptr.ptr<#ptr.generic_space>
    ptr.masked_store %arg0, %arg1, %arg2 alignment = 32 : vector<4xf32>, !ptr.ptr<#ptr.generic_space>
    return
  }
  func.func @masked_store_ops_tensor(%arg0: tensor<8xi64>, %arg1: !ptr.ptr<#ptr.generic_space>, %arg2: tensor<8xi1>) {
    ptr.masked_store %arg0, %arg1, %arg2 : tensor<8xi64>, !ptr.ptr<#ptr.generic_space>
    ptr.masked_store %arg0, %arg1, %arg2 alignment = 8 : tensor<8xi64>, !ptr.ptr<#ptr.generic_space>
    return
  }
  func.func @llvm_masked_ops(%arg0: !ptr.ptr<#llvm.address_space<3>>, %arg1: vector<4x!ptr.ptr<#llvm.address_space<3>>>, %arg2: vector<4xi1>, %arg3: vector<4xf32>, %arg4: vector<4xf32>) -> vector<4xf32> {
    %0 = ptr.gather %arg1, %arg2, %arg4 alignment = 4 : vector<4x!ptr.ptr<#llvm.address_space<3>>> -> vector<4xf32>
    ptr.scatter %arg3, %arg1, %arg2 alignment = 4 : vector<4xf32>, vector<4x!ptr.ptr<#llvm.address_space<3>>>
    %1 = ptr.masked_load %arg0, %arg2, %arg4 alignment = 4 : !ptr.ptr<#llvm.address_space<3>> -> vector<4xf32>
    ptr.masked_store %arg3, %arg0, %arg2 alignment = 4 : vector<4xf32>, !ptr.ptr<#llvm.address_space<3>>
    return %0 : vector<4xf32>
  }
  func.func @ptr_add_vector(%arg0: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg1: vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    %1 = ptr.ptr_add %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    %2 = ptr.ptr_add nusw %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    %3 = ptr.ptr_add nuw %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>
    return %0 : vector<4x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_tensor(%arg0: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi64>
    return %0 : tensor<8x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_tensor_2d(%arg0: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>
    %1 = ptr.ptr_add nuw %arg0, %arg1 : tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>
    return %0 : tensor<4x8x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_scalar_base_vector_offsets(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    %1 = ptr.ptr_add %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    %2 = ptr.ptr_add nusw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    %3 = ptr.ptr_add nuw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, vector<4xindex>
    return %0 : vector<4x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_scalar_base_tensor_offsets(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    %1 = ptr.ptr_add %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    %2 = ptr.ptr_add nusw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    %3 = ptr.ptr_add nuw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, tensor<8xi64>
    return %0 : tensor<8x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_vector_base_scalar_offset(%arg0: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg1: index) -> vector<4x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    %1 = ptr.ptr_add %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    %2 = ptr.ptr_add nusw %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    %3 = ptr.ptr_add nuw %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, index
    return %0 : vector<4x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @ptr_add_tensor_base_scalar_offset(%arg0: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg1: i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>> {
    %0 = ptr.ptr_add %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    %1 = ptr.ptr_add %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    %2 = ptr.ptr_add nusw %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    %3 = ptr.ptr_add nuw %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    %4 = ptr.ptr_add inbounds %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>>, i64
    return %0 : tensor<8x!ptr.ptr<#ptr.generic_space>>
  }
  func.func @constant_null_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>) {
    %0 = ptr.constant #ptr.null : !ptr.ptr<#ptr.generic_space>
    %1 = ptr.constant #ptr.null : !ptr.ptr<#llvm.address_space<1>>
    return %0, %1 : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>
  }
  func.func @constant_address_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>) {
    %0 = ptr.constant #ptr.address<0> : !ptr.ptr<#ptr.generic_space>
    %1 = ptr.constant #ptr.address<4096> : !ptr.ptr<#llvm.address_space<1>>
    %2 = ptr.constant #ptr.address<3735928559> : !ptr.ptr<#llvm.address_space<3>>
    return %0, %1, %2 : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>
  }
  func.func @constant_large_address_ops() -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>) {
    %0 = ptr.constant #ptr.address<4294967295> : !ptr.ptr<#ptr.generic_space>
    %1 = ptr.constant #ptr.address<1311768467463790320> : !ptr.ptr<#llvm.address_space<0>>
    return %0, %1 : !ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>
  }
  func.func @ptr_diff_scalar_ops(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: !ptr.ptr<#ptr.generic_space>) -> (i64, index, i32) {
    %0 = ptr.ptr_diff %arg0, %arg1 : !ptr.ptr<#ptr.generic_space> -> i64
    %1 = ptr.ptr_diff %arg0, %arg1 : !ptr.ptr<#ptr.generic_space> -> index
    %2 = ptr.ptr_diff nuw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space> -> i32
    return %0, %1, %2 : i64, index, i32
  }
  func.func @ptr_diff_vector_ops(%arg0: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg1: vector<4x!ptr.ptr<#ptr.generic_space>>) -> (vector<4xi64>, vector<4xindex>) {
    %0 = ptr.ptr_diff %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xi64>
    %1 = ptr.ptr_diff %arg0, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xindex>
    return %0, %1 : vector<4xi64>, vector<4xindex>
  }
  func.func @ptr_diff_tensor_ops(%arg0: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<8x!ptr.ptr<#ptr.generic_space>>) -> (tensor<8xi64>, tensor<8xi32>) {
    %0 = ptr.ptr_diff nsw %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi64>
    %1 = ptr.ptr_diff nuw|nsw %arg0, %arg1 : tensor<8x!ptr.ptr<#ptr.generic_space>> -> tensor<8xi32>
    return %0, %1 : tensor<8xi64>, tensor<8xi32>
  }
  func.func @ptr_diff_tensor_2d_ops(%arg0: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> tensor<4x8xi64> {
    %0 = ptr.ptr_diff %arg0, %arg1 : tensor<4x8x!ptr.ptr<#ptr.generic_space>> -> tensor<4x8xi64>
    return %0 : tensor<4x8xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space>, sym_name = "ptr_add_type_offset"}> ({
  ^bb0(%arg61: !ptr.ptr<#ptr.generic_space>):
    %66 = "ptr.type_offset"() <{elementType = f32}> : () -> index
    %67 = "ptr.ptr_add"(%arg61, %66) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %68 = "ptr.ptr_add"(%arg61, %66) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %69 = "ptr.ptr_add"(%arg61, %66) <{flags = 1 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %70 = "ptr.ptr_add"(%arg61, %66) <{flags = 2 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    %71 = "ptr.ptr_add"(%arg61, %66) <{flags = 3 : i32}> : (!ptr.ptr<#ptr.generic_space>, index) -> !ptr.ptr<#ptr.generic_space>
    "func.return"(%67) : (!ptr.ptr<#ptr.generic_space>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<f32, #ptr.generic_space>) -> memref<f32, #ptr.generic_space>, sym_name = "cast_ops"}> ({
  ^bb0(%arg60: memref<f32, #ptr.generic_space>):
    %62 = "ptr.to_ptr"(%arg60) : (memref<f32, #ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space>
    %63 = "ptr.get_metadata"(%arg60) : (memref<f32, #ptr.generic_space>) -> !ptr.ptr_metadata<memref<f32, #ptr.generic_space>>
    %64 = "ptr.from_ptr"(%62, %63) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr_metadata<memref<f32, #ptr.generic_space>>) -> memref<f32, #ptr.generic_space>
    %65 = "ptr.from_ptr"(%62) : (!ptr.ptr<#ptr.generic_space>) -> memref<f32, #ptr.generic_space>
    "func.return"(%64) : (memref<f32, #ptr.generic_space>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>) -> (f32, f32, f32, f32, f32, i64, i32), sym_name = "load_ops"}> ({
  ^bb0(%arg59: !ptr.ptr<#ptr.generic_space>):
    %55 = "ptr.load"(%arg59) <{alignment = [], invariant = false, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %56 = "ptr.load"(%arg59) <{alignment = [], invariant = false, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %57 = "ptr.load"(%arg59) <{alignment = [], invariant = false, invariantGroup = false, nontemporal, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %58 = "ptr.load"(%arg59) <{alignment = [], invariant, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %59 = "ptr.load"(%arg59) <{alignment = [], invariant = false, invariantGroup, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> f32
    %60 = "ptr.load"(%arg59) <{alignment = [8], invariant = false, invariantGroup = false, nontemporal = false, ordering = 2 : i32, volatile_ = false}> : (!ptr.ptr<#ptr.generic_space>) -> i64
    %61 = "ptr.load"(%arg59) <{alignment = [4], invariant = false, invariantGroup = false, nontemporal, ordering = 1 : i32, syncscope = "workgroup", volatile_}> : (!ptr.ptr<#ptr.generic_space>) -> i32
    "func.return"(%55, %56, %57, %58, %59, %60, %61) : (f32, f32, f32, f32, f32, i64, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, f32, i64, i32) -> (), sym_name = "store_ops"}> ({
  ^bb0(%arg55: !ptr.ptr<#ptr.generic_space>, %arg56: f32, %arg57: i64, %arg58: i32):
    "ptr.store"(%arg56, %arg55) <{alignment = [], invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg56, %arg55) <{alignment = [], invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_}> : (f32, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg56, %arg55) <{alignment = [], invariantGroup = false, nontemporal, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg56, %arg55) <{alignment = [], invariantGroup, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg57, %arg55) <{alignment = [8], invariantGroup = false, nontemporal = false, ordering = 2 : i32, volatile_ = false}> : (i64, !ptr.ptr<#ptr.generic_space>) -> ()
    "ptr.store"(%arg58, %arg55) <{alignment = [4], invariantGroup = false, nontemporal, ordering = 4 : i32, syncscope = "workgroup", volatile_}> : (i32, !ptr.ptr<#ptr.generic_space>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#llvm.address_space<1>>) -> (f32, i32), sym_name = "llvm_load"}> ({
  ^bb0(%arg54: !ptr.ptr<#llvm.address_space<1>>):
    %53 = "ptr.load"(%arg54) <{alignment = [], invariant = false, invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (!ptr.ptr<#llvm.address_space<1>>) -> f32
    %54 = "ptr.load"(%arg54) <{alignment = [4], invariant = false, invariantGroup = false, nontemporal = false, ordering = 3 : i32, volatile_}> : (!ptr.ptr<#llvm.address_space<1>>) -> i32
    "func.return"(%53, %54) : (f32, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#llvm.address_space<2>>, f32, i64) -> (), sym_name = "llvm_store"}> ({
  ^bb0(%arg51: !ptr.ptr<#llvm.address_space<2>>, %arg52: f32, %arg53: i64):
    "ptr.store"(%arg52, %arg51) <{alignment = [], invariantGroup = false, nontemporal = false, ordering = 0 : i32, volatile_ = false}> : (f32, !ptr.ptr<#llvm.address_space<2>>) -> ()
    "ptr.store"(%arg53, %arg51) <{alignment = [8], invariantGroup = false, nontemporal = false, ordering = 4 : i32, volatile_ = false}> : (i64, !ptr.ptr<#llvm.address_space<2>>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>, sym_name = "gather_ops"}> ({
  ^bb0(%arg48: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg49: vector<4xi1>, %arg50: vector<4xf32>):
    %51 = "ptr.gather"(%arg48, %arg49, %arg50) <{alignment = []}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    %52 = "ptr.gather"(%arg48, %arg49, %arg50) <{alignment = [8]}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "func.return"(%51) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>, sym_name = "gather_ops_tensor"}> ({
  ^bb0(%arg45: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg46: tensor<8xi1>, %arg47: tensor<8xi32>):
    %49 = "ptr.gather"(%arg45, %arg46, %arg47) <{alignment = []}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>
    %50 = "ptr.gather"(%arg45, %arg46, %arg47) <{alignment = [4]}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>
    "func.return"(%49) : (tensor<8xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>) -> (), sym_name = "scatter_ops"}> ({
  ^bb0(%arg42: vector<4xf32>, %arg43: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg44: vector<4xi1>):
    "ptr.scatter"(%arg42, %arg43, %arg44) <{alignment = []}> : (vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>) -> ()
    "ptr.scatter"(%arg42, %arg43, %arg44) <{alignment = [16]}> : (vector<4xf32>, vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>) -> (), sym_name = "scatter_ops_tensor"}> ({
  ^bb0(%arg39: tensor<8xi64>, %arg40: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg41: tensor<8xi1>):
    "ptr.scatter"(%arg39, %arg40, %arg41) <{alignment = []}> : (tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>) -> ()
    "ptr.scatter"(%arg39, %arg40, %arg41) <{alignment = [8]}> : (tensor<8xi64>, tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>, sym_name = "masked_load_ops"}> ({
  ^bb0(%arg36: !ptr.ptr<#ptr.generic_space>, %arg37: vector<4xi1>, %arg38: vector<4xf32>):
    %47 = "ptr.masked_load"(%arg36, %arg37, %arg38) <{alignment = []}> : (!ptr.ptr<#ptr.generic_space>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    %48 = "ptr.masked_load"(%arg36, %arg37, %arg38) <{alignment = [16]}> : (!ptr.ptr<#ptr.generic_space>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "func.return"(%47) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>, sym_name = "masked_load_ops_tensor"}> ({
  ^bb0(%arg33: !ptr.ptr<#ptr.generic_space>, %arg34: tensor<8xi1>, %arg35: tensor<8xi32>):
    %45 = "ptr.masked_load"(%arg33, %arg34, %arg35) <{alignment = []}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>
    %46 = "ptr.masked_load"(%arg33, %arg34, %arg35) <{alignment = [4]}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi1>, tensor<8xi32>) -> tensor<8xi32>
    "func.return"(%45) : (tensor<8xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>, !ptr.ptr<#ptr.generic_space>, vector<4xi1>) -> (), sym_name = "masked_store_ops"}> ({
  ^bb0(%arg30: vector<4xf32>, %arg31: !ptr.ptr<#ptr.generic_space>, %arg32: vector<4xi1>):
    "ptr.masked_store"(%arg30, %arg31, %arg32) <{alignment = []}> : (vector<4xf32>, !ptr.ptr<#ptr.generic_space>, vector<4xi1>) -> ()
    "ptr.masked_store"(%arg30, %arg31, %arg32) <{alignment = [32]}> : (vector<4xf32>, !ptr.ptr<#ptr.generic_space>, vector<4xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8xi64>, !ptr.ptr<#ptr.generic_space>, tensor<8xi1>) -> (), sym_name = "masked_store_ops_tensor"}> ({
  ^bb0(%arg27: tensor<8xi64>, %arg28: !ptr.ptr<#ptr.generic_space>, %arg29: tensor<8xi1>):
    "ptr.masked_store"(%arg27, %arg28, %arg29) <{alignment = []}> : (tensor<8xi64>, !ptr.ptr<#ptr.generic_space>, tensor<8xi1>) -> ()
    "ptr.masked_store"(%arg27, %arg28, %arg29) <{alignment = [8]}> : (tensor<8xi64>, !ptr.ptr<#ptr.generic_space>, tensor<8xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#llvm.address_space<3>>, vector<4x!ptr.ptr<#llvm.address_space<3>>>, vector<4xi1>, vector<4xf32>, vector<4xf32>) -> vector<4xf32>, sym_name = "llvm_masked_ops"}> ({
  ^bb0(%arg22: !ptr.ptr<#llvm.address_space<3>>, %arg23: vector<4x!ptr.ptr<#llvm.address_space<3>>>, %arg24: vector<4xi1>, %arg25: vector<4xf32>, %arg26: vector<4xf32>):
    %43 = "ptr.gather"(%arg23, %arg24, %arg26) <{alignment = [4]}> : (vector<4x!ptr.ptr<#llvm.address_space<3>>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "ptr.scatter"(%arg25, %arg23, %arg24) <{alignment = [4]}> : (vector<4xf32>, vector<4x!ptr.ptr<#llvm.address_space<3>>>, vector<4xi1>) -> ()
    %44 = "ptr.masked_load"(%arg22, %arg24, %arg26) <{alignment = [4]}> : (!ptr.ptr<#llvm.address_space<3>>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "ptr.masked_store"(%arg25, %arg22, %arg24) <{alignment = [4]}> : (vector<4xf32>, !ptr.ptr<#llvm.address_space<3>>, vector<4xi1>) -> ()
    "func.return"(%43) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_vector"}> ({
  ^bb0(%arg20: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg21: vector<4xindex>):
    %38 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 0 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %39 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 0 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %40 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 1 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %41 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 2 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %42 = "ptr.ptr_add"(%arg20, %arg21) <{flags = 3 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%38) : (vector<4x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_tensor"}> ({
  ^bb0(%arg18: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg19: tensor<8xi64>):
    %37 = "ptr.ptr_add"(%arg18, %arg19) <{flags = 0 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%37) : (tensor<8x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_tensor_2d"}> ({
  ^bb0(%arg16: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %arg17: tensor<4x8xindex>):
    %35 = "ptr.ptr_add"(%arg16, %arg17) <{flags = 0 : i32}> : (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>>
    %36 = "ptr.ptr_add"(%arg16, %arg17) <{flags = 2 : i32}> : (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8xindex>) -> tensor<4x8x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%35) : (tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_scalar_base_vector_offsets"}> ({
  ^bb0(%arg14: !ptr.ptr<#ptr.generic_space>, %arg15: vector<4xindex>):
    %30 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %31 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %32 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 1 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %33 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 2 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %34 = "ptr.ptr_add"(%arg14, %arg15) <{flags = 3 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xindex>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%30) : (vector<4x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_scalar_base_tensor_offsets"}> ({
  ^bb0(%arg12: !ptr.ptr<#ptr.generic_space>, %arg13: tensor<8xi64>):
    %25 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %26 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %27 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 1 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %28 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 2 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %29 = "ptr.ptr_add"(%arg12, %arg13) <{flags = 3 : i32}> : (!ptr.ptr<#ptr.generic_space>, tensor<8xi64>) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%25) : (tensor<8x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_vector_base_scalar_offset"}> ({
  ^bb0(%arg10: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg11: index):
    %20 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 0 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %21 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 0 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %22 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 1 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %23 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 2 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %24 = "ptr.ptr_add"(%arg10, %arg11) <{flags = 3 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, index) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%20) : (vector<4x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>, sym_name = "ptr_add_tensor_base_scalar_offset"}> ({
  ^bb0(%arg8: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg9: i64):
    %15 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 0 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %16 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 0 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %17 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 1 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %18 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 2 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    %19 = "ptr.ptr_add"(%arg8, %arg9) <{flags = 3 : i32}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, i64) -> tensor<8x!ptr.ptr<#ptr.generic_space>>
    "func.return"(%15) : (tensor<8x!ptr.ptr<#ptr.generic_space>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>), sym_name = "constant_null_ops"}> ({
    %13 = "ptr.constant"() <{value = #ptr.null : !ptr.ptr<#ptr.generic_space>}> : () -> !ptr.ptr<#ptr.generic_space>
    %14 = "ptr.constant"() <{value = #ptr.null : !ptr.ptr<#llvm.address_space<1>>}> : () -> !ptr.ptr<#llvm.address_space<1>>
    "func.return"(%13, %14) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>), sym_name = "constant_address_ops"}> ({
    %10 = "ptr.constant"() <{value = #ptr.address<0> : !ptr.ptr<#ptr.generic_space>}> : () -> !ptr.ptr<#ptr.generic_space>
    %11 = "ptr.constant"() <{value = #ptr.address<4096> : !ptr.ptr<#llvm.address_space<1>>}> : () -> !ptr.ptr<#llvm.address_space<1>>
    %12 = "ptr.constant"() <{value = #ptr.address<3735928559> : !ptr.ptr<#llvm.address_space<3>>}> : () -> !ptr.ptr<#llvm.address_space<3>>
    "func.return"(%10, %11, %12) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<1>>, !ptr.ptr<#llvm.address_space<3>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>), sym_name = "constant_large_address_ops"}> ({
    %8 = "ptr.constant"() <{value = #ptr.address<4294967295> : !ptr.ptr<#ptr.generic_space>}> : () -> !ptr.ptr<#ptr.generic_space>
    %9 = "ptr.constant"() <{value = #ptr.address<1311768467463790320> : !ptr.ptr<#llvm.address_space<0>>}> : () -> !ptr.ptr<#llvm.address_space<0>>
    "func.return"(%8, %9) : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#llvm.address_space<0>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) -> (i64, index, i32), sym_name = "ptr_diff_scalar_ops"}> ({
  ^bb0(%arg6: !ptr.ptr<#ptr.generic_space>, %arg7: !ptr.ptr<#ptr.generic_space>):
    %5 = "ptr.ptr_diff"(%arg6, %arg7) <{flags = 0 : i8}> : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) -> i64
    %6 = "ptr.ptr_diff"(%arg6, %arg7) <{flags = 0 : i8}> : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) -> index
    %7 = "ptr.ptr_diff"(%arg6, %arg7) <{flags = 1 : i8}> : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) -> i32
    "func.return"(%5, %6, %7) : (i64, index, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4x!ptr.ptr<#ptr.generic_space>>) -> (vector<4xi64>, vector<4xindex>), sym_name = "ptr_diff_vector_ops"}> ({
  ^bb0(%arg4: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg5: vector<4x!ptr.ptr<#ptr.generic_space>>):
    %3 = "ptr.ptr_diff"(%arg4, %arg5) <{flags = 0 : i8}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4x!ptr.ptr<#ptr.generic_space>>) -> vector<4xi64>
    %4 = "ptr.ptr_diff"(%arg4, %arg5) <{flags = 0 : i8}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4x!ptr.ptr<#ptr.generic_space>>) -> vector<4xindex>
    "func.return"(%3, %4) : (vector<4xi64>, vector<4xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8x!ptr.ptr<#ptr.generic_space>>) -> (tensor<8xi64>, tensor<8xi32>), sym_name = "ptr_diff_tensor_ops"}> ({
  ^bb0(%arg2: tensor<8x!ptr.ptr<#ptr.generic_space>>, %arg3: tensor<8x!ptr.ptr<#ptr.generic_space>>):
    %1 = "ptr.ptr_diff"(%arg2, %arg3) <{flags = 2 : i8}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8x!ptr.ptr<#ptr.generic_space>>) -> tensor<8xi64>
    %2 = "ptr.ptr_diff"(%arg2, %arg3) <{flags = 3 : i8}> : (tensor<8x!ptr.ptr<#ptr.generic_space>>, tensor<8x!ptr.ptr<#ptr.generic_space>>) -> tensor<8xi32>
    "func.return"(%1, %2) : (tensor<8xi64>, tensor<8xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> tensor<4x8xi64>, sym_name = "ptr_diff_tensor_2d_ops"}> ({
  ^bb0(%arg0: tensor<4x8x!ptr.ptr<#ptr.generic_space>>, %arg1: tensor<4x8x!ptr.ptr<#ptr.generic_space>>):
    %0 = "ptr.ptr_diff"(%arg0, %arg1) <{flags = 0 : i8}> : (tensor<4x8x!ptr.ptr<#ptr.generic_space>>, tensor<4x8x!ptr.ptr<#ptr.generic_space>>) -> tensor<4x8xi64>
    "func.return"(%0) : (tensor<4x8xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify ptr_types_cover_3 {
            input: r#"func.func @f(%p: !ptr.ptr<#ptr.generic_space>) -> i32 {
  %r = ptr.load %p atomic acq_rel alignment = 4 : !ptr.ptr<#ptr.generic_space> -> i32
  return %r : i32
}
"#,
            error: r#"'ptr.load' op unsupported ordering 'acq_rel'"#,
        }
    }
}
