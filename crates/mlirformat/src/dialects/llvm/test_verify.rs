//! llvm 方言的 op 约束（类型约束与 `LLVMDialect.cpp` 手写校验，`traits(..)` 里，宏生成 `IRVerify`）：
//! 用例与报错文字取自上游 `Dialect/LLVMIR/invalid.mlir`（报错去掉 `'op' op ` 前缀，按包含比对）
use mlircontext::{Context, Op};

use crate::dialects::{builtin, func, llvm};
use crate::{Dialects, IRVerify, SsaCfg};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(llvm::LlvmDialect::all());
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
fn invalid_00() {
    err::<llvm::GEPOp>(r#"func.func @gep_too_few_dynamic(%base : !llvm.ptr) {
  %1 = "llvm.getelementptr"(%base) {elem_type = f32, rawConstantIndices = array<i32: -2147483648>} : (!llvm.ptr) -> !llvm.ptr
}"#, r#"expected as many dynamic indices as specified in 'rawConstantIndices'"#);
}

#[test]
fn invalid_01() {
    err::<llvm::LoadOp>(r#"func.func @load_non_llvm_type(%foo : memref<f32>) {
  llvm.load %foo : memref<f32> -> f32
}"#, r#"operand #0 must be LLVM pointer type"#);
}

#[test]
fn invalid_02() {
    err::<llvm::LoadOp>(r#"func.func @load_syncscope(%ptr : !llvm.ptr) {
  %1 = "llvm.load"(%ptr) {syncscope = "singlethread"} : (!llvm.ptr) -> (f32)
}"#, r#"expected syncscope to be null for non-atomic access"#);
}

#[test]
fn invalid_03() {
    err::<llvm::LoadOp>(r#"func.func @load_unsupported_ordering(%ptr : !llvm.ptr) {
  %1 = llvm.load %ptr atomic release {alignment = 4 : i64} : !llvm.ptr -> f32
}"#, r#"unsupported ordering 'release'"#);
}

#[test]
fn invalid_04() {
    err::<llvm::LoadOp>(r#"func.func @load_unsupported_type(%ptr : !llvm.ptr) {
  %1 = llvm.load %ptr atomic monotonic {alignment = 16 : i64} : !llvm.ptr -> f80
}"#, r#"unsupported type 'f80' for atomic access"#);
}

#[test]
fn invalid_05() {
    err::<llvm::LoadOp>(r#"func.func @load_unsupported_type(%ptr : !llvm.ptr) {
  %1 = llvm.load %ptr atomic monotonic {alignment = 16 : i64} : !llvm.ptr -> i1
}"#, r#"unsupported type 'i1' for atomic access"#);
}

#[test]
fn invalid_06() {
    err::<llvm::LoadOp>(r#"func.func @load_unsupported_type(%ptr : !llvm.ptr) {
  %1 = llvm.load %ptr atomic monotonic {alignment = 16 : i64} : !llvm.ptr -> i33
}"#, r#"unsupported type 'i33' for atomic access"#);
}

#[test]
fn invalid_07() {
    err::<llvm::LoadOp>(r#"func.func @load_unaligned_atomic(%ptr : !llvm.ptr) {
  %1 = llvm.load %ptr atomic monotonic : !llvm.ptr -> f32
}"#, r#"expected alignment for atomic access"#);
}

#[test]
fn invalid_08() {
    err::<llvm::StoreOp>(r#"func.func @store_syncscope(%val : f32, %ptr : !llvm.ptr) {
  "llvm.store"(%val, %ptr) {syncscope = "singlethread"} : (f32, !llvm.ptr) -> ()
}"#, r#"expected syncscope to be null for non-atomic access"#);
}

#[test]
fn invalid_09() {
    err::<llvm::StoreOp>(r#"func.func @store_unsupported_ordering(%val : f32, %ptr : !llvm.ptr) {
  llvm.store %val, %ptr atomic acquire {alignment = 4 : i64} : f32, !llvm.ptr
}"#, r#"unsupported ordering 'acquire'"#);
}

#[test]
fn invalid_10() {
    err::<llvm::StoreOp>(r#"func.func @store_unsupported_type(%val : f80, %ptr : !llvm.ptr) {
  llvm.store %val, %ptr atomic monotonic {alignment = 16 : i64} : f80, !llvm.ptr
}"#, r#"unsupported type 'f80' for atomic access"#);
}

#[test]
fn invalid_11() {
    err::<llvm::StoreOp>(r#"func.func @store_unsupported_type(%val : i1, %ptr : !llvm.ptr) {
  llvm.store %val, %ptr atomic monotonic {alignment = 16 : i64} : i1, !llvm.ptr
}"#, r#"unsupported type 'i1' for atomic access"#);
}

#[test]
fn invalid_12() {
    err::<llvm::StoreOp>(r#"func.func @store_unsupported_type(%val : i48, %ptr : !llvm.ptr) {
  llvm.store %val, %ptr atomic monotonic {alignment = 16 : i64} : i48, !llvm.ptr
}"#, r#"unsupported type 'i48' for atomic access"#);
}

#[test]
fn invalid_13() {
    err::<llvm::StoreOp>(r#"func.func @store_unaligned_atomic(%val : f32, %ptr : !llvm.ptr) {
  llvm.store %val, %ptr atomic monotonic : f32, !llvm.ptr
}"#, r#"expected alignment for atomic access"#);
}

#[test]
fn invalid_14() {
    err::<llvm::ExtractValueOp>(r#"func.func @extractvalue_invalid_type(%a : !llvm.array<4 x vector<8xf32>>) -> !llvm.array<4 x vector<8xf32>> {
  %b = "llvm.extractvalue"(%a) {position = array<i64: 1>}
            : (!llvm.array<4 x vector<8xf32>>) -> !llvm.array<4 x vector<8xf32>>
  return %b : !llvm.array<4 x vector<8xf32>>
}"#, r#"Type mismatch: extracting from '!llvm.array<4 x vector<8xf32>>' should produce 'vector<8xf32>' but this op returns '!llvm.array<4 x vector<8xf32>>'"#);
}

#[test]
fn invalid_15() {
    err::<llvm::FenceOp>(r#"func.func @invalid_ordering_in_fence() {
  llvm.fence syncscope("agent") monotonic
}"#, r#"can be given only acquire, release, acq_rel, and seq_cst orderings"#);
}

#[test]
fn invalid_16() {
    err::<llvm::BitcastOp>(r#"func.func @bitcast(%arg0: vector<2x3xf32>) {
  llvm.bitcast %arg0 : vector<2x3xf32> to vector<2x3xi32>
  return
}"#, r#"operand #0 must be LLVM-compatible non-aggregate type"#);
}

#[test]
fn invalid_17() {
    err::<llvm::GEPOp>(r#"func.func @gep_struct_variable(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32) {
  llvm.getelementptr %arg0[%arg1, %arg1] : (!llvm.ptr, i32, i32) -> !llvm.ptr, !llvm.struct<(i32)>
  return
}"#, r#"expected index 1 indexing a struct to be constant"#);
}

#[test]
fn invalid_18() {
    err::<llvm::GEPOp>(r#"func.func @gep_out_of_bounds(%ptr: !llvm.ptr, %idx: i64) {
  llvm.getelementptr %ptr[%idx, 1, 3] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.struct<(i32, struct<(i32, f32)>)>
  return
}"#, r#"index 2 indexing a struct is out of bounds"#);
}

#[test]
fn invalid_19() {
    err::<llvm::BitcastOp>(r#"func.func @invalid_bitcast_ptr_to_i64(%arg : !llvm.ptr) {
  %1 = llvm.bitcast %arg : !llvm.ptr to i64
}"#, r#"can only cast pointers from and to pointers"#);
}

#[test]
fn invalid_20() {
    err::<llvm::BitcastOp>(r#"func.func @invalid_bitcast_i64_to_ptr() {
  %0 = llvm.mlir.constant(2 : i64) : i64
  %1 = llvm.bitcast %0 : i64 to !llvm.ptr
}"#, r#"can only cast pointers from and to pointers"#);
}

#[test]
fn invalid_21() {
    err::<llvm::BitcastOp>(r#"func.func @invalid_bitcast_vec_to_ptr(%arg : vector<4x!llvm.ptr>) {
  %0 = llvm.bitcast %arg : vector<4x!llvm.ptr> to !llvm.ptr
}"#, r#"cannot cast vector of pointers to pointer"#);
}

#[test]
fn invalid_22() {
    err::<llvm::BitcastOp>(r#"func.func @invalid_bitcast_ptr_to_vec(%arg : !llvm.ptr) {
  %0 = llvm.bitcast %arg : !llvm.ptr to vector<4x!llvm.ptr>
}"#, r#"cannot cast pointer to vector of pointers"#);
}

#[test]
fn invalid_23() {
    err::<llvm::BitcastOp>(r#"func.func @invalid_bitcast_addr_cast(%arg : !llvm.ptr<1>) {
  %0 = llvm.bitcast %arg : !llvm.ptr<1> to !llvm.ptr
}"#, r#"cannot cast pointers of different address spaces, use 'llvm.addrspacecast' instead"#);
}

#[test]
fn invalid_24() {
    err::<llvm::BitcastOp>(r#"func.func @invalid_bitcast_addr_cast_vec(%arg : vector<4x!llvm.ptr<1>>) {
  %0 = llvm.bitcast %arg : vector<4x!llvm.ptr<1>> to vector<4x!llvm.ptr>
}"#, r#"cannot cast pointers of different address spaces, use 'llvm.addrspacecast' instead"#);
}

#[test]
fn invalid_25() {
    err::<llvm::LoadOp>(r#"func.func @invalid_target_ext_load(%arg0 : !llvm.ptr) {
  %0 = llvm.load %arg0 {alignment = 8 : i64} : !llvm.ptr -> !llvm.target<"no_load">
}"#, r#"result #0 must be LLVM type with size, but got '!llvm.target<"no_load">'"#);
}

#[test]
fn invalid_26() {
    err::<llvm::LoadOp>(r#"func.func @invalid_target_ext_atomic(%arg0 : !llvm.ptr) {
  %0 = llvm.load %arg0 atomic monotonic {alignment = 8 : i64} : !llvm.ptr -> !llvm.target<"spirv.Event">
}"#, r#"unsupported type '!llvm.target<"spirv.Event">' for atomic access"#);
}

#[test]
fn invalid_27() {
    err::<llvm::ZExtOp>(r#"func.func @invalid_zext_target_size_equal(%arg: i32)  {
  %0 = llvm.zext %arg : i32 to i32
}"#, r#"integer width of the output type is smaller or equal to the integer width of the input type"#);
}

#[test]
fn invalid_28() {
    err::<llvm::ZExtOp>(r#"func.func @invalid_zext_target_size(%arg: i32)  {
  %0 = llvm.zext %arg : i32 to i16
}"#, r#"integer width of the output type is smaller or equal to the integer width of the input type"#);
}

#[test]
fn invalid_29() {
    err::<llvm::ZExtOp>(r#"func.func @invalid_zext_target_size_vector(%arg: vector<1xi32>)  {
  %0 = llvm.zext %arg : vector<1xi32> to vector<1xi16>
}"#, r#"integer width of the output type is smaller or equal to the integer width of the input type"#);
}

#[test]
fn invalid_30() {
    err::<llvm::ZExtOp>(r#"func.func @invalid_zext_target_shape(%arg: vector<1xi32>)  {
  %0 = llvm.zext %arg : vector<1xi32> to vector<2xi64>
}"#, r#"input and output vectors are of incompatible shape"#);
}

#[test]
fn invalid_31() {
    err::<llvm::ZExtOp>(r#"func.func @invalid_zext_target_type(%arg: i32)  {
  %0 = llvm.zext %arg : i32 to vector<1xi64>
}"#, r#"input type is an integer but output type is a vector"#);
}

#[test]
fn invalid_32() {
    err::<llvm::ZExtOp>(r#"func.func @invalid_zext_target_type_two(%arg: vector<1xi32>)  {
  %0 = llvm.zext %arg : vector<1xi32> to i64
}"#, r#"input type is a vector but output type is an integer"#);
}

#[test]
fn invalid_33() {
    err::<llvm::GEPOp>(r#"llvm.func @foo(%arg: !llvm.ptr) {
  %0 = llvm.getelementptr %arg[0, 4] : (!llvm.ptr) -> !llvm.ptr, !llvm.ptr
  llvm.return
}"#, r#"type '!llvm.ptr' cannot be indexed (index #1)"#);
}

#[test]
fn invalid_34() {
    err::<llvm::GEPOp>(r#"llvm.func @gep_inbounds_flag_usage(%ptr: !llvm.ptr, %idx: i64) {
  llvm.getelementptr inbounds_flag %ptr[%idx, 0, %idx] : (!llvm.ptr, i64, i64) -> !llvm.ptr, !llvm.struct<(array<10 x f32>)>
  llvm.return
}"#, r#"'inbounds_flag' cannot be used directly"#);
}

#[test]
fn invalid_35() {
    err::<llvm::SincosOp>(r#"llvm.func @invalid_sincos_nonhomogeneous_return_type(%f: f32) -> () {
  llvm.intr.sincos(%f) : (f32) -> !llvm.struct<(f32, f64)>
}"#, r#"expected result type to be an homogeneous struct with two elements matching the operand type"#);
}

#[test]
fn invalid_36() {
    err::<llvm::SincosOp>(r#"llvm.func @invalid_sincos_non_struct_return_type(%f: f32) -> () {
  llvm.intr.sincos(%f) : (f32) -> f32
}"#, r#"expected result type to be an homogeneous struct with two elements matching the operand type"#);
}

#[test]
fn invalid_37() {
    err::<llvm::SincosOp>(r#"llvm.func @invalid_sincos_gt_2_element_struct_return_type(%f: f32) -> () {
  llvm.intr.sincos(%f) : (f32) -> !llvm.struct<(f32, f32, f32)>
}"#, r#"expected result type to be an homogeneous struct with two elements matching the operand type"#);
}

#[test]
fn module_level_00() {
    err::<llvm::GlobalCtorsOp>(r#"llvm.func @ctor() {
  llvm.return
}

llvm.mlir.global_ctors ctors = [@ctor], priorities = [], data = [#llvm.zero]"#, r#"ctors, priorities, and data must have the same number of elements"#);
}

#[test]
fn module_level_01() {
    err::<llvm::GlobalDtorsOp>(r#"llvm.func @dtor() {
  llvm.return
}

llvm.mlir.global_dtors dtors = [@dtor], priorities = [0 : i32, 32767 : i32], data = [#llvm.zero]"#, r#"dtors, priorities, and data must have the same number of elements"#);
}

#[test]
fn module_level_02() {
    err::<llvm::GlobalDtorsOp>(r#"llvm.func @dtor() {
  llvm.return
}

llvm.mlir.global_dtors dtors = [@dtor], priorities = [0 : i32], data = [0 : i32]

////////////////////////////////////////////////////////////////////////////////

// Check that parser errors are properly produced and do not crash the compiler."#, r#"data element must be symbol or #llvm.zero"#);
}

#[test]
fn module_level_03() {
    err::<llvm::ModuleFlagsOp>(r#"module {
  llvm.module_flags [#rocdl.buffer_oob_mode_flag<any>,
                     #llvm.mlir.module_flag<max, "amdgpu.buffer.oob.mode",
                                            #rocdl.buffer_oob_mode<strict>>]
}"#, r#"expected module flag key 'amdgpu.buffer.oob.mode' to be unique for non-require flags"#);
}

#[test]
fn module_level_04() {
    err::<llvm::IFuncOp>(r#"llvm.func external @resolve_foo() -> !llvm.ptr
llvm.mlir.ifunc common @foo : !llvm.func<void (ptr, i32)>, !llvm.ptr @resolve_foo {dso_local}"#, r#"'common' linkage not supported in ifuncs"#);
}
