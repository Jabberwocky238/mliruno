//! trait 位 HasOnlyGraphRegion：经 verifier 检验——图 region 里先使用后定义不算错。每个用例一个检验点。

use crate::verify;

/// `op` 的 region 里先用 `%1` 后定义它
fn check(op: &str) -> Result<(), String> {
    let src = format!("func.func @f(%x: i32) {{\n  {op} {{\n    %0 = test.copy %1 : i32\n    %1 = test.copy %x : i32\n  }}\n  return\n}}\n");
    verify(&src)
}

#[test]
fn graph_region_allows_use_before_def() {
    assert!(check("test.graph").is_ok());
}

#[test]
fn ssa_region_rejects_use_before_def() {
    let err = check("test.exec").expect_err("非图 region 先用后定义应报错");
    assert!(err.contains("domin") || err.contains("支配"), "{err}");
}
