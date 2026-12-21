//! trait 位 SymbolTable：经 symbol-dce 检验——嵌套的符号表里没人用的私有符号才删。每个用例一个检验点。

use mlirpass::SymbolDce;

use crate::run;

fn dce(op: &str) -> String {
    let src = format!("module {{\n  {op} {{\n    func.func private @dead() {{\n      return\n    }}\n  }}\n}}\n");
    run(SymbolDce::new(), &src)
}

#[test]
fn nested_symbol_table_dead_symbol_erased() {
    let out = dce("test.symtab");
    assert!(!out.contains("@dead"), "{out}");
}

#[test]
fn non_symbol_table_region_untouched() {
    let out = dce("test.exec");
    assert!(out.contains("@dead"), "{out}");
}
