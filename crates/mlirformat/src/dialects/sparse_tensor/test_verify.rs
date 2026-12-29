//! sparse_tensor 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：用例由上游 `Dialect/SparseTensor/invalid.mlir` 逐段改写
//! （迭代空间一族 op 未搬入，解析期报错的不在此）
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{arith, builtin, func, linalg, memref, sparse_tensor, tensor};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(arith::ArithDialect::all());
    d.add(tensor::TensorDialect::all());
    d.add(memref::MemrefDialect::all());
    d.add(linalg::LinalgDialect::all());
    d.add(sparse_tensor::SparseTensorDialect::all());
    d
}

/// 读入 `src`，对第一个 `T` 跑校验
fn verify<T: Op + IRVerify>(src: &str) -> Result<(), String> {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare_traits(&mut ctx);
    let mut cfg = d.parse(&ctx, src, &crate::test_exec()).unwrap_or_else(|e| panic!("parse: {e}"));
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let id = ssa.block(ssa.cfg().top()).ops().flat_map(|top| ssa.op(top).preorder().collect::<Vec<_>>()).find(|o| ssa.op(*o).is::<T>()).expect("找到 op");
    ssa.op(id).get::<T>().expect("是 T").ir_verify(&ctx, &ssa, id).map_err(|m| m.line(<T as Op>::NAME))
}

fn err<T: Op + IRVerify>(src: &str, want: &str) {
    match verify::<T>(src) {
        Err(m) => assert!(m.contains(want), "报错 {m:?} 不含 {want:?}"),
        Ok(()) => panic!("应报错：{want}"),
    }
}

#[test]
fn upstream_invalid() {
    err::<sparse_tensor::NewOp>(r#"func.func @invalid_new_dense(%arg0: !llvm.ptr) -> tensor<32xf32> {
%0 = sparse_tensor.new %arg0 : !llvm.ptr to tensor<32xf32>
return %0 : tensor<32xf32>
}"#, "result #0 must be sparse tensor of any non-token type values, but got 'tensor<32xf32>'");
    err::<sparse_tensor::AssembleOp>(r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed), posWidth=32, crdWidth=32}>
func.func @non_static_pack_ret(%values: tensor<6xf64>, %pos: tensor<2xi32>, %coordinates: tensor<6x1xi32>)
-> tensor<?xf64, #SparseVector> {
%0 = sparse_tensor.assemble (%pos, %coordinates), %values
: (tensor<2xi32>, tensor<6x1xi32>), tensor<6xf64> to tensor<?xf64, #SparseVector>
return %0 : tensor<?xf64, #SparseVector>
}"#, "the sparse-tensor must have static shape");
    err::<sparse_tensor::AssembleOp>(r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed), posWidth=32, crdWidth=32}>
func.func @invalid_pack_type(%values: tensor<6xf64>, %pos: tensor<2xi32>, %coordinates: tensor<6x1xi32>)
-> tensor<100xf32, #SparseVector> {
%0 = sparse_tensor.assemble (%pos, %coordinates), %values
: (tensor<2xi32>, tensor<6x1xi32>), tensor<6xf64> to tensor<100xf32, #SparseVector>
return %0 : tensor<100xf32, #SparseVector>
}"#, "input/output element-types don't match");
    err::<sparse_tensor::AssembleOp>(r#"#SparseVector = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton), posWidth=32, crdWidth=32}>
func.func @invalid_pack_type(%values: tensor<6xf64>, %pos: tensor<2xi32>, %coordinates: tensor<6x3xi32>)
-> tensor<100x2xf64, #SparseVector> {
%0 = sparse_tensor.assemble (%pos, %coordinates), %values
: (tensor<2xi32>, tensor<6x3xi32>), tensor<6xf64> to tensor<100x2xf64, #SparseVector>
return %0 : tensor<100x2xf64, #SparseVector>
}"#, "input/output trailing COO level-ranks don't match");
    err::<sparse_tensor::AssembleOp>(r#"#CSR = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : dense, d1 : compressed), posWidth=32, crdWidth=32}>
func.func @invalid_pack_mis_position(%values: tensor<6xf64>, %coordinates: tensor<6xi32>)
-> tensor<2x100xf64, #CSR> {
%0 = sparse_tensor.assemble (%coordinates), %values
: (tensor<6xi32>), tensor<6xf64> to tensor<2x100xf64, #CSR>
return %0 : tensor<2x100xf64, #CSR>
}"#, "inconsistent number of fields between input/output");
    err::<sparse_tensor::DisassembleOp>(r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed), posWidth=32, crdWidth=32}>
func.func @invalid_unpack_type(%sp: tensor<100xf32, #SparseVector>, %values: tensor<6xf64>, %pos: tensor<2xi32>, %coordinates: tensor<6x1xi32>) {
%rp, %rc, %rv, %pl, %cl, %vl = sparse_tensor.disassemble %sp : tensor<100xf32, #SparseVector>
out_lvls(%pos, %coordinates : tensor<2xi32>, tensor<6x1xi32>)
out_vals(%values : tensor<6xf64>)
-> (tensor<2xi32>, tensor<6x1xi32>), tensor<6xf64>, (index, index), index
return
}"#, "input/output element-types don't match");
    err::<sparse_tensor::DisassembleOp>(r#"#SparseVector = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton), posWidth=32, crdWidth=32}>
func.func @invalid_unpack_type(%sp: tensor<100x2xf64, #SparseVector>, %values: tensor<6xf64>, %pos: tensor<2xi32>, %coordinates: tensor<6x3xi32>) {
%rp, %rc, %rv, %pl, %cl, %vl = sparse_tensor.disassemble %sp : tensor<100x2xf64, #SparseVector>
out_lvls(%pos, %coordinates : tensor<2xi32>, tensor<6x3xi32> )
out_vals(%values : tensor<6xf64>)
-> (tensor<2xi32>, tensor<6x3xi32>), tensor<6xf64>, (index, index), index
return
}"#, "input/output trailing COO level-ranks don't match");
    err::<sparse_tensor::DisassembleOp>(r#"#CSR = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : dense, d1 : compressed), posWidth=32, crdWidth=32}>
func.func @invalid_unpack_mis_position(%sp: tensor<2x100xf64, #CSR>, %values: tensor<6xf64>, %coordinates: tensor<6xi32>) {
%rc, %rv, %cl, %vl = sparse_tensor.disassemble %sp : tensor<2x100xf64, #CSR>
out_lvls(%coordinates : tensor<6xi32>)
out_vals(%values : tensor<6xf64>)
-> (tensor<6xi32>), tensor<6xf64>, (index), index
return
}"#, "inconsistent number of fields between input/output");
    err::<sparse_tensor::ToPositionsOp>(r#"func.func @invalid_positions_dense(%arg0: tensor<128xf64>) -> memref<?xindex> {
%0 = sparse_tensor.positions %arg0 { level = 0 : index } : tensor<128xf64> to memref<?xindex>
return %0 : memref<?xindex>
}"#, "operand #0 must be sparse tensor of any non-token type values, but got 'tensor<128xf64>'");
    err::<sparse_tensor::ToPositionsOp>(r#"func.func @invalid_positions_unranked(%arg0: tensor<*xf64>) -> memref<?xindex> {
%0 = "sparse_tensor.positions"(%arg0) { level = 0 : index } : (tensor<*xf64>) -> (memref<?xindex>)
return %0 : memref<?xindex>
}"#, "operand #0 must be sparse tensor of any non-token type values, but got 'tensor<*xf64>'");
    err::<sparse_tensor::ToPositionsOp>(r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed), posWidth=32}>
func.func @mismatch_positions_types(%arg0: tensor<128xf64, #SparseVector>) -> memref<?xindex> {
%0 = sparse_tensor.positions %arg0 { level = 0 : index } : tensor<128xf64, #SparseVector> to memref<?xindex>
return %0 : memref<?xindex>
}"#, "unexpected type for positions");
    err::<sparse_tensor::ToPositionsOp>(r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>
func.func @positions_oob(%arg0: tensor<128xf64, #SparseVector>) -> memref<?xindex> {
%0 = sparse_tensor.positions %arg0 { level = 1 : index } : tensor<128xf64, #SparseVector> to memref<?xindex>
return %0 : memref<?xindex>
}"#, "requested level is out of bounds");
    err::<sparse_tensor::ToCoordinatesOp>(r#"func.func @invalid_indices_dense(%arg0: tensor<10x10xi32>) -> memref<?xindex> {
%0 = sparse_tensor.coordinates %arg0 { level = 1 : index } : tensor<10x10xi32> to memref<?xindex>
return %0 : memref<?xindex>
}"#, "operand #0 must be sparse tensor of any non-token type values, but got 'tensor<10x10xi32>'");
    err::<sparse_tensor::ToCoordinatesOp>(r#"func.func @invalid_indices_unranked(%arg0: tensor<*xf64>) -> memref<?xindex> {
%0 = "sparse_tensor.coordinates"(%arg0) { level = 0 : index } : (tensor<*xf64>) -> (memref<?xindex>)
return %0 : memref<?xindex>
}"#, "operand #0 must be sparse tensor of any non-token type values, but got 'tensor<*xf64>'");
    err::<sparse_tensor::ToCoordinatesOp>(r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>
func.func @mismatch_indices_types(%arg0: tensor<?xf64, #SparseVector>) -> memref<?xi32> {
%0 = sparse_tensor.coordinates %arg0 { level = 0 : index } : tensor<?xf64, #SparseVector> to memref<?xi32>
return %0 : memref<?xi32>
}"#, "unexpected type for coordinates");
    err::<sparse_tensor::ToCoordinatesOp>(r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>
func.func @indices_oob(%arg0: tensor<128xf64, #SparseVector>) -> memref<?xindex> {
%0 = sparse_tensor.coordinates %arg0 { level = 1 : index } : tensor<128xf64, #SparseVector> to memref<?xindex>
return %0 : memref<?xindex>
}"#, "requested level is out of bounds");
    err::<sparse_tensor::ToValuesOp>(r#"func.func @invalid_values_dense(%arg0: tensor<1024xf32>) -> memref<?xf32> {
%0 = sparse_tensor.values %arg0 : tensor<1024xf32> to memref<?xf32>
return %0 : memref<?xf32>
}"#, "operand #0 must be sparse tensor of any non-token type values, but got 'tensor<1024xf32>'");
    err::<sparse_tensor::ToCoordinatesBufferOp>(r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>
func.func @indices_buffer_noncoo(%arg0: tensor<128xf64, #SparseVector>) -> memref<?xindex> {
%0 = sparse_tensor.coordinates_buffer %arg0 : tensor<128xf64, #SparseVector> to memref<?xindex>
return %0 : memref<?xindex>
}"#, "expected sparse tensor with a COO region");
    err::<sparse_tensor::ToCoordinatesBufferOp>(r#"func.func @indices_buffer_dense(%arg0: tensor<1024xf32>) -> memref<?xindex> {
%0 = sparse_tensor.coordinates_buffer %arg0 : tensor<1024xf32> to memref<?xindex>
return %0 : memref<?xindex>
}"#, "must be sparse tensor of any non-token type values");
    err::<sparse_tensor::ToValuesOp>(r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>
func.func @mismatch_values_types(%arg0: tensor<?xf64, #SparseVector>) -> memref<?xf32> {
%0 = sparse_tensor.values %arg0 : tensor<?xf64, #SparseVector> to memref<?xf32>
return %0 : memref<?xf32>
}"#, "unexpected mismatch in element types");
    err::<sparse_tensor::ToSliceOffsetOp>(r#"#CSR_SLICE = #sparse_tensor.encoding<{
map = (d0 : #sparse_tensor<slice(1, 4, 1)>, d1 : #sparse_tensor<slice(1, 4, 2)>) -> (d0 : dense, d1 : compressed)
}>
func.func @sparse_slice_offset(%arg0: tensor<2x8xf64, #CSR_SLICE>) -> index {
%0 = sparse_tensor.slice.offset %arg0 at 2 : tensor<2x8xf64, #CSR_SLICE>
return %0 : index
}"#, "requested dimension out of bound");
    err::<sparse_tensor::ToSliceStrideOp>(r#"#CSR_SLICE = #sparse_tensor.encoding<{
map = (d0 : #sparse_tensor<slice(1, 4, 1)>, d1 : #sparse_tensor<slice(1, 4, 2)>) -> (d0 : dense, d1 : compressed)
}>
func.func @sparse_slice_stride(%arg0: tensor<2x8xf64, #CSR_SLICE>) -> index {
%0 = sparse_tensor.slice.stride %arg0 at 2 : tensor<2x8xf64, #CSR_SLICE>
return %0 : index
}"#, "requested dimension out of bound");
    err::<sparse_tensor::GetStorageSpecifierOp>(r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>
func.func @sparse_get_md(%arg0: !sparse_tensor.storage_specifier<#SparseVector>) -> index {
%0 = sparse_tensor.storage_specifier.get %arg0 val_mem_sz at 0
: !sparse_tensor.storage_specifier<#SparseVector>
return %0 : index
}"#, "redundant level argument for querying value memory size");
    err::<sparse_tensor::GetStorageSpecifierOp>(r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>
func.func @sparse_get_md(%arg0: !sparse_tensor.storage_specifier<#SparseVector>) -> index {
%0 = sparse_tensor.storage_specifier.get %arg0 dim_offset at 0
: !sparse_tensor.storage_specifier<#SparseVector>
return %0 : index
}"#, "requested slice data on non-slice tensor");
    err::<sparse_tensor::GetStorageSpecifierOp>(r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>
func.func @sparse_get_md(%arg0: !sparse_tensor.storage_specifier<#SparseVector>) -> index {
%0 = sparse_tensor.storage_specifier.get %arg0 crd_mem_sz
: !sparse_tensor.storage_specifier<#SparseVector>
return %0 : index
}"#, "missing level argument");
    err::<sparse_tensor::GetStorageSpecifierOp>(r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>
func.func @sparse_get_md(%arg0: !sparse_tensor.storage_specifier<#SparseVector>) -> index {
%0 = sparse_tensor.storage_specifier.get %arg0 lvl_sz at 1
: !sparse_tensor.storage_specifier<#SparseVector>
return %0 : index
}"#, "requested level is out of bounds");
    err::<sparse_tensor::GetStorageSpecifierOp>(r#"#COO = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton)}>
func.func @sparse_get_md(%arg0: !sparse_tensor.storage_specifier<#COO>) -> index {
%0 = sparse_tensor.storage_specifier.get %arg0 pos_mem_sz at 1
: !sparse_tensor.storage_specifier<#COO>
return %0 : index
}"#, "requested position memory size on a singleton level");
    err::<sparse_tensor::LoadOp>(r#"func.func @sparse_unannotated_load(%arg0: tensor<16x32xf64>) -> tensor<16x32xf64> {
%0 = sparse_tensor.load %arg0 : tensor<16x32xf64>
return %0 : tensor<16x32xf64>
}"#, "operand #0 must be sparse tensor of any non-token type values, but got 'tensor<16x32xf64>'");
    err::<sparse_tensor::PushBackOp>(r#"func.func @sparse_push_back(%arg0: index, %arg1: memref<?xf64>, %arg2: f32) -> (memref<?xf64>, index) {
%0:2 = sparse_tensor.push_back %arg0, %arg1, %arg2 : index, memref<?xf64>, f32
return %0#0, %0#1 : memref<?xf64>, index
}"#, "failed to verify that value type matches element type of inBuffer");
    err::<sparse_tensor::PushBackOp>(r#"func.func @sparse_push_back_n(%arg0: index, %arg1: memref<?xf32>, %arg2: f32) -> (memref<?xf32>, index) {
%c0 = arith.constant 0: index
%0:2 = sparse_tensor.push_back %arg0, %arg1, %arg2, %c0 : index, memref<?xf32>, f32, index
return %0#0, %0#1 : memref<?xf32>, index
}"#, "n must be not less than 1");
    err::<sparse_tensor::PushBackOp>(r#"func.func @sparse_push_back_non_strided(%arg0: index, %arg1: memref<?xf64, affine_map<(d0) -> (d0 mod 2)>>, %arg2: f64) {
%0:2 = sparse_tensor.push_back %arg0, %arg1, %arg2 : index, memref<?xf64, affine_map<(d0) -> (d0 mod 2)>>, f64
return
}"#, "operand #1 must be 1D strided memref of any non-token type values, but got 'memref<?xf64, affine_map<(d0) -> (d0 mod 2)>>");
    err::<sparse_tensor::ExpandOp>(r#"func.func @sparse_unannotated_expansion(%arg0: tensor<128xf64>) {
%values, %filled, %added, %count = sparse_tensor.expand %arg0
: tensor<128xf64> to memref<?xf64>, memref<?xi1>, memref<?xindex>
return
}"#, "operand #0 must be sparse tensor of any non-token type values, but got 'tensor<128xf64>'");
    err::<sparse_tensor::CompressOp>(r#"func.func @sparse_unannotated_compression(%arg0: memref<?xf64>,
%arg1: memref<?xi1>,
%arg2: memref<?xindex>,
%arg3: index,
%arg4: tensor<8x8xf64>,
%arg5: index) {
sparse_tensor.compress %arg0, %arg1, %arg2, %arg3 into %arg4[%arg5]
: memref<?xf64>, memref<?xi1>, memref<?xindex>, tensor<8x8xf64>
return
}"#, "operand #4 must be sparse tensor of any non-token type values, but got 'tensor<8x8xf64>'");
    err::<sparse_tensor::CompressOp>(r#"#CSR = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : dense, d1 : compressed)}>
func.func @sparse_wrong_arity_compression(%arg0: memref<?xf64>,
%arg1: memref<?xi1>,
%arg2: memref<?xindex>,
%arg3: index,
%arg4: tensor<8x8xf64, #CSR>,
%arg5: index) {
sparse_tensor.compress %arg0, %arg1, %arg2, %arg3 into %arg4[%arg5,%arg5]
: memref<?xf64>, memref<?xi1>, memref<?xindex>, tensor<8x8xf64, #CSR>
return
}"#, "incorrect number of coordinates");
    err::<sparse_tensor::ConvertOp>(r#"#DCSR = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>
func.func @sparse_convert_rank_mismatch(%arg0: tensor<10x10xf64, #DCSR>) -> tensor<?xf64> {
%0 = sparse_tensor.convert %arg0 : tensor<10x10xf64, #DCSR> to tensor<?xf64>
return %0 : tensor<?xf64>
}"#, "unexpected conversion mismatch in rank");
    err::<sparse_tensor::ConvertOp>(r#"#CSR = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : dense, d1 : compressed)}>
func.func @sparse_convert_dim_mismatch(%arg0: tensor<10x?xf32>) -> tensor<10x10xf32, #CSR> {
%0 = sparse_tensor.convert %arg0 : tensor<10x?xf32> to tensor<10x10xf32, #CSR>
return %0 : tensor<10x10xf32, #CSR>
}"#, "unexpected conversion mismatch in dimension 1");
    err::<sparse_tensor::OutOp>(r#"func.func @invalid_out_dense(%arg0: tensor<10xf64>, %arg1: !llvm.ptr) {
sparse_tensor.out %arg0, %arg1 : tensor<10xf64>, !llvm.ptr
return
}"#, "operand #0 must be sparse tensor of any non-token type values, but got 'tensor<10xf64>'");
    err::<sparse_tensor::ConvertOp>(r#"#CSR = #sparse_tensor.encoding<{
map = (d0 : #sparse_tensor<slice(1, 4, 1)>, d1 : #sparse_tensor<slice(1, 4, 2)>) -> (d0 : dense, d1 : compressed)
}>
func.func @sparse_convert_to_slice(%arg0: tensor<10x?xf32>) -> tensor<10x10xf32, #CSR> {
%0 = sparse_tensor.convert %arg0 : tensor<10x?xf32> to tensor<10x10xf32, #CSR>
return %0 : tensor<10x10xf32, #CSR>
}"#, "cannot convert to a sparse tensor slice");
    err::<sparse_tensor::BinaryOp>(r#"func.func @invalid_binary_num_args_mismatch_overlap(%arg0: f64, %arg1: f64) -> f64 {
%r = sparse_tensor.binary %arg0, %arg1 : f64, f64 to f64
overlap={
^bb0(%x: f64):
sparse_tensor.yield %x : f64
}
left={}
right={}
return %r : f64
}"#, "overlap region must have exactly 2 arguments");
    err::<sparse_tensor::BinaryOp>(r#"func.func @invalid_binary_num_args_mismatch_right(%arg0: f64, %arg1: f64) -> f64 {
%r = sparse_tensor.binary %arg0, %arg1 : f64, f64 to f64
overlap={}
left={}
right={
^bb0(%x: f64, %y: f64):
sparse_tensor.yield %y : f64
}
return %r : f64
}"#, "right region must have exactly 1 arguments");
    err::<sparse_tensor::BinaryOp>(r#"func.func @invalid_binary_argtype_mismatch(%arg0: f64, %arg1: f64) -> f64 {
%r = sparse_tensor.binary %arg0, %arg1 : f64, f64 to f64
overlap={
^bb0(%x: f64, %y: f32):
sparse_tensor.yield %x : f64
}
left=identity
right=identity
return %r : f64
}"#, "overlap region argument 2 type mismatch");
    err::<sparse_tensor::BinaryOp>(r#"func.func @invalid_binary_wrong_return_type(%arg0: f64, %arg1: f64) -> f64 {
%0 = sparse_tensor.binary %arg0, %arg1 : f64, f64 to f64
overlap={}
left={
^bb0(%x: f64):
%1 = arith.constant 0.0 : f32
sparse_tensor.yield %1 : f32
}
right=identity
return %0 : f64
}"#, "left region yield type mismatch");
    err::<sparse_tensor::BinaryOp>(r#"func.func @invalid_binary_wrong_identity_type(%arg0: i64, %arg1: f64) -> f64 {
%0 = sparse_tensor.binary %arg0, %arg1 : i64, f64 to f64
overlap={}
left=identity
right=identity
return %0 : f64
}"#, "left=identity requires first argument to have the same type as the output");
    err::<sparse_tensor::BinaryOp>(r#"func.func @invalid_binary_wrong_yield(%arg0: f64, %arg1: f64) -> f64 {
%0 = sparse_tensor.binary %arg0, %arg1 : f64, f64 to f64
overlap={}
left={
^bb0(%x: f64):
tensor.yield %x : f64
}
right=identity
return %0 : f64
}"#, "left region must end with sparse_tensor.yield");
    err::<sparse_tensor::UnaryOp>(r#"func.func @invalid_unary_argtype_mismatch(%arg0: f64) -> f64 {
%r = sparse_tensor.unary %arg0 : f64 to f64
present={
^bb0(%x: index):
sparse_tensor.yield %x : index
}
absent={}
return %r : f64
}"#, "present region argument 1 type mismatch");
    err::<sparse_tensor::UnaryOp>(r#"func.func @invalid_unary_num_args_mismatch(%arg0: f64) -> f64 {
%r = sparse_tensor.unary %arg0 : f64 to f64
present={}
absent={
^bb0(%x: f64):
sparse_tensor.yield %x : f64
}
return %r : f64
}"#, "absent region must have exactly 0 arguments");
    err::<sparse_tensor::UnaryOp>(r#"func.func @invalid_unary_wrong_return_type(%arg0: f64) -> f64 {
%0 = sparse_tensor.unary %arg0 : f64 to f64
present={
^bb0(%x: f64):
%1 = arith.constant 0.0 : f32
sparse_tensor.yield %1 : f32
}
absent={}
return %0 : f64
}"#, "present region yield type mismatch");
    err::<sparse_tensor::UnaryOp>(r#"func.func @invalid_unary_wrong_yield(%arg0: f64) -> f64 {
%0 = sparse_tensor.unary %arg0 : f64 to f64
present={
^bb0(%x: f64):
tensor.yield %x : f64
}
absent={}
return %0 : f64
}"#, "present region must end with sparse_tensor.yield");
    err::<sparse_tensor::UnaryOp>(r#"#SparseVector = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
#trait = {
indexing_maps = [ affine_map<(i) -> (i)>, affine_map<(i) -> (i)> ],
iterator_types = ["parallel"]
}
func.func @invalid_absent_value(%arg0 : tensor<100xf64, #SparseVector>) -> tensor<100xf64, #SparseVector> {
%C = tensor.empty() : tensor<100xf64, #SparseVector>
%0 = linalg.generic #trait
ins(%arg0: tensor<100xf64, #SparseVector>)
outs(%C: tensor<100xf64, #SparseVector>) {
^bb0(%a: f64, %c: f64) :
%result = sparse_tensor.unary %a : f64 to f64
present={}
absent={ sparse_tensor.yield %a : f64 }
linalg.yield %result : f64
} -> tensor<100xf64, #SparseVector>
return %0 : tensor<100xf64, #SparseVector>
}"#, "absent region cannot yield linalg argument");
    err::<sparse_tensor::UnaryOp>(r#"#SparseVector = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
#trait = {
indexing_maps = [ affine_map<(i) -> (i)>, affine_map<(i) -> (i)> ],
iterator_types = ["parallel"]
}
func.func @invalid_absent_computation(%arg0 : tensor<100xf64, #SparseVector>) -> tensor<100xf64, #SparseVector> {
%f0 = arith.constant 0.0 : f64
%C = tensor.empty() : tensor<100xf64, #SparseVector>
%0 = linalg.generic #trait
ins(%arg0: tensor<100xf64, #SparseVector>)
outs(%C: tensor<100xf64, #SparseVector>) {
^bb0(%a: f64, %c: f64) :
%v = arith.addf %a, %f0 : f64
%result = sparse_tensor.unary %a : f64 to f64
present={}
absent={ sparse_tensor.yield %v : f64 }
linalg.yield %result : f64
} -> tensor<100xf64, #SparseVector>
return %0 : tensor<100xf64, #SparseVector>
}"#, "absent region cannot yield locally computed value");
    err::<sparse_tensor::ReduceOp>(r#"func.func @invalid_reduce_num_args_mismatch(%arg0: f64, %arg1: f64) -> f64 {
%cf1 = arith.constant 1.0 : f64
%r = sparse_tensor.reduce %arg0, %arg1, %cf1 : f64 {
^bb0(%x: f64):
sparse_tensor.yield %x : f64
}
return %r : f64
}"#, "reduce region must have exactly 2 arguments");
    err::<sparse_tensor::ReduceOp>(r#"func.func @invalid_reduce_block_arg_type_mismatch(%arg0: i64, %arg1: i64) -> i64 {
%ci1 = arith.constant 1 : i64
%r = sparse_tensor.reduce %arg0, %arg1, %ci1 : i64 {
^bb0(%x: f64, %y: f64):
%cst = arith.constant 2 : i64
sparse_tensor.yield %cst : i64
}
return %r : i64
}"#, "reduce region argument 1 type mismatch");
    err::<sparse_tensor::ReduceOp>(r#"func.func @invalid_reduce_return_type_mismatch(%arg0: f64, %arg1: f64) -> f64 {
%cf1 = arith.constant 1.0 : f64
%r = sparse_tensor.reduce %arg0, %arg1, %cf1 : f64 {
^bb0(%x: f64, %y: f64):
%cst = arith.constant 2 : i64
sparse_tensor.yield %cst : i64
}
return %r : f64
}"#, "reduce region yield type mismatch");
    err::<sparse_tensor::ReduceOp>(r#"func.func @invalid_reduce_wrong_yield(%arg0: f64, %arg1: f64) -> f64 {
%cf1 = arith.constant 1.0 : f64
%r = sparse_tensor.reduce %arg0, %arg1, %cf1 : f64 {
^bb0(%x: f64, %y: f64):
%cst = arith.constant 2 : i64
tensor.yield %cst : i64
}
return %r : f64
}"#, "reduce region must end with sparse_tensor.yield");
    err::<sparse_tensor::ReduceOp>(r#"func.func @invalid_reduce_wrong_terminator(%arg0: f64, %arg1: f64) -> f64 {
%cf1 = arith.constant 1.0 : f64
%r = sparse_tensor.reduce %arg0, %arg1, %cf1 : f64 {
^bb0(%arg2: f64, %arg3: f64):
%0 = arith.addf %arg2, %arg3 : f64
sparse_tensor.yield %0 : f64
%1 = arith.fptosi %0 : f64 to i32
}
return %r : f64
}"#, "reduce region must end with a terminator");
    err::<sparse_tensor::SelectOp>(r#"func.func @invalid_select_num_args_mismatch(%arg0: f64) -> f64 {
%r = sparse_tensor.select %arg0 : f64 {
^bb0(%x: f64, %y: f64):
%ret = arith.constant 1 : i1
sparse_tensor.yield %ret : i1
}
return %r : f64
}"#, "select region must have exactly 1 arguments");
    err::<sparse_tensor::SelectOp>(r#"func.func @invalid_select_return_type_mismatch(%arg0: f64) -> f64 {
%r = sparse_tensor.select %arg0 : f64 {
^bb0(%x: f64):
sparse_tensor.yield %x : f64
}
return %r : f64
}"#, "select region yield type mismatch");
    err::<sparse_tensor::SelectOp>(r#"func.func @invalid_select_wrong_yield(%arg0: f64) -> f64 {
%r = sparse_tensor.select %arg0 : f64 {
^bb0(%x: f64):
tensor.yield %x : f64
}
return %r : f64
}"#, "select region must end with sparse_tensor.yield");
    err::<sparse_tensor::ConcatenateOp>(r#"#DC = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : dense, d1 : compressed)}>
func.func @invalid_concat_less_inputs(%arg: tensor<9x4xf64, #DC>) -> tensor<9x4xf64, #DC> {
%0 = sparse_tensor.concatenate %arg {dimension = 1 : index}
: tensor<9x4xf64, #DC> to tensor<9x4xf64, #DC>
return %0 : tensor<9x4xf64, #DC>
}"#, "Need at least two tensors to concatenate.");
    err::<sparse_tensor::ConcatenateOp>(r#"#DC = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : dense, d1 : compressed)}>
func.func @invalid_concat_dim(%arg0: tensor<2x4xf64, #DC>,
%arg1: tensor<3x4xf64, #DC>,
%arg2: tensor<4x4xf64, #DC>) -> tensor<9x4xf64, #DC> {
%0 = sparse_tensor.concatenate %arg0, %arg1, %arg2 {dimension = 4 : index}
: tensor<2x4xf64, #DC>,
tensor<3x4xf64, #DC>,
tensor<4x4xf64, #DC> to tensor<9x4xf64, #DC>
return %0 : tensor<9x4xf64, #DC>
}"#, "Concat-dimension is out of bounds for dimension-rank (4 >= 2)");
    err::<sparse_tensor::ConcatenateOp>(r#"#C = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>
#DC = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : dense, d1 : compressed)}>
#DCC = #sparse_tensor.encoding<{map = (d0, d1, d2) -> (d0 : dense, d1 : compressed, d2 : compressed)}>
func.func @invalid_concat_rank_mismatch(%arg0: tensor<2xf64, #C>,
%arg1: tensor<3x4xf64, #DC>,
%arg2: tensor<4x4x4xf64, #DCC>) -> tensor<9x4xf64, #DC> {
%0 = sparse_tensor.concatenate %arg0, %arg1, %arg2 {dimension = 0 : index}
: tensor<2xf64, #C>,
tensor<3x4xf64, #DC>,
tensor<4x4x4xf64, #DCC> to tensor<9x4xf64, #DC>
return %0 : tensor<9x4xf64, #DC>
}"#, "Input tensor $0 has a different rank (rank=1) from the output tensor (rank=2)");
    err::<sparse_tensor::ConcatenateOp>(r#"#DC = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : dense, d1 : compressed)}>
func.func @invalid_concat_size_mismatch_dyn(%arg0: tensor<?x4xf64, #DC>,
%arg1: tensor<5x4xf64, #DC>,
%arg2: tensor<4x4xf64, #DC>) -> tensor<9x4xf64, #DC> {
%0 = sparse_tensor.concatenate %arg0, %arg1, %arg2 {dimension = 0 : index}
: tensor<?x4xf64, #DC>,
tensor<5x4xf64, #DC>,
tensor<4x4xf64, #DC> to tensor<9x4xf64, #DC>
return %0 : tensor<9x4xf64, #DC>
}"#, "Input tensor $0 has dynamic shape");
    err::<sparse_tensor::ConcatenateOp>(r#"#DC = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : dense, d1 : compressed)}>
func.func @invalid_concat_size_mismatch(%arg0: tensor<3x4xf64, #DC>,
%arg1: tensor<5x4xf64, #DC>,
%arg2: tensor<4x4xf64, #DC>) -> tensor<9x4xf64, #DC> {
%0 = sparse_tensor.concatenate %arg0, %arg1, %arg2 {dimension = 0 : index}
: tensor<3x4xf64, #DC>,
tensor<5x4xf64, #DC>,
tensor<4x4xf64, #DC> to tensor<9x4xf64, #DC>
return %0 : tensor<9x4xf64, #DC>
}"#, "The concatenation dimension of the output tensor should be the sum of");
    err::<sparse_tensor::ConcatenateOp>(r#"#DC = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : dense, d1 : compressed)}>
func.func @invalid_concat_size_mismatch(%arg0: tensor<2x4xf64, #DC>,
%arg1: tensor<3x3xf64, #DC>,
%arg2: tensor<4x4xf64, #DC>) -> tensor<9x4xf64, #DC> {
%0 = sparse_tensor.concatenate %arg0, %arg1, %arg2 {dimension = 0 : index}
: tensor<2x4xf64, #DC>,
tensor<3x3xf64, #DC>,
tensor<4x4xf64, #DC> to tensor<9x4xf64, #DC>
return %0 : tensor<9x4xf64, #DC>
}"#, "All dimensions (expect for the concatenating one) should be equal");
    err::<sparse_tensor::ForeachOp>(r#"#DCSR = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>
func.func @sparse_tensor_foreach(%arg0: tensor<2x4xf64, #DCSR>) -> () {
sparse_tensor.foreach in %arg0 : tensor<2x4xf64, #DCSR> do {
^bb0(%1: index, %2: index, %3: index, %v: f64) :
}
return
}"#, "Unmatched number of arguments in the block");
    err::<sparse_tensor::ForeachOp>(r#"#DCSR = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>
func.func @sparse_tensor_foreach(%arg0: tensor<2x4xf64, #DCSR>) -> () {
sparse_tensor.foreach in %arg0 : tensor<2x4xf64, #DCSR> do {
^bb0(%1: index, %2: f64, %v: f64) :
}
return
}"#, "Expecting Index type for argument at index 1");
    err::<sparse_tensor::ForeachOp>(r#"#DCSR = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>
func.func @sparse_tensor_foreach(%arg0: tensor<2x4xf64, #DCSR>) -> () {
sparse_tensor.foreach in %arg0 : tensor<2x4xf64, #DCSR> do {
^bb0(%1: index, %2: index, %v: f32) :
}
return
}"#, "Unmatched element type between input tensor and block argument");
    err::<sparse_tensor::ForeachOp>(r#"#DCSR = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>
func.func @sparse_tensor_foreach(%arg0: tensor<2x4xf64, #DCSR>) -> () {
sparse_tensor.foreach in %arg0 : tensor<2x4xf64, #DCSR> do {
^bb0(%1: index, %2: index, %v: f32) :
}
return
}"#, "Unmatched element type between input tensor and block argument");
    err::<sparse_tensor::ForeachOp>(r#"#DCSR = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>
func.func @sparse_tensor_foreach(%arg0: tensor<2x4xf64, #DCSR>, %arg1: f32) -> () {
sparse_tensor.foreach in %arg0 init(%arg1) : tensor<2x4xf64, #DCSR>, f32 do {
^bb0(%1: index, %2: index, %v: f32, %r1 : i32) :
}
return
}"#, "Mismatch in number of init arguments and results");
    err::<sparse_tensor::ForeachOp>(r#"#DCSR = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>
func.func @sparse_tensor_foreach(%arg0: tensor<2x4xf64, #DCSR>, %arg1: f32) -> () {
%1 = sparse_tensor.foreach in %arg0 init(%arg1) : tensor<2x4xf64, #DCSR>, f32 -> i32 do {
^bb0(%1: index, %2: index, %v: f32, %r0 : f32) :
}
return
}"#, "Mismatch in types of init arguments and results");
    err::<sparse_tensor::ForeachOp>(r#"#DCSR = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>
func.func @sparse_tensor_foreach(%arg0: tensor<2x4xf64, #DCSR>, %arg1: f32) -> () {
%1 = sparse_tensor.foreach in %arg0 init(%arg1) : tensor<2x4xf64, #DCSR>, f32 -> f32 do {
^bb0(%1: index, %2: index, %v: f32, %r0 : f32) :
sparse_tensor.yield %1 : index
}
return
}"#, "Mismatch in types of yield values and results");
    err::<sparse_tensor::SortOp>(r#"#MAP = affine_map<(i,j) -> (i,j)>
func.func @sparse_sort_coo_x_type( %arg0: index, %arg1: memref<?xf32>) {
sparse_tensor.sort insertion_sort_stable %arg0, %arg1 {perm_map = #MAP} : memref<?xf32>
return
}"#, "operand #1 must be 1D strided memref of integer or index values");
    err::<sparse_tensor::SortOp>(r#"#MAP = affine_map<(i,j) -> (i,j)>
func.func @sparse_sort_coo_x_too_small(%arg0: memref<50xindex>) {
%i20 = arith.constant 20 : index
sparse_tensor.sort hybrid_quick_sort %i20, %arg0 {perm_map = #MAP, ny = 1 : index} : memref<50xindex>
return
}"#, "Expected dimension(xy) >= n * (rank(perm_map) + ny) got 50 < 60");
    err::<sparse_tensor::SortOp>(r#"#MAP = affine_map<(i,j) -> (i,j)>
func.func @sparse_sort_coo_y_too_small(%arg0: memref<60xindex>, %arg1: memref<10xf32>) {
%i20 = arith.constant 20 : index
sparse_tensor.sort insertion_sort_stable %i20, %arg0 jointly %arg1 {perm_map = #MAP, ny = 1 : index} : memref<60xindex> jointly memref<10xf32>
return
}"#, "Expected dimension(y) >= n got 10 < 20");
    err::<sparse_tensor::SortOp>(r#"#NON_PERM_MAP = affine_map<(i,j) -> (i,i)>
func.func @sparse_sort_coo_no_perm(%arg0: index, %arg1: memref<?xindex>) -> (memref<?xindex>) {
sparse_tensor.sort hybrid_quick_sort %arg0, %arg1 {perm_map = #NON_PERM_MAP, ny = 1 : index}: memref<?xindex>
return %arg1 : memref<?xindex>
}"#, "Expected a permutation map, got (d0, d1) -> (d0, d0)");
    err::<sparse_tensor::ReorderCOOOp>(r#"#UnorderedCOO = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed(nonunique, nonordered), d1 : singleton(nonordered))}>
#OrderedCOOPerm = #sparse_tensor.encoding<{map = (d0, d1) -> (d1 : compressed(nonunique), d0 : singleton)}>
func.func @sparse_permuted_reorder_coo(%arg0 : tensor<?x?xf32, #UnorderedCOO>) -> tensor<?x?xf32, #OrderedCOOPerm> {
%ret = sparse_tensor.reorder_coo quick_sort %arg0 : tensor<?x?xf32, #UnorderedCOO> to tensor<?x?xf32, #OrderedCOOPerm>
return %ret : tensor<?x?xf32, #OrderedCOOPerm>
}"#, "Unmatched dim2lvl map between input and result COO");
    err::<sparse_tensor::ReorderCOOOp>(r#"#UnorderedCOO = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed(nonunique, nonordered), d1 : singleton(nonordered))}>
#OrderedCOO = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton)}>
func.func @sparse_permuted_reorder_coo(%arg0 : tensor<?x?xf32, #UnorderedCOO>) -> tensor<?x?xf64, #OrderedCOO> {
%ret = sparse_tensor.reorder_coo quick_sort %arg0 : tensor<?x?xf32, #UnorderedCOO> to tensor<?x?xf64, #OrderedCOO>
return %ret : tensor<?x?xf64, #OrderedCOO>
}"#, "Unmatched storage format between input and result COO");
    err::<sparse_tensor::CrdTranslateOp>(r#"#BSR = #sparse_tensor.encoding<{
map = ( i, j ) ->
( i floordiv 2 : dense,
j floordiv 3 : compressed,
i mod 2      : dense,
j mod 3      : dense
)
}>
func.func @sparse_crd_translate(%arg0: index, %arg1: index) -> (index, index, index) {
%l0, %l1, %l2 = sparse_tensor.crd_translate dim_to_lvl [%arg0, %arg1] as #BSR : index, index, index
return  %l0, %l1, %l2 : index, index, index
}"#, "Coordinate rank mismatch with encoding");
    err::<sparse_tensor::CrdTranslateOp>(r#"#BSR = #sparse_tensor.encoding<{
map = ( i, j ) ->
( i floordiv 2 : dense,
j floordiv 3 : compressed,
i mod 2      : dense,
j mod 3      : dense
)
}>
func.func @sparse_crd_translate(%arg0: index, %arg1: index, %arg2: index) -> (index, index, index, index) {
%l0, %l1, %l2, %l3 = sparse_tensor.crd_translate dim_to_lvl [%arg0, %arg1, %arg2] as #BSR : index, index, index, index
return  %l0, %l1, %l2, %l3 : index, index, index, index
}"#, "Coordinate rank mismatch with encoding");
    err::<sparse_tensor::LvlOp>(r#"#BSR = #sparse_tensor.encoding<{
map = ( i, j ) ->
( i floordiv 2 : dense,
j floordiv 3 : compressed,
i mod 2      : dense,
j mod 3      : dense
)
}>
func.func @sparse_lvl(%t : tensor<?x?xi32, #BSR>) -> index {
%lvl = arith.constant 5 : index
%l0 = sparse_tensor.lvl %t, %lvl : tensor<?x?xi32, #BSR>
return  %l0 : index
}"#, "Level index exceeds the rank of the input sparse tensor");
    err::<sparse_tensor::ReinterpretMapOp>(r#"#BSR = #sparse_tensor.encoding<{
map = ( i, j ) -> ( i floordiv 2 : dense,
j floordiv 3 : compressed,
i mod 2      : dense,
j mod 3      : dense
)
}>
#DSDC = #sparse_tensor.encoding<{
map = (i, j, k, l) -> (i: dense, j: compressed, k: dense, l: compressed)
}>
func.func @sparse_reinterpret_map(%t0 : tensor<6x12xi32, #BSR>) -> tensor<3x4x2x3xf32, #DSDC> {
%t1 = sparse_tensor.reinterpret_map %t0 : tensor<6x12xi32, #BSR>
to tensor<3x4x2x3xf32, #DSDC>
return %t1 : tensor<3x4x2x3xf32, #DSDC>
}"#, "Level type mismatch between source/dest tensors");
    err::<sparse_tensor::ReinterpretMapOp>(r#"#BSR = #sparse_tensor.encoding<{
map = ( i, j ) -> ( i floordiv 2 : dense,
j floordiv 3 : compressed,
i mod 2      : dense,
j mod 3      : dense
)
}>
#DSDD = #sparse_tensor.encoding<{
map = (i, j, k, l) -> (i: dense, j: compressed, k: dense, l: dense)
}>
func.func @sparse_reinterpret_map(%t0 : tensor<6x12xi32, #BSR>) -> tensor<3x4x2x3xf32, #DSDD> {
%t1 = sparse_tensor.reinterpret_map %t0 : tensor<6x12xi32, #BSR>
to tensor<3x4x2x3xf32, #DSDD>
return %t1 : tensor<3x4x2x3xf32, #DSDD>
}"#, "Element type mismatch between source/dest tensors");
    err::<sparse_tensor::ReinterpretMapOp>(r#"#BSR = #sparse_tensor.encoding<{
map = ( i, j ) -> ( i floordiv 2 : dense,
j floordiv 3 : compressed,
i mod 2      : dense,
j mod 3      : dense
)
}>
#DSDD = #sparse_tensor.encoding<{
map = (i, j, k, l) -> (i: dense, j: compressed, k: dense, l: dense)
}>
func.func @sparse_reinterpret_map(%t0 : tensor<6x12xi32, #BSR>) -> tensor<3x4x2x4xi32, #DSDD> {
%t1 = sparse_tensor.reinterpret_map %t0 : tensor<6x12xi32, #BSR>
to tensor<3x4x2x4xi32, #DSDD>
return %t1 : tensor<3x4x2x4xi32, #DSDD>
}"#, "Level size mismatch between source/dest tensors");
    err::<sparse_tensor::PrintOp>(r#"#CSR = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed, d1 : compressed)}>
func.func @sparse_print(%arg0: tensor<10x10xf64>) {
sparse_tensor.print %arg0 : tensor<10x10xf64>
return
}"#, "operand #0 must be sparse tensor of any non-token type values");
}

/// 上游接受的写法（unotest `Dialect/SparseTensor/semi_ring.uno`、`spy_sddmm.uno`，回归误报过 "must end with a terminator"）
#[test]
fn upstream_valid() {
    let semi_ring = r#"#SM = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
#trait = { indexing_maps = [ affine_map<(i,j) -> (i,j)> ], iterator_types = ["parallel", "parallel"] }
func.func @add_only_where_nonzero(%argA: tensor<8x8xf64, #SM>) -> tensor<8x8xf64, #SM> {
  %c = arith.constant 2.0 : f64
  %result = linalg.generic #trait outs(%argA: tensor<8x8xf64, #SM>) {
    ^bb(%a: f64):
      %u = sparse_tensor.unary %a : f64 to f64
        present={
          ^bb0(%p: f64):
            %add = arith.addf %p, %c : f64
            sparse_tensor.yield %add : f64
        }
        absent={}
      linalg.yield %u : f64
  } -> tensor<8x8xf64, #SM>
  return %result : tensor<8x8xf64, #SM>
}"#;
    assert_eq!(verify::<sparse_tensor::UnaryOp>(semi_ring), Ok(()));
    let sddmm = r#"#SM = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
#trait = { indexing_maps = [ affine_map<(i,j,k) -> (i,k)>, affine_map<(i,j,k) -> (k,j)>, affine_map<(i,j,k) -> (i,j)> ], iterator_types = ["parallel", "parallel", "reduction"] }
func.func @sparse_sampled_dd(%argA: tensor<8x8xf64>, %argB: tensor<8x8xf64>, %argS: tensor<8x8xf64, #SM>) -> tensor<8x8xf64, #SM> {
  %f0 = arith.constant 0.0 : f64
  %result = linalg.generic #trait ins(%argA, %argB: tensor<8x8xf64>, tensor<8x8xf64>) outs(%argS: tensor<8x8xf64, #SM>) {
    ^bb(%a: f64, %b: f64, %s: f64):
      %u = sparse_tensor.unary %s : f64 to f64
        present={
          ^bb0(%p: f64):
            %mul = arith.mulf %a, %b : f64
            sparse_tensor.yield %mul : f64
        }
        absent={}
      %r = sparse_tensor.reduce %s, %u, %f0 : f64 {
        ^bb0(%p: f64, %q: f64):
          %add = arith.addf %p, %q : f64
          sparse_tensor.yield %add : f64
      }
      linalg.yield %r : f64
  } -> tensor<8x8xf64, #SM>
  return %result : tensor<8x8xf64, #SM>
}"#;
    assert_eq!(verify::<sparse_tensor::UnaryOp>(sddmm), Ok(()));
    assert_eq!(verify::<sparse_tensor::ReduceOp>(sddmm), Ok(()));
}
