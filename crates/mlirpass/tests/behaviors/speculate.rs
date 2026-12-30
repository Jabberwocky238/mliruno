//! 行为"可推测执行"（Speculate）与 trait 位 AlwaysSpeculatableImplTrait / RecursivelySpeculatableImplTrait / LinalgOp。
//! 经 loop-invariant-code-motion 检验：可推测（且无副作用）的循环不变量才外提。每个用例一个检验点。

use mlircontext::OpId;
use mlirpass::{Behaviors, LoopInvariantCodeMotion, SpecCx, Speculatability, Speculate};

use crate::test_dialect::Div;
use crate::{in_loop, run_with};

/// test.div：除数是非零常量时可推测
impl Speculate<'_> for Div {
    fn speculatability(&self, cx: &SpecCx<'_, '_>, _: OpId) -> Speculatability {
        Speculatability::when(cx.int(cx.ssa().ctx(), self.rhs).is_some_and(|n| n != 0))
    }
}

/// 循环体 `body` 放进 scf.for 跑 LICM；`register`：登记 test.div 的行为
fn licm(body: &str, register: bool) -> String {
    let src = format!(
        "func.func @f(%a: i32, %t: tensor<4xi32>, %m: memref<4xi32>, %lb: index, %ub: index, %s: index) {{
  %c2 = arith.constant 2 : i32
  %c0 = arith.constant 0 : i32
  %cm1 = arith.constant -1 : i32
  scf.for %i = %lb to %ub step %s {{
{body}
  }}
  return
}}
"
    );
    let setup = |b: &mut Behaviors| {
        if register {
            b.op::<Div>().speculate();
        }
    };
    run_with(LoopInvariantCodeMotion::new(), setup, &src)
}

#[test]
fn always_speculatable_bit_hoists() {
    let out = licm("    %0 = test.always %a : i32", false);
    assert!(!in_loop(&out, "test.always"), "{out}");
}

#[test]
fn recursively_speculatable_bit_hoists_when_body_speculatable() {
    let out = licm("    test.recursive {\n      %0 = test.always %a : i32\n    }", false);
    assert!(!in_loop(&out, "test.recursive"), "{out}");
}

#[test]
fn recursively_speculatable_bit_stays_when_body_not_speculatable() {
    let out = licm("    test.recursive {\n      %0 = test.cond %a : i32\n    }", false);
    assert!(in_loop(&out, "test.recursive"), "{out}");
}

#[test]
fn linalg_op_bit_hoists_with_tensor_semantics() {
    let out = licm("    test.structured %t {\n      %0 = test.always %a : i32\n    } : tensor<4xi32>", false);
    assert!(!in_loop(&out, "test.structured"), "{out}");
}

#[test]
fn linalg_op_bit_stays_with_memref() {
    let out = licm("    test.structured %m {\n      %0 = test.always %a : i32\n    } : memref<4xi32>", false);
    assert!(in_loop(&out, "test.structured"), "{out}");
}

#[test]
fn conditionally_speculatable_without_behavior_stays() {
    let out = licm("    %0 = test.cond %a : i32", false);
    assert!(in_loop(&out, "test.cond"), "{out}");
}

#[test]
fn unregistered_behavior_does_not_hoist() {
    let out = licm("    %0 = test.div %a, %c2 : i32", false);
    assert!(in_loop(&out, "test.div"), "{out}");
}

#[test]
fn registered_behavior_hoists_nonzero_divisor() {
    let out = licm("    %0 = test.div %a, %c2 : i32", true);
    assert!(!in_loop(&out, "test.div"), "{out}");
}

#[test]
fn registered_behavior_keeps_zero_divisor() {
    let out = licm("    %0 = test.div %a, %c0 : i32", true);
    assert!(in_loop(&out, "test.div"), "{out}");
}

#[test]
fn llvm_remainder_hoists_with_safe_constant_divisor() {
    for (op, rhs) in [("llvm.srem", "%c2"), ("llvm.urem", "%c2"), ("llvm.urem", "%cm1")] {
        let out = licm(&format!("    %0 = {op} %a, {rhs} : i32"), false);
        assert!(!in_loop(&out, op), "{out}");
    }
}

/// 除数未知或为 0：循环可能一次都不执行，提出去就多了一次除零；`srem` 除以 -1 会溢出（x86 的 `idiv` 触发异常）
#[test]
fn llvm_remainder_stays_when_it_may_trap() {
    for (op, rhs) in [("llvm.srem", "%a"), ("llvm.urem", "%a"), ("llvm.srem", "%c0"), ("llvm.urem", "%c0"), ("llvm.srem", "%cm1")] {
        let out = licm(&format!("    %0 = {op} %a, {rhs} : i32"), false);
        assert!(in_loop(&out, op), "{out}");
    }
}
