//! trait 位 AffineScope / SingleBlock：经 inline 检验——affine op 只内联进 AffineScope 的 region；
//! 多块的函数体不内联进 SingleBlock 的 region。每个用例一个检验点。

use mlirpass::Inline;

use crate::run;

/// 在 `op` 的 region 里调用 `callee`（下面定义的私有函数之一）
fn inline(op: &str, callee: &str) -> String {
    let src = format!(
        "module {{
  func.func private @affine(%i: index) -> index {{
    %0 = affine.apply affine_map<(d0) -> (d0 + 1)>(%i)
    return %0 : index
  }}
  func.func private @blocks(%i: index) -> index {{
    cf.br ^bb1(%i : index)
  ^bb1(%v: index):
    return %v : index
  }}
  func.func @f(%x: index) {{
    {op} {{
      %r = func.call @{callee}(%x) : (index) -> index
      test.use %r : index
    }}
    return
  }}
}}
"
    );
    // 不先规范化：保持被调函数体原样（多块的函数体不会先被并成一块）
    let mut pass = Inline::new().canonicalize(false);
    pass.table_mut().accept_regions("test");
    run(pass, &src)
}

#[test]
fn affine_body_inlined_into_affine_scope() {
    let out = inline("test.affine_scope", "affine");
    assert!(!out.contains("func.call"), "{out}");
}

#[test]
fn affine_body_not_inlined_outside_affine_scope() {
    let out = inline("test.multi", "affine");
    assert!(out.contains("func.call"), "{out}");
}

#[test]
fn multi_block_body_not_inlined_into_single_block() {
    let out = inline("test.exec", "blocks");
    assert!(out.contains("func.call"), "{out}");
}

#[test]
fn multi_block_body_inlined_into_multi_block_region() {
    let out = inline("test.multi", "blocks");
    assert!(!out.contains("func.call"), "{out}");
}
