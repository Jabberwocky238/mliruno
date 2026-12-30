//! 行为"组合运算"（Combine）：经 affine-super-vectorize（向量化归约）检验。每个用例一个检验点。

use mlirpass::{AffineVectorize, Behaviors, Combine, Combiner};

use crate::run_with;
use crate::test_dialect::Add;

/// test.add：整数加
impl Combine for Add {
    const KIND: Combiner = Combiner::AddI;
}

const REDUCE_SRC: &str = "func.func @sum(%in: memref<256xi32>) -> i32 {
  %c0 = arith.constant 0 : i32
  %r = affine.for %i = 0 to 256 iter_args(%acc = %c0) -> (i32) {
    %ld = affine.load %in[%i] : memref<256xi32>
    %add = test.add %acc, %ld : i32
    affine.yield %add : i32
  }
  return %r : i32
}
";

/// 向量化归约；`register`：登记 test.add 是整数加
fn vectorize(register: bool) -> String {
    let setup = |b: &mut Behaviors| {
        if register {
            b.op::<Add>().combine();
        }
    };
    run_with(AffineVectorize::new(vec![8]).reductions(true), setup, REDUCE_SRC)
}

#[test]
fn unregistered_is_not_a_reduction() {
    let out = vectorize(false);
    assert!(!out.contains("vector.reduction"), "{out}");
}

#[test]
fn registered_reduction_is_vectorized() {
    let out = vectorize(true);
    assert!(out.contains("vector.reduction <add>"), "{out}");
}

#[test]
fn registered_reduction_starts_from_identity() {
    let out = vectorize(true);
    assert!(out.contains("arith.constant dense<0> : vector<8xi32>"), "{out}");
}
