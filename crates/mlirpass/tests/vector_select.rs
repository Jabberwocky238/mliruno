//! 128 位向量的选指令（`llvm_to_aarch64/vec.rs`、`llvm_to_x86/vec.rs`）：每条规则、每种道宽选出哪些指令，两个目标各记一份
//! （`vector_select/*.txt`，一行一个用例：名字、选出的 op 依次排开；选不出来的记"不支持"）。同一个 op 有几条规则时
//! （shufflevector、bitcast、zext / sext），用例钉住选中的是哪条。
#![cfg(all(feature = "dialect-aarch64", feature = "dialect-x86"))]

use mlircontext::StaticSingleAssignment;
use std::fmt::Write as _;

use mlircontext::Context;
use mlirformat::dialects::{aarch64::Aarch64, x86::{Bits64, X86}};
use mlirformat::{dialect, Dialects};
use mlirpass::{Behaviors, LlvmToAarch64, LlvmToX86, Pass, PassCx, PassManager};

/// 一个用例：名字与函数体（`%p` / `%q` / `%o` 是指针，`%s` 是 i64，`%b` 是 i1）
struct Case {
    name: String,
    body: String,
}

impl Case {
    /// `args` 个 `from` 类型的源（`%0`、`%1` …，从 `%p` / `%q` 读），`text` 算出 `%r`，按 `to` 类型写到 `%o`
    fn new(name: impl Into<String>, args: usize, from: &str, text: &str, to: &str) -> Self {
        let mut body = String::new();
        for (i, p) in ["%p", "%q", "%o"].iter().enumerate().take(args) {
            writeln!(body, "  %v{i} = llvm.load {p} : !llvm.ptr -> {from}").unwrap();
        }
        writeln!(body, "{text}\n  llvm.store %r, %o : {to}, !llvm.ptr").unwrap();
        Self { name: name.into(), body }
    }

    /// 整个模块
    fn ir(&self) -> String {
        format!("module {{\n  llvm.func @f(%p: !llvm.ptr, %q: !llvm.ptr, %o: !llvm.ptr, %s: i64, %b: i1) {{\n{}  llvm.return\n  }}\n}}\n", self.body)
    }
}

/// 整数道的整向量
const INTS: [(u32, u32); 4] = [(8, 16), (16, 8), (32, 4), (64, 2)];
/// 浮点道的整向量
const FLOATS: [(u32, u32); 2] = [(32, 4), (64, 2)];

fn list(xs: impl IntoIterator<Item = i64>) -> String {
    xs.into_iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ")
}

/// 两个源逐道比较的掩码 `%m`：小于；64 位道比相等（SSE2 没有 64 位的大小比较）
fn mask(ty: &str, n: u32) -> String {
    let predicate = if n == 2 { 0 } else { 2 };
    format!("  %m = \"llvm.icmp\"(%v0, %v1) <{{predicate = {predicate} : i64}}> : ({ty}, {ty}) -> vector<{n}xi1>\n")
}

fn arith(out: &mut Vec<Case>) {
    for (w, n) in INTS {
        let ty = format!("vector<{n}xi{w}>");
        for op in ["add", "sub", "mul", "and", "or", "xor", "shl", "lshr", "ashr"] {
            out.push(Case::new(format!("{op} {ty}"), 2, &ty, &format!("  %r = llvm.{op} %v0, %v1 : {ty}"), &ty));
        }
        for op in ["shl", "lshr", "ashr"] {
            let text = format!("  %k = llvm.mlir.constant(dense<3> : {ty}) : {ty}\n  %r = llvm.{op} %v0, %k : {ty}");
            out.push(Case::new(format!("{op} 常量 {ty}"), 1, &ty, &text, &ty));
        }
        for op in ["smax", "smin", "umax", "umin"] {
            out.push(Case::new(format!("{op} {ty}"), 2, &ty, &format!("  %r = \"llvm.intr.{op}\"(%v0, %v1) : ({ty}, {ty}) -> {ty}"), &ty));
        }
        for op in ["add", "mul", "and", "or", "xor", "smax", "smin", "umax", "umin"] {
            out.push(Case::new(format!("reduce.{op} {ty}"), 1, &ty, &format!("  %r = \"llvm.intr.vector.reduce.{op}\"(%v0) : ({ty}) -> i{w}"), &format!("i{w}")));
        }
        for op in ["and", "or", "xor", "add", "umax"] {
            let text = format!("{}  %x = \"llvm.intr.vector.reduce.{op}\"(%m) : (vector<{n}xi1>) -> i1\n  %r = llvm.zext %x : i1 to i64", mask(&ty, n));
            out.push(Case::new(format!("reduce.{op} vector<{n}xi1>"), 2, &ty, &text, "i64"));
        }
    }
    for (w, n) in FLOATS {
        let ty = format!("vector<{n}xf{w}>");
        for op in ["fadd", "fsub", "fmul", "fdiv"] {
            out.push(Case::new(format!("{op} {ty}"), 2, &ty, &format!("  %r = llvm.{op} %v0, %v1 : {ty}"), &ty));
        }
        out.push(Case::new(format!("fneg {ty}"), 1, &ty, &format!("  %r = llvm.fneg %v0 : {ty}"), &ty));
    }
    for ty in ["f32", "f64", "vector<4xf32>", "vector<2xf64>"] {
        out.push(Case::new(format!("fmuladd {ty}"), 3, ty, &format!("  %r = \"llvm.intr.fmuladd\"(%v0, %v1, %v2) : ({ty}, {ty}, {ty}) -> {ty}"), ty));
    }
}

/// 与算出操作数的指令合成一条的（aarch64 的 usra / ssra、mla / mls、按道乘、饱和转换；x86 不合成）
fn fused(out: &mut Vec<Case>) {
    for (w, n) in INTS {
        let ty = format!("vector<{n}xi{w}>");
        for op in ["lshr", "ashr"] {
            let text = format!("  %k = llvm.mlir.constant(dense<3> : {ty}) : {ty}\n  %x = llvm.{op} %v0, %k : {ty}\n  %r = llvm.add %x, %v1 : {ty}");
            out.push(Case::new(format!("add + {op} 常量 {ty}"), 2, &ty, &text, &ty));
        }
        for (name, sum) in [("add 乘积在左", "add %x, %v2"), ("add 乘积在右", "add %v2, %x"), ("sub 减乘积", "sub %v2, %x"), ("sub 乘积作被减数", "sub %x, %v2")] {
            let text = format!("  %x = llvm.mul %v0, %v1 : {ty}\n  %r = llvm.{sum} : {ty}");
            out.push(Case::new(format!("{name} {ty}"), 3, &ty, &text, &ty));
        }
    }
    for (w, n) in FLOATS {
        let ty = format!("vector<{n}xf{w}>");
        let ones = list((0..n).map(|_| 1));
        for (name, args) in [("fmul 铺满的一道在右", "%v0, %x"), ("fmul 铺满的一道在左", "%x, %v0"), ("fmul 两边都是铺满的一道", "%x, %x")] {
            let text = format!("  %x = llvm.shufflevector %v1, %v1 [{ones}] : {ty}\n  %r = llvm.fmul {args} : {ty}");
            out.push(Case::new(format!("{name} {ty}"), 2, &ty, &text, &ty));
        }
    }
    let text = "  %lo = llvm.mlir.constant(dense<-9.2233720368547758E+18> : vector<2xf64>) : vector<2xf64>
  %hi = llvm.mlir.constant(dense<9.2233720368547758E+18> : vector<2xf64>) : vector<2xf64>
  %min = llvm.mlir.constant(dense<-9223372036854775808> : vector<2xi64>) : vector<2xi64>
  %max = llvm.mlir.constant(dense<9223372036854775807> : vector<2xi64>) : vector<2xi64>
  %z = llvm.mlir.constant(dense<0> : vector<2xi64>) : vector<2xi64>
  %c = llvm.fptosi %v0 : vector<2xf64> to vector<2xi64>
  %under = llvm.fcmp \"olt\" %v0, %lo : vector<2xf64>
  %over = llvm.fcmp \"oge\" %v0, %hi : vector<2xf64>
  %nan = llvm.fcmp \"uno\" %v0, %v0 : vector<2xf64>
  %s1 = llvm.select %under, %min, %c : vector<2xi1>, vector<2xi64>
  %s2 = llvm.select %over, %max, %s1 : vector<2xi1>, vector<2xi64>
  %r = llvm.select %nan, %z, %s2 : vector<2xi1>, vector<2xi64>";
    out.push(Case::new("select 饱和转换", 1, "vector<2xf64>", text, "vector<2xi64>"));
}

fn masks(out: &mut Vec<Case>) {
    for (w, n) in INTS {
        let ty = format!("vector<{n}xi{w}>");
        let m = mask(&ty, n);
        for op in ["sext", "zext"] {
            out.push(Case::new(format!("{op} vector<{n}xi1>"), 2, &ty, &format!("{m}  %r = llvm.{op} %m : vector<{n}xi1> to {ty}"), &ty));
        }
        out.push(Case::new(format!("select {ty}"), 2, &ty, &format!("{m}  %r = llvm.select %m, %v0, %v1 : vector<{n}xi1>, {ty}"), &ty));
        out.push(Case::new(format!("select 标量条件 {ty}"), 2, &ty, &format!("  %r = llvm.select %b, %v0, %v1 : i1, {ty}"), &ty));
        out.push(Case::new(format!("bitcast vector<{n}xi1>"), 2, &ty, &format!("{m}  %x = llvm.bitcast %m : vector<{n}xi1> to i{n}\n  %r = llvm.zext %x : i{n} to i64"), "i64"));
        let bits = (0..n).map(|i| if i % 3 == 0 { "true" } else { "false" }).collect::<Vec<_>>().join(", ");
        let text = format!("  %m = llvm.mlir.constant(dense<[{bits}]> : vector<{n}xi1>) : vector<{n}xi1>\n  %r = llvm.select %m, %v0, %v1 : vector<{n}xi1>, {ty}");
        out.push(Case::new(format!("constant vector<{n}xi1>"), 2, &ty, &text, &ty));
    }
}

fn consts(out: &mut Vec<Case>) {
    for (w, n) in INTS {
        let ty = format!("vector<{n}xi{w}>");
        for (name, xs) in [("各道不同", list((1..=i64::from(n)).map(|k| k * 7))), ("各道相同", String::from("7"))] {
            let body = if xs.contains(',') { format!("[{xs}]") } else { xs };
            out.push(Case::new(format!("constant {name} {ty}"), 0, &ty, &format!("  %r = llvm.mlir.constant(dense<{body}> : {ty}) : {ty}"), &ty));
        }
        for op in ["zero", "undef", "poison"] {
            out.push(Case::new(format!("{op} {ty}"), 0, &ty, &format!("  %r = llvm.mlir.{op} : {ty}"), &ty));
        }
    }
    for (w, n) in FLOATS {
        let ty = format!("vector<{n}xf{w}>");
        out.push(Case::new(format!("constant {ty}"), 0, &ty, &format!("  %r = llvm.mlir.constant(dense<1.5> : {ty}) : {ty}"), &ty));
    }
}

fn lanes(out: &mut Vec<Case>) {
    for (elem, n) in [("i8", 16u32), ("i16", 8), ("i32", 4), ("i64", 2), ("f32", 4), ("f64", 2)] {
        let ty = format!("vector<{n}x{elem}>");
        for i in [0, n - 1, n] {
            let k = format!("  %i = llvm.mlir.constant({i} : i32) : i32\n");
            out.push(Case::new(format!("extractelement {i} {ty}"), 1, &ty, &format!("{k}  %r = llvm.extractelement %v0[%i : i32] : {ty}"), elem));
            let text = format!("{k}  %x = llvm.load %q : !llvm.ptr -> {elem}\n  %r = llvm.insertelement %x, %v0[%i : i32] : {ty}");
            out.push(Case::new(format!("insertelement {i} {ty}"), 1, &ty, &text, &ty));
        }
        let zeros = list((0..n).map(|_| 0));
        let text = format!("  %i = llvm.mlir.constant(0 : i32) : i32\n  %x = llvm.load %p : !llvm.ptr -> {elem}\n  %u = llvm.mlir.poison : {ty}\n  %y = llvm.insertelement %x, %u[%i : i32] : {ty}\n  %r = llvm.shufflevector %y, %u [{zeros}] : {ty}");
        out.push(Case::new(format!("铺满 {ty}"), 0, &ty, &text, &ty));
    }
}

/// 同一个 op 有几条规则：shufflevector、bitcast、zext / sext、trunc
fn ordered(out: &mut Vec<Case>) {
    for (elem, n) in [("i8", 16i64), ("i16", 8), ("i32", 4), ("i64", 2), ("f32", 4), ("f64", 2)] {
        let ty = format!("vector<{n}x{elem}>");
        let half = format!("vector<{}x{elem}>", n / 2);
        let shuffles: [(&str, Vec<i64>); 11] = [
            ("恒等", (0..n).collect()),
            ("全取一道", vec![1; n as usize]),
            ("全取一道、有不定", (0..n).map(|i| if i == 0 { -1 } else { 1 }).collect()),
            ("偶数道", (0..n).map(|i| 2 * i).collect()),
            ("奇数道", (0..n).map(|i| 2 * i + 1).collect()),
            ("低半交错", (0..n).map(|i| if i % 2 == 0 { i / 2 } else { n + i / 2 }).collect()),
            ("低半拼接", (0..n).map(|i| if i < n / 2 { i } else { n / 2 + i }).collect()),
            ("高半挪低", (0..n).map(|i| if i < n / 2 { n / 2 + i } else { -1 }).collect()),
            ("错开一道", (1..=n).collect()),
            ("倒序", (0..n).rev().collect()),
            ("换一道", (0..n).map(|i| if i == n - 1 { n } else { i }).collect()),
        ];
        for (name, m) in &shuffles {
            out.push(Case::new(format!("shufflevector {name} {ty}"), 2, &ty, &format!("  %r = llvm.shufflevector %v0, %v1 [{}] : {ty}", list(m.iter().copied())), &ty));
        }
        for (name, from) in [("取低半", 0), ("取高半", n / 2), ("取第二个源的低半", n), ("取中间", n / 4)] {
            let m = list((0..n / 2).map(|i| from + i));
            out.push(Case::new(format!("shufflevector {name} {ty}"), 2, &ty, &format!("  %r = llvm.shufflevector %v0, %v1 [{m}] : {ty}"), &half));
        }
        out.push(Case::new(format!("shufflevector 两半拼成 {ty}"), 2, &half, &format!("  %r = llvm.shufflevector %v0, %v1 [{}] : {half}", list(0..n)), &ty));
    }
    for (from, to) in [
        ("vector<16xi8>", "vector<4xi32>"),
        ("vector<2xi64>", "vector<4xf32>"),
        ("vector<2xf64>", "vector<8xi16>"),
        ("vector<8xi8>", "i64"),
        ("i64", "vector<2xi32>"),
        ("vector<4xi16>", "f64"),
        ("vector<2xi32>", "vector<8xi8>"),
        ("i128", "vector<4xi32>"),
        ("vector<16xi8>", "i128"),
    ] {
        out.push(Case::new(format!("bitcast {from} → {to}"), 1, from, &format!("  %r = llvm.bitcast %v0 : {from} to {to}"), to));
    }
    for (w, to) in [(8u32, 16u32), (8, 32), (8, 64), (16, 32), (16, 64), (32, 64)] {
        let n = 128 / to;
        let (narrow, wide) = (format!("vector<{n}xi{w}>"), format!("vector<{n}xi{to}>"));
        for op in ["zext", "sext"] {
            out.push(Case::new(format!("{op} {narrow} → {wide}"), 1, &narrow, &format!("  %r = llvm.{op} %v0 : {narrow} to {wide}"), &wide));
            // 取整向量的高半再加宽：aarch64 有另一条规则（ushll2 / sshll2）
            if to == 2 * w {
                let full = format!("vector<{}xi{w}>", 2 * n);
                let m = list((n..2 * n).map(i64::from));
                let text = format!("  %h = llvm.shufflevector %v0, %v0 [{m}] : {full}\n  %r = llvm.{op} %h : {narrow} to {wide}");
                out.push(Case::new(format!("{op} 高半 {full} → {wide}"), 1, &full, &text, &wide));
            }
        }
        out.push(Case::new(format!("trunc {wide} → {narrow}"), 1, &wide, &format!("  %r = llvm.trunc %v0 : {wide} to {narrow}"), &narrow));
    }
}

fn converts(out: &mut Vec<Case>) {
    for (f, n) in FLOATS {
        let float = format!("vector<{n}xf{f}>");
        for w in [8, 16, 32, 64] {
            let int = format!("vector<{n}xi{w}>");
            for op in ["sitofp", "uitofp"] {
                out.push(Case::new(format!("{op} {int} → {float}"), 1, &int, &format!("  %r = llvm.{op} %v0 : {int} to {float}"), &float));
            }
            for op in ["fptosi", "fptoui"] {
                out.push(Case::new(format!("{op} {float} → {int}"), 1, &float, &format!("  %r = llvm.{op} %v0 : {float} to {int}"), &int));
            }
        }
    }
}

/// 全部用例选出的 op 依次排开（去掉方言名，搬参数与返回的也在内；选不出来为"不支持"），与记下的逐行比；不同时报出是哪几行
fn check<P: Pass<functable::MultiThreadExecutor> + 'static>(dialect: &str, expected: &str, pass: impl Fn() -> P) {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Func));
    ds.add(dialect!(Llvm));
    ds.add(Aarch64::default());
    ds.add(X86::<Bits64>::default());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = functable::MultiThreadExecutor::from(std::num::NonZeroUsize::MIN);
    let op = |l: &str| {
        // 结果名之后（没有结果就是行首）的 op 名，通用写法带引号
        let l = l.trim_start();
        let op = if l.starts_with('%') { l.split_once(" = ")?.1 } else { l }.trim_start_matches('"');
        op.strip_prefix(dialect)?.split(|c: char| !c.is_alphanumeric() && c != '_').next().map(String::from)
    };
    let mut cases = Vec::new();
    for add in [arith, fused, masks, consts, lanes, ordered, converts] {
        add(&mut cases);
    }
    let (mut got, mut full) = (Vec::with_capacity(cases.len()), String::new());
    for c in &cases {
        let ir = c.ir();
        let mut cfg = ds.parse((&exec, &ctx), &ir).unwrap_or_else(|e| panic!("{}：{e:?}\n{ir}", c.name));
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        let ops = match PassManager::new().add(pass()).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa) {
            Ok(_) => {
                let out = ds.print((&exec, &ctx), &ssa, false);
                writeln!(full, "=== {dialect} {}\n{out}", c.name).unwrap();
                out.lines().filter_map(op).collect::<Vec<_>>().join(" ")
            }
            Err(_) => String::from("不支持"),
        };
        got.push(format!("{}: {ops}", c.name));
    }
    // 全文留给逐字对比用（`--nocapture`）
    println!("{full}");
    let want: Vec<&str> = expected.lines().collect();
    let diff: Vec<String> = (0..got.len().max(want.len()))
        .filter(|&i| got.get(i).map(String::as_str) != want.get(i).copied())
        .map(|i| format!("- {}\n+ {}", want.get(i).unwrap_or(&""), got.get(i).map_or("", |s| s)))
        .collect();
    assert!(diff.is_empty(), "{dialect} 有 {} 个用例变了：\n{}", diff.len(), diff.join("\n"));
}

#[test]
fn aarch64_picks_the_recorded_instructions() {
    check("aarch64.", include_str!("vector_select/aarch64.txt"), LlvmToAarch64::new);
}

#[test]
fn x86_picks_the_recorded_instructions() {
    check("x86.", include_str!("vector_select/x86.txt"), LlvmToX86::new);
}
