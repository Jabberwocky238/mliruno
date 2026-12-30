//! `uno-opt` 认得 dlti 方言：数据布局 `dlti.dl_spec` 要解析成结构，不能当原文留着——那样各处查不到它，会按缺省布局
//! （小端、64 位指针）静默编错。方言由工具自己登记，所以跑编出来的 `uno-opt`，不在测试里另建一份登记表。
#![cfg(not(miri))]

use std::io::Write;
use std::process::{Command, Output, Stdio};

/// 从标准输入喂 `src` 给 `uno-opt`
fn uno_opt(args: &[&str], src: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_uno-opt"))
        .args(args)
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn uno-opt");
    child.stdin.take().expect("stdin is piped").write_all(src.as_bytes()).expect("write stdin");
    child.wait_with_output().expect("wait for uno-opt")
}

fn accepts(args: &[&str], src: &str) -> String {
    let out = uno_opt(args, src);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).expect("utf-8 output")
}

fn rejects(args: &[&str], src: &str, message: &str) {
    let out = uno_opt(args, src);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "应当报错，却输出了：{}", String::from_utf8_lossy(&out.stdout));
    assert!(err.contains(message), "报错里没有 `{message}`：{err}");
}

/// 写 i32、读回它的第一个字节
fn first_byte(entry: &str) -> String {
    let src = format!(
        r#"module attributes {{dlti.dl_spec = #dlti.dl_spec<{entry}>}} {{
  llvm.func @f(%v: i32) -> i8 {{
    %one = llvm.mlir.constant(1 : i32) : i32
    %p = llvm.alloca %one x i32 : (i32) -> !llvm.ptr
    llvm.store %v, %p : i32, !llvm.ptr
    %r = llvm.load %p : !llvm.ptr -> i8
    llvm.return %r : i8
  }}
}}
"#
    );
    accepts(&["--mem2reg"], &src)
}

/// 大端的第一个字节是最高字节，要先右移 24 位；两种写法一样
#[test]
fn big_endian_takes_the_high_byte() {
    for entry in [r#""dlti.endianness" = "big""#, r#"#dlti.dl_entry<"dlti.endianness", "big">"#] {
        let got = first_byte(entry);
        assert!(got.contains("llvm.mlir.constant(24 : i32)") && got.contains("llvm.lshr"), "{got}");
        assert!(got.contains(r#"#dlti.dl_spec<"dlti.endianness" = "big">"#), "打印成规范写法：{got}");
    }
}

/// 小端的第一个字节是最低字节，不移位
#[test]
fn little_endian_takes_the_low_byte() {
    let got = first_byte(r#""dlti.endianness" = "little""#);
    assert!(got.contains("llvm.trunc") && !got.contains("llvm.lshr"), "{got}");
}

/// 括号里不是合法的布局项：报错，不当原文收下
#[test]
fn malformed_spec_is_an_error() {
    rejects(&[], "module attributes {dlti.dl_spec = #dlti.dl_spec<!!!garbage>} {}\n", "error:");
    rejects(&[], "module attributes {dlti.dl_spec = #dlti.dl_spec<\"dlti.endianness\" \"big\">} {}\n", "expected '='");
}

/// 布局写指针 32 位：`ptrtoaddr` 出 i32 通过，出 i64 报错
#[test]
fn pointer_width_comes_from_the_spec() {
    let src = |int: &str| {
        format!(
            r#"module attributes {{dlti.dl_spec = #dlti.dl_spec<!llvm.ptr = dense<[32, 32, 64]> : vector<3xi64>>}} {{
  llvm.func @f(%p: !llvm.ptr) {{
    %0 = llvm.ptrtoaddr %p : !llvm.ptr to {int}
    llvm.return
  }}
}}
"#
        )
    };
    accepts(&["--verify"], &src("i32"));
    rejects(&["--verify"], &src("i64"), "must match the pointer bitwidth (32) specified in the datalayout");
}
