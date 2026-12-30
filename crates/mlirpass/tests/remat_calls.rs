//! 常量重做（分配前）：同一块里多次使用的常量，每过一次调用重装一次，两次调用之间的各处用处共用一份；没有调用时只有原来那一份。
#![cfg(feature = "dialect-aarch64")]

use mlircontext::StaticSingleAssignment;
use std::num::NonZeroUsize;

use functable::MultiThreadExecutor;
use mlircontext::Context;
use mlirformat::{Dialects, dialect};
use mlirpass::{Aarch64RegAlloc, Behaviors, PassCx, PassManager};

/// 只用调用线程的执行器
fn one_thread() -> MultiThreadExecutor {
    MultiThreadExecutor::from(NonZeroUsize::MIN)
}

const CALL: &str = "    %c = aarch64.bl @g implicit(%arg0) : !aarch64.x<0> -> !aarch64.x<30>\n";

/// 分配后常量 4660 装了几次；`body` 里 `USE` 是一处使用，`CALL` 是一次调用
fn loads(body: &[&str]) -> usize {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Func));
    ds.add(mlirformat::dialects::aarch64::Aarch64::default());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let mut text = String::from("module {\n  func.func private @f(%arg0: !aarch64.x<0>, %arg1: !aarch64.x<30>) {\n    %s0 = aarch64.add_imm %arg0, 0 : !aarch64.x<0> -> !aarch64.x\n    %k = aarch64.movz [imm16 = 4660, hw = 0] : -> !aarch64.x\n");
    let mut n = 0;
    for part in body {
        if *part == "CALL" {
            text += &CALL.replace("%c", &format!("%c{n}_{}", text.len()));
        } else {
            text += &format!("    %s{} = aarch64.add_shift %s{n}, %k [shift = 0, amount = 0] : !aarch64.x, !aarch64.x -> !aarch64.x\n", n + 1);
            n += 1;
        }
    }
    text += &format!("    %r = aarch64.add_imm %s{n}, 0 : !aarch64.x -> !aarch64.x<0>\n    aarch64.ret %arg1 implicit(%r) : !aarch64.x<30>, !aarch64.x<0>\n  }}\n}}\n");
    let mut cfg = ds.parse((&one_thread(), &ctx), &text).unwrap_or_else(|e| panic!("{e}\n{text}"));
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(Aarch64RegAlloc::new()).run((&one_thread(), PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap_or_else(|e| panic!("{e}\n{text}"));
    let out = ds.print((&one_thread(), &ctx), &ssa, false);
    out.matches("aarch64.movz").count()
}

#[test]
fn reloaded_once_after_each_call() {
    assert_eq!(loads(&["USE", "USE", "CALL", "USE", "USE"]), 2);
    assert_eq!(loads(&["USE", "CALL", "USE", "USE", "CALL", "USE", "USE", "USE"]), 3);
    // 接连两次调用之间没有用处：不装
    assert_eq!(loads(&["USE", "CALL", "CALL", "USE", "USE"]), 2);
}

#[test]
fn kept_without_calls() {
    assert_eq!(loads(&["USE", "USE", "USE"]), 1);
    // 调用之后没有用处
    assert_eq!(loads(&["USE", "USE", "CALL"]), 1);
}
