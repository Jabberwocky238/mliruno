//! 机器方言（选指令之后）的 llvm-licm：循环里有调用时不提循环不变量。
//!
//! 提出去的值要跨过循环里的调用活着，只能占被调用者保存的寄存器，占满了就把循环携带的值溢出到栈上、每圈存取。
//! 调用声明了访存（读写任意内存）之后不再算"访存不明"，要按"有不指明地址的写"认出来。正例证明没有调用时照提。
#![cfg(feature = "dialect-aarch64")]

use mlircontext::StaticSingleAssignment;
use mlircontext::Context;
use mlirformat::{dialect, Dialects};
use mlirpass::{Behaviors, LoopHoist, PassCx, PassManager, P64};

fn run(ir: &str) -> String {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Func));
    ds.add(mlirformat::dialects::aarch64::Aarch64::default());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = functable::MultiThreadExecutor::default();
    let mut cfg = ds.parse((&exec, &ctx), ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(LoopHoist::<P64>::new()).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    ds.print((&exec, &ctx), &ssa, false)
}

/// 循环体：不变的 `add_imm %0, 3`，`call` 为真时循环里再调用一次 `@g`
fn looped(call: bool) -> String {
    let bl = if call { "    %c = aarch64.bl @g implicit(%arg0) : !aarch64.x<0> -> !aarch64.x<30>\n" } else { "" };
    format!(
        r#"module {{
  func.func private @f(%arg0: !aarch64.x<0>, %arg1: !aarch64.x<30>) {{
    %0 = aarch64.add_imm %arg0, 0 : !aarch64.x<0> -> !aarch64.x
    aarch64.b ^bb1(%0 : !aarch64.x)
  ^bb1(%i: !aarch64.x):
    %k = aarch64.add_imm %0, 3 : !aarch64.x -> !aarch64.x
{bl}    %n = aarch64.add_shift %i, %k [shift = 0, amount = 0] : !aarch64.x, !aarch64.x -> !aarch64.x
    aarch64.cbnz %n wide, ^bb1(%n : !aarch64.x), ^bb2 : !aarch64.x
  ^bb2:
    aarch64.ret %arg1 : !aarch64.x<30>
  }}
}}
"#
    )
}

/// `add_imm %0, 3` 是否在循环头之前（前置块里）
fn hoisted(out: &str) -> bool {
    let k = out.find("aarch64.add_imm %0, 3").expect(out);
    let header = out.find("^bb1(").expect(out);
    k < header
}

/// 反例：循环里有调用，不变量留在循环里
#[test]
fn invariant_stays_in_loop_with_call() {
    let out = run(&looped(true));
    assert!(!hoisted(&out), "{out}");
}

/// 正例：循环里没有调用，不变量提到前置块
#[test]
fn invariant_hoisted_without_call() {
    let out = run(&looped(false));
    assert!(hoisted(&out), "{out}");
}
