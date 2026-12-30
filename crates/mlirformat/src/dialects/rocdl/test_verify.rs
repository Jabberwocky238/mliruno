//! rocdl 方言的 op 约束（`traits(..)` 里的类型约束与属性约束，宏生成 `IRVerify`）：每类约束一例，
//! 缓存策略四例取自上游 `Dialect/LLVMIR/rocdl-cache-policy-invalid.mlir`（报错按包含比对）
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{builtin, func, llvm, rocdl};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(llvm::LlvmDialect::all());
    d.add(rocdl::RocdlDialect::all());
    d
}

/// 读入 `src`，对第一个 `T` 跑校验
fn verify<T: Op + IRVerify>(src: &str) -> Result<(), String> {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare(&mut ctx);
    let mut cfg = d.parse((&crate::test_exec(), &ctx), src).unwrap_or_else(|e| panic!("parse: {e}"));
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let top = ssa.block(ssa.cfg().top()).ops().next().expect("有顶层 op");
    let id = ssa.op(top).preorder().find(|o| ssa.op(*o).is::<T>()).expect("找到 op");
    ssa.op(id).get::<T>().expect("是 T").ir_verify(&ctx, &ssa, id).map_err(|m| m.line(<T as Op>::NAME))
}

fn err<T: Op + IRVerify>(src: &str, want: &str) {
    match verify::<T>(src) {
        Err(m) => assert!(m.contains(want), "报错 {m:?} 不含 {want:?}"),
        Ok(()) => panic!("应报错：{want}"),
    }
}

#[test]
fn ballot_pred_i1() {
    err::<rocdl::BallotOp>(r#"llvm.func @f(%p: i32) -> i32 {
  %0 = rocdl.ballot %p : i32
  llvm.return %0 : i32
}"#, r#"operand #0 must be 1-bit signless integer, but got 'i32'"#);
}

#[test]
fn cvt_pkrtz_src_f32() {
    err::<rocdl::CvtPkRtzOp>(r#"llvm.func @f(%a: f32, %b: f64) -> vector<2xf16> {
  %0 = rocdl.cvt.pkrtz %a, %b : vector<2xf16>
  llvm.return %0 : vector<2xf16>
}"#, r#"operand #1 must be 32-bit float, but got 'f64'"#);
}

#[test]
fn raw_buffer_load_rsrc() {
    err::<rocdl::RawBufferLoadOp>(r#"llvm.func @f(%r: vector<2xi32>, %o: i32, %s: i32) -> i32 {
  %0 = rocdl.raw.buffer.load %r, %o, %s, 0 : i32
  llvm.return %0 : i32
}"#, r#"operand #0 must be fixed-length vector of 32-bit signless integer values of length 4, but got 'vector<2xi32>'"#);
}

#[test]
fn raw_buffer_load_res() {
    err::<rocdl::RawBufferLoadOp>(r#"func.func @f(%r: vector<4xi32>, %o: i32, %s: i32) -> index {
  %0 = rocdl.raw.buffer.load %r, %o, %s, 0 : index
  return %0 : index
}"#, r#"result #0 must be LLVM dialect-compatible type, but got 'index'"#);
}

#[test]
fn global_load_async_lds_ptr() {
    err::<rocdl::GlobalLoadAsyncLDSOp>(r#"llvm.func @f(%src: !llvm.ptr<1>, %dst: !llvm.ptr<1>) {
  rocdl.global.load.async.lds %src, %dst, 4, 0, 0 : !llvm.ptr<1>, !llvm.ptr<1>
  llvm.return
}"#, r#"operand #1 must be LLVM pointer in address space 3, but got '!llvm.ptr<1>'"#);
}

#[test]
fn permlane16_swap_res() {
    err::<rocdl::Permlane16SwapOp>(r#"llvm.func @f(%a: i32, %b: i32) {
  %0 = rocdl.permlane16.swap %a, %b, false, false : (i32, i32) -> !llvm.struct<(i32, i64)>
  llvm.return
}"#, r#"result #0 must be LLVM dialect-compatible struct of 32-bit signless integerand32-bit signless integer, but got '!llvm.struct<(i32, i64)>'"#);
}

#[test]
fn swmmac_a_int() {
    err::<rocdl::SwmmacF1616x16x128Bf8Bf8Op>(r#"llvm.func @f(%a: f32, %b: vector<16xi32>, %c: vector<8xf16>, %i: i32) -> vector<8xf16> {
  %0 = rocdl.swmmac.f16.16x16x128.bf8.bf8 %a, %b, %c, %i : (f32, vector<16xi32>, vector<8xf16>, i32) -> vector<8xf16>
  llvm.return %0 : vector<8xf16>
}"#, r#"operand #0 must be integer or LLVM dialect-compatible vector of integer, but got 'f32'"#);
}

#[test]
fn s_nop_count_i16() {
    err::<rocdl::SNopOp>(r#"llvm.func @f() {
  rocdl.s.nop 1 : i32
  llvm.return
}"#, r#"attribute 'count' failed to satisfy constraint: 16-bit signless integer attribute"#);
}

#[test]
fn s_barrier_signal_id_i32() {
    err::<rocdl::BarrierSignalOp>(r#"llvm.func @f() {
  rocdl.s.barrier.signal id = 1 : i16
  llvm.return
}"#, r#"attribute 'id' failed to satisfy constraint: 32-bit signless integer attribute"#);
}

#[test]
fn sched_barrier_mask() {
    let d = dialects();
    let mut ctx = Context::new();
    d.declare(&mut ctx);
    let e = d.parse((&crate::test_exec(), &ctx), r#""rocdl.sched.barrier"() <{mask = 3 : i32}> : () -> ()"#).map(|_| ()).unwrap_err();
    assert!(e.message().contains("Invalid attribute `mask` in property conversion: 3 : i32"), "{e}");
}

#[test]
fn pre_gfx12_op_rejects_gfx12() {
    err::<rocdl::GlobalLoadAsyncLDSOp>(r#"llvm.func @pre_gfx12_op_rejects_gfx12(%src : !llvm.ptr<1>, %dst : !llvm.ptr<3>) {
  rocdl.global.load.async.lds %src, %dst, 4, 0, gfx12<nt> : !llvm.ptr<1>, !llvm.ptr<3>
  llvm.return
}"#, r#"failed to satisfy constraint: pre-gfx12 or gfx942 AMDGPU cache policy attribute"#);
}

#[test]
fn gfx12_op_rejects_pre_gfx12() {
    err::<rocdl::GlobalLoadAsyncToLDSB32Op>(r#"llvm.func @gfx12_op_rejects_pre_gfx12(%src : !llvm.ptr<1>, %dst : !llvm.ptr<3>) {
  rocdl.global.load.async.to.lds.b32 %src, %dst, 0, pre_gfx12<glc> : !llvm.ptr<1>, !llvm.ptr<3>
  llvm.return
}"#, r#"failed to satisfy constraint: gfx12 non-atomic AMDGPU cache policy attribute"#);
}

#[test]
fn non_atomic_buffer_rejects_gfx12_atomic() {
    err::<rocdl::RawBufferLoadOp>(r#"llvm.func @non_atomic_buffer_rejects_gfx12_atomic(%rsrc : vector<4xi32>, %offset : i32, %soffset : i32) {
  %0 = rocdl.raw.buffer.load %rsrc, %offset, %soffset, gfx12_atomic<nt> : i32
  llvm.return
}"#, r#"failed to satisfy constraint: non-atomic AMDGPU buffer cache policy attribute"#);
}

#[test]
fn atomic_buffer_rejects_gfx12() {
    err::<rocdl::RawBufferAtomicSMaxOp>(r#"llvm.func @atomic_buffer_rejects_gfx12(%rsrc : vector<4xi32>, %offset : i32, %soffset : i32, %vdata : i32) {
  %0 = rocdl.raw.buffer.atomic.smax %vdata, %rsrc, %offset, %soffset, gfx12<nt> : i32
  llvm.return
}"#, r#"failed to satisfy constraint: atomic AMDGPU buffer cache policy attribute"#);
}
