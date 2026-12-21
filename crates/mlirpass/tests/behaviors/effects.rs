//! trait 位 NoMemoryEffect / HasRecursiveMemoryEffects：经 canonicalize 检验——没有副作用的死 op 才删。
//! 每个用例一个检验点。

use mlirpass::Canonicalize;

use crate::run;

fn canon(body: &str) -> String {
    run(Canonicalize::new(), &format!("func.func @f(%x: i32) {{\n{body}\n  return\n}}\n"))
}

#[test]
fn no_memory_effect_dead_op_erased() {
    let out = canon("  %0 = test.cond %x : i32");
    assert!(!out.contains("test.cond"), "{out}");
}

#[test]
fn unknown_effects_dead_op_kept() {
    let out = canon("  %0 = test.load %x : i32");
    assert!(out.contains("test.load"), "{out}");
}

#[test]
fn recursive_effects_pure_body_erased() {
    let out = canon("  test.recursive {\n    %0 = test.cond %x : i32\n  }");
    assert!(!out.contains("test.recursive"), "{out}");
}

#[test]
fn recursive_effects_impure_body_kept() {
    let out = canon("  test.recursive {\n    %0 = test.load %x : i32\n  }");
    assert!(out.contains("test.recursive"), "{out}");
}

#[test]
fn region_op_without_effect_bits_kept() {
    let out = canon("  test.exec {\n    %0 = test.cond %x : i32\n  }");
    assert!(out.contains("test.exec"), "{out}");
}
