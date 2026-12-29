//! 行为"可按道做"（Widen）：经 llvm-slp-vectorize 检验——四道同样的 op 登记了才合成一个向量 op。
//! 每个用例一个检验点。

use mlircontext::{OpId, Ty, TypeData, ValueId};
use mlircontext::{At, StaticSingleAssignment};
use mlirpass::{Lanes, SlpVectorize, VecOp, Widen};

use crate::run;
use crate::test_dialect::FAdd;

/// test.fadd：f32 时按 32 位浮点道做
impl<'a> Widen<'a> for FAdd {
    fn lanes(&self, _: &StaticSingleAssignment<'_>, _: OpId) -> Option<Lanes> {
        (self.result == Ty::F32).then_some(Lanes { op: VecOp::FAdd, lane: 32, float: true })
    }

    fn widen(&self, ssa: &mut StaticSingleAssignment<'_>, xs: &[ValueId], res: Ty, at: At) -> ValueId {
        let v = FAdd { lhs: xs[0], rhs: xs[1], result: ssa.cfg().interners().legacy_ty(&res), ..Default::default() };
        let op = ssa.create("test.fadd", mlircontext::Op::state(&v, ssa.cfg().interners()));
        ssa.op_mut(op).insert(at);
        ssa.op(op).result(0)
    }
}

/// 四道：`r[j] = a[j] <op> b[j]`，元素类型 `ty`
fn lanes(ty: &str) -> String {
    // 三块互不别名的栈空间（指针参数可能互相别名，不做）
    let mut src = String::from(
        "llvm.func @f() -> !llvm.ptr {\n  %n = llvm.mlir.constant(16 : i64) : i64\n  %a = llvm.alloca %n x i8 : (i64) -> !llvm.ptr\n  %b = llvm.alloca %n x i8 : (i64) -> !llvm.ptr\n  %r = llvm.alloca %n x i8 : (i64) -> !llvm.ptr\n",
    );
    for j in 0..4 {
        let o = 4 * j;
        src += &format!(
            "  %pa{j} = llvm.getelementptr %a[{o}] : (!llvm.ptr) -> !llvm.ptr, i8\n  %x{j} = llvm.load %pa{j} : !llvm.ptr -> {ty}\n  %pb{j} = llvm.getelementptr %b[{o}] : (!llvm.ptr) -> !llvm.ptr, i8\n  %y{j} = llvm.load %pb{j} : !llvm.ptr -> {ty}\n  %s{j} = test.fadd %x{j}, %y{j} : {ty}\n  %pr{j} = llvm.getelementptr %r[{o}] : (!llvm.ptr) -> !llvm.ptr, i8\n  llvm.store %s{j}, %pr{j} : {ty}, !llvm.ptr\n"
        );
    }
    src + "  llvm.return %r : !llvm.ptr\n}\n"
}

fn slp(ty: &str, register: bool) -> String {
    let mut pass = SlpVectorize::aarch64();
    if register {
        pass.widen_mut().add::<FAdd>();
    }
    run(pass, &lanes(ty))
}

#[test]
fn unregistered_lanes_stay_scalar() {
    let out = slp("f32", false);
    assert_eq!(out.matches("test.fadd").count(), 4, "{out}");
}

#[test]
fn registered_lanes_widened() {
    let out = slp("f32", true);
    assert_eq!(out.matches("test.fadd").count(), 1, "{out}");
    assert!(out.contains(": vector<4xf32>"), "{out}");
}

#[test]
fn registered_but_declined_type_stays_scalar() {
    let out = slp("i32", true);
    assert_eq!(out.matches("test.fadd").count(), 4, "{out}");
}
