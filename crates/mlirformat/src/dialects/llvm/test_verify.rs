//! llvm 方言的 op 约束（类型约束与 `LLVMDialect.cpp` 手写校验，`traits(..)` 里，宏生成 `IRVerify`）：
//! 用例与报错文字取自上游 `Dialect/LLVMIR/invalid.mlir`（报错去掉 `'op' op ` 前缀，按包含比对）
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{builtin, dlti, func, llvm, rocdl};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(llvm::LlvmDialect::all());
    d.add(rocdl::RocdlDialect::all());
    d.add(dlti::DltiDialect::all());
    d
}

/// 读入 `src`，对其中全部 `T`（按顶层 op 次序先序）跑校验，返回第一个错
fn verify<T: Op + IRVerify>(src: &str) -> Result<(), String> {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare(&mut ctx);
    let mut cfg = d.parse((&crate::test_exec(), &ctx), src).unwrap_or_else(|e| panic!("parse: {e}"));
    let ssa = StaticSingleAssignment::new(&mut cfg);
    // 顶层可能有多个 op（声明在前、被测 op 在后）：同 mlir-opt 校验全部 `T`，报第一个错
    let ids: Vec<_> = ssa.block(ssa.cfg().top()).ops().flat_map(|t| ssa.op(t).preorder()).filter(|o| ssa.op(*o).is::<T>()).collect();
    assert!(!ids.is_empty(), "找到 op");
    ids.into_iter().try_for_each(|id| ssa.op(id).get::<T>().expect("是 T").ir_verify(&ctx, &ssa, id).map_err(|m| m.line(<T as Op>::NAME)))
}

fn err<T: Op + IRVerify>(src: &str, want: &str) {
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

#[test]
fn handwritten_00() {
    err::<llvm::ConstantOp>(r#"func.func @constant_wrong_type_string() {
  llvm.mlir.constant("foo") : !llvm.ptr
}"#, r#"expected array type of 3 i8 elements for the string constant"#);
}

#[test]
fn handwritten_01() {
    err::<llvm::ConstantOp>(r#"llvm.func @array_attribute_one_element() -> !llvm.struct<(f64, f64)> {
  %0 = llvm.mlir.constant([1.0 : f64]) : !llvm.struct<(f64, f64)>
  llvm.return %0 : !llvm.struct<(f64, f64)>
}"#, r#"expected array attribute of size 2"#);
}

#[test]
fn handwritten_02() {
    err::<llvm::ConstantOp>(r#"llvm.func @array_attribute_two_different_types() -> !llvm.struct<(f64, f64)> {
  %0 = llvm.mlir.constant([1.0 : f64, 1.0 : f32]) : !llvm.struct<(f64, f64)>
  llvm.return %0 : !llvm.struct<(f64, f64)>
}"#, r#"struct element at index 1 is of wrong type"#);
}

#[test]
fn handwritten_03() {
    err::<llvm::ConstantOp>(r#"llvm.func @struct_wrong_attribute_type() -> !llvm.struct<(f64, f64)> {
  %0 = llvm.mlir.constant(1.0 : f64) : !llvm.struct<(f64, f64)>
  llvm.return %0 : !llvm.struct<(f64, f64)>
}"#, r#"expected array attribute for struct type"#);
}

#[test]
fn handwritten_04() {
    err::<llvm::ConstantOp>(r#"llvm.func @struct_one_element() -> !llvm.struct<(f64)> {
  %0 = llvm.mlir.constant([1.0 : f64, 1.0 : f64]) : !llvm.struct<(f64)>
  llvm.return %0 : !llvm.struct<(f64)>
}"#, r#"expected array attribute of size 1"#);
}

#[test]
fn handwritten_05() {
    err::<llvm::ConstantOp>(r#"llvm.func @struct_two_different_elements() -> !llvm.struct<(f64, f32)> {
  %0 = llvm.mlir.constant([1.0 : f64, 1.0 : f64]) : !llvm.struct<(f64, f32)>
  llvm.return %0 : !llvm.struct<(f64, f32)>
}"#, r#"struct element at index 1 is of wrong type"#);
}

#[test]
fn handwritten_06() {
    err::<llvm::ConstantOp>(r#"llvm.func @struct_wrong_element_types() -> !llvm.struct<(!llvm.array<2 x f64>, !llvm.array<2 x f64>)> {
  %0 = llvm.mlir.constant([dense<[1.0, 1.0]> : tensor<2xf64>, dense<[1.0, 1.0]> : tensor<2xf64>]) : !llvm.struct<(!llvm.array<2 x f64>, !llvm.array<2 x f64>)>
  llvm.return %0 : !llvm.struct<(!llvm.array<2 x f64>, !llvm.array<2 x f64>)>
}"#, r#"expected struct element types to be floating point type or integer type"#);
}

#[test]
fn handwritten_07() {
    err::<llvm::ConstantOp>(r#"llvm.func @int_attr_requires_int_type() -> f32 {
  %0 = llvm.mlir.constant(1 : index) : f32
  llvm.return %0 : f32
}"#, r#"expected integer type"#);
}

#[test]
fn handwritten_08() {
    err::<llvm::ConstantOp>(r#"llvm.func @incompatible_integer_type_for_float_attr() -> i32 {
  %cst = llvm.mlir.constant(1.0 : f16) : i32
  llvm.return %cst : i32
}"#, r#"expected integer type of width 16"#);
}

#[test]
fn handwritten_09() {
    err::<llvm::ConstantOp>(r#"llvm.func @vector_incompatible_integer_type_for_float_attr() -> vector<2xi8> {
  %cst = llvm.mlir.constant(dense<[1.0, 2.0]> : vector<2xf16>) : vector<2xi8>
  llvm.return %cst : vector<2xi8>
}"#, r#"expected integer type of width 16"#);
}

#[test]
fn handwritten_10() {
    err::<llvm::ConstantOp>(r#"llvm.func @array_attr_with_invalid_type() -> i32 {
  %0 = llvm.mlir.constant([1 : i32]) : i32
  llvm.return %0 : i32
}"#, r#"expected array or struct type for array attribute"#);
}

#[test]
fn handwritten_11() {
    err::<llvm::ConstantOp>(r#"llvm.func @invalid_struct_element_type() -> !llvm.struct<(f64, array<2 x i32>)> {
  %0 = llvm.mlir.constant([1.0 : f64, dense<[1, 2]> : tensor<2xi32>]) : !llvm.struct<(f64, array<2 x i32>)>
  llvm.return %0 : !llvm.struct<(f64, array<2 x i32>)>
}"#, r#"expected struct element types to be floating point type or integer type"#);
}

#[test]
fn handwritten_12() {
    err::<llvm::ConstantOp>(r#"llvm.func @wrong_struct_element_attr_type() -> !llvm.struct<(f64, f64)> {
  %0 = llvm.mlir.constant([dense<[1, 2]> : tensor<2xi32>, 2.0 : f64]) : !llvm.struct<(f64, f64)>
  llvm.return %0 : !llvm.struct<(f64, f64)>
}"#, r#"expected element of array attribute to be floating point or integer"#);
}

#[test]
fn handwritten_13() {
    err::<llvm::ConstantOp>(r#"llvm.func @struct_wrong_attribute_element_type() -> !llvm.struct<(f64, f64)> {
  %0 = llvm.mlir.constant([1.0 : f32, 1.0 : f32]) : !llvm.struct<(f64, f64)>
  llvm.return %0 : !llvm.struct<(f64, f64)>
}"#, r#"struct element at index 0 is of wrong type"#);
}

#[test]
fn handwritten_14() {
    err::<llvm::LandingpadOp>(r#"llvm.func @foo(i32) -> i32
llvm.func @__gxx_personality_v0(...) -> i32

llvm.func @bad_landingpad(%arg0: !llvm.ptr) -> i32 attributes { personality = @__gxx_personality_v0} {
  %0 = llvm.mlir.constant(3 : i32) : i32
  %1 = llvm.mlir.constant(2 : i32) : i32
  %2 = llvm.invoke @foo(%1) to ^bb1 unwind ^bb2 : (i32) -> i32
^bb1:  // pred: ^bb0
  llvm.return %1 : i32
^bb2:  // pred: ^bb0
  %3 = llvm.landingpad cleanup (catch %1 : i32) (catch %arg0 : !llvm.ptr) : !llvm.struct<(ptr, i32)>
  llvm.return %0 : i32
}"#, r#"clause #0 is not a known constant - null, addressof, bitcast"#);
}

#[test]
fn handwritten_15() {
    err::<llvm::LandingpadOp>(r#"llvm.func @foo(i32) -> i32
llvm.func @__gxx_personality_v0(...) -> i32

llvm.func @caller(%arg0: i32) -> i32 attributes { personality = @__gxx_personality_v0} {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.alloca %0 x !llvm.ptr : (i32) -> !llvm.ptr
  %2 = llvm.bitcast %1 : !llvm.ptr to !llvm.ptr
  %3 = llvm.invoke @foo(%0) to ^bb1 unwind ^bb2 : (i32) -> i32
^bb1: // pred: ^bb0
  llvm.return %0 : i32
^bb2: // pred: ^bb0
  %5 = llvm.landingpad (catch %2 : !llvm.ptr) : !llvm.struct<(ptr, i32)>
  llvm.return %0 : i32
}"#, r#"constant clauses expected"#);
}

#[test]
fn handwritten_16() {
    err::<llvm::LandingpadOp>(r#"llvm.func @foo(i32) -> i32
llvm.func @__gxx_personality_v0(...) -> i32

llvm.func @caller(%arg0: i32) -> i32 attributes { personality = @__gxx_personality_v0} {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.invoke @foo(%0) to ^bb1 unwind ^bb2 : (i32) -> i32
^bb1: // pred: ^bb0
  llvm.return %0 : i32
^bb2: // pred: ^bb0
  %2 = llvm.landingpad : !llvm.struct<(ptr, i32)>
  llvm.return %0 : i32
}"#, r#"landingpad instruction expects at least one clause or cleanup attribute"#);
}

#[test]
fn handwritten_17() {
    err::<llvm::LLVMFuncOp>(r#"llvm.func @foo(i32) -> i32
llvm.func @__gxx_personality_v0(...) -> i32

llvm.func @caller(%arg0: i32) -> i32 attributes { personality = @__gxx_personality_v0 } {
  %0 = llvm.invoke @foo(%arg0) to ^bb1 unwind ^bb2 : (i32) -> i32
^bb1:
  %1 = llvm.invoke @foo(%0) to ^bb3 unwind ^bb4 : (i32) -> i32
^bb2:
  %2 = llvm.landingpad cleanup : !llvm.struct<(ptr, i32)>
  llvm.resume %0 : i32
^bb3:
  llvm.return %1 : i32
^bb4:
  %3 = llvm.landingpad cleanup : !llvm.struct<(ptr, i32)>
  llvm.resume %3 : !llvm.struct<(ptr, i32)>
}"#, r#"'llvm.resume' should have a consistent input type inside a function"#);
}

#[test]
fn handwritten_18() {
    err::<llvm::LLVMFuncOp>(r#"llvm.func @foo(i32) -> i32
llvm.func @__gxx_personality_v0(...) -> i32

llvm.func @caller(%arg0: i32) -> i32 attributes { personality = @__gxx_personality_v0 } {
  %0 = llvm.invoke @foo(%arg0) to ^bb1 unwind ^bb2 : (i32) -> i32
^bb1:
  %1 = llvm.invoke @foo(%0) to ^bb3 unwind ^bb4 : (i32) -> i32
^bb2:
  %2 = llvm.landingpad cleanup : !llvm.struct<(ptr, i32)>
  llvm.resume %2 : !llvm.struct<(ptr, i32)>
^bb3:
  llvm.return %1 : i32
^bb4:
  %3 = llvm.landingpad cleanup : i32
  llvm.resume %3 : i32
}"#, r#"'llvm.landingpad' should have a consistent result type inside a function"#);
}

#[test]
fn handwritten_19() {
    err::<llvm::LandingpadOp>(r#"llvm.func @foo(i32) -> i32

llvm.func @caller(%arg0: i32) -> i32 {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.invoke @foo(%0) to ^bb1 unwind ^bb2 : (i32) -> i32
^bb1: // pred: ^bb0
  llvm.return %0 : i32
^bb2: // pred: ^bb0
  %2 = llvm.landingpad cleanup : !llvm.struct<(ptr, i32)>
  llvm.resume %2 : !llvm.struct<(ptr, i32)>
}"#, r#"llvm.landingpad needs to be in a function with a personality"#);
}

#[test]
fn handwritten_20() {
    err::<llvm::ConstantOp>(r#"func.func @invalid_target_ext_constant() {
  %0 = llvm.mlir.constant(0 : index) : !llvm.target<"spirv.Event">
  llvm.return
}"#, r#"does not support target extension type."#);
}

#[test]
fn handwritten_21() {
    err::<llvm::LLVMFuncOp>(r#"llvm.func @alwaysinline_noinline() attributes { always_inline, no_inline } {
  llvm.return
}"#, r#"no_inline and always_inline attributes are incompatible"#);
}

#[test]
fn handwritten_22() {
    err::<llvm::LLVMFuncOp>(r#"llvm.func @optnone_requires_noinline() attributes { optimize_none } {
  llvm.return
}"#, r#"with optimize_none must also be no_inline"#);
}

#[test]
fn handwritten_late_00() {
    err::<llvm::ZeroOp>(r#"func.func @invalid_target_ext_constant_unsupported() {
  %0 = llvm.mlir.zero : !llvm.target<"invalid_constant">
  llvm.return
}"#, r#"target extension type does not support zero-initializer"#);
}

#[test]
fn handwritten_late_01() {
    err::<llvm::BlockAddressOp>(r#"llvm.func @t1() -> !llvm.ptr {
  %0 = llvm.blockaddress <function = @t1, tag = <id = 1>> : !llvm.ptr
  llvm.br ^bb1
^bb1:
  llvm.return %0 : !llvm.ptr
}"#, r#"expects an existing block label target in the referenced function"#);
}

#[test]
fn handwritten_late_02() {
    err::<llvm::BlockAddressOp>(r#"module {
  %0 = llvm.blockaddress <function = @missing_func, tag = <id = 1>> : !llvm.ptr
}"#, r#"expects an existing block label target in the referenced function"#);
}

#[test]
fn handwritten_late_03() {
    err::<llvm::PtrToAddrOp>(r#"llvm.func @too_narrow_ptr_to_addr(%arg0 : !llvm.ptr) -> () {
  %0 = llvm.ptrtoaddr %arg0 : !llvm.ptr to i32
}"#, r#"bit-width of integer result type 'i32' must match the pointer bitwidth (64) specified in the datalayout"#);
}

#[test]
fn handwritten_late_04() {
    err::<llvm::PtrToAddrOp>(r#"module attributes { dlti.dl_spec = #dlti.dl_spec<
  #dlti.dl_entry<!llvm.ptr, dense<[32, 32, 64]> : vector<3xi64>>
>} {
  llvm.func @too_narrow_ptr_to_addr(%arg0 : !llvm.ptr) -> () {
    %0 = llvm.ptrtoaddr %arg0 : !llvm.ptr to i64
  }
}"#, r#"bit-width of integer result type 'i64' must match the pointer bitwidth (32) specified in the datalayout"#);
}
