//! trait 位 AutomaticAllocationScope / ReturnLike：经 promote-buffers-to-stack 检验——分配所在的 op 是栈分配作用域、
//! 且缓冲区不经返回类终结符传出去，才换成 alloca。每个用例一个检验点。

use mlirpass::PromoteBuffersToStack;

use crate::run;

/// `op` 的 region 里分配一块缓冲区，交给 `user`
fn promote(op: &str, user: &str) -> String {
    let src = format!("func.func @f() {{\n  {op} {{\n    %m = memref.alloc() : memref<4xi32>\n    {user} %m : memref<4xi32>\n  }}\n  return\n}}\n");
    run(PromoteBuffersToStack::new(), &src)
}

#[test]
fn allocation_scope_promotes() {
    let out = promote("test.scope", "test.use");
    assert!(out.contains("memref.alloca") && !out.contains("memref.alloc()"), "{out}");
}

#[test]
fn without_allocation_scope_not_promoted() {
    let out = promote("test.exec", "test.use");
    assert!(out.contains("memref.alloc()") && !out.contains("memref.alloca"), "{out}");
}

#[test]
fn returned_through_return_like_not_promoted() {
    let out = promote("test.scope", "test.ret");
    assert!(out.contains("memref.alloc()") && !out.contains("memref.alloca"), "{out}");
}
