//! trait 位 Elementwise / Scalarizable / Tensorizable / Vectorizable：经 convert-elementwise-to-linalg 检验——
//! 四个位都有的张量 op 才换成 linalg.generic，缺任何一个都不换。每个用例一个检验点。

use mlirpass::ElementwiseToLinalg;

use crate::run;

fn convert(op: &str) -> String {
    let src = format!("func.func @f(%a: tensor<4xi32>, %b: tensor<4xi32>) -> tensor<4xi32> {{\n  %r = {op} %a, %b : tensor<4xi32>\n  return %r : tensor<4xi32>\n}}\n");
    run(ElementwiseToLinalg::new(), &src)
}

#[test]
fn all_four_bits_converted() {
    let out = convert("test.ew");
    assert!(out.contains("linalg.generic"), "{out}");
}

#[test]
fn missing_elementwise_not_converted() {
    let out = convert("test.ew_no_elementwise");
    assert!(!out.contains("linalg.generic"), "{out}");
}

#[test]
fn missing_scalarizable_not_converted() {
    let out = convert("test.ew_no_scalarizable");
    assert!(!out.contains("linalg.generic"), "{out}");
}

#[test]
fn missing_tensorizable_not_converted() {
    let out = convert("test.ew_no_tensorizable");
    assert!(!out.contains("linalg.generic"), "{out}");
}

#[test]
fn missing_vectorizable_not_converted() {
    let out = convert("test.ew_no_vectorizable");
    assert!(!out.contains("linalg.generic"), "{out}");
}
