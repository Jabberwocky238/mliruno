//! aarch64 选指令里 aarch64 自己的规则（`llvm_to_aarch64/`），连同规则表的延后（`RuleTable::defer`）：链上的 op
//! 先不转换、由吃掉它的规则一起选。
#![cfg(feature = "dialect-aarch64")]

use mlircontext::StaticSingleAssignment;
use std::num::NonZeroUsize;

use functable::MultiThreadExecutor;
use mlircontext::Context;
use mlirformat::{dialect, Dialects};
use mlirpass::{Behaviors, LlvmToAarch64, PassCx, PassManager};

/// 只用调用线程的执行器
fn one_thread() -> MultiThreadExecutor {
    MultiThreadExecutor::from(NonZeroUsize::MIN)
}

fn select(ir: &str) -> String {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Llvm));
    ds.add(mlirformat::dialects::aarch64::Aarch64::default());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = functable::MultiThreadExecutor::default();
    let mut cfg = ds.parse((&exec, &ctx), ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(LlvmToAarch64::new()).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    ds.print((&exec, &ctx), &ssa, false)
}

/// `((x ^ y) & m) ^ y`；`m` 为 `None` 时掩码是常量 0xff；`reuse` 时内层 `xor` 还另有用处（加到结果上）
fn merge(m_const: bool, reuse: bool) -> String {
    let m = if m_const { "%k" } else { "%m" };
    let (tail, ret) = if reuse { ("  %u = llvm.add %r, %t : i64\n", "%u") } else { ("", "%r") };
    format!(
        "module {{
  llvm.func @f(%x: i64, %y: i64, %m: i64) -> i64 {{
  %k = llvm.mlir.constant(255 : i64) : i64
  %t = llvm.xor %x, %y : i64
  %a = llvm.and %t, {m} : i64
  %r = llvm.xor %a, %y : i64
{tail}  llvm.return {ret} : i64
  }}
}}
"
    )
}

/// 正例：掩码合并选成 `and` + `bic` + `orr`，原来的两个 `eor` 都不出
#[test]
fn masked_merge_unfolds_to_bic() {
    let out = select(&merge(false, false));
    assert!(out.contains("aarch64.bic_shift"), "{out}");
    assert!(!out.contains("aarch64.eor"), "{out}");
}

/// 反例：掩码是常量，不展开（同 LLVM unfoldMaskedMerge）
#[test]
fn constant_mask_not_unfolded() {
    let out = select(&merge(true, false));
    assert!(!out.contains("aarch64.bic"), "{out}");
    assert!(out.contains("aarch64.eor"), "{out}");
}

/// 反例：内层 `xor` 还有别的用处，不算掩码合并；链上的 op 都不延后、照常各自转换（不残留没转换的 llvm op）
#[test]
fn shared_inner_xor_not_deferred() {
    let out = select(&merge(false, true));
    assert!(!out.contains("aarch64.bic"), "{out}");
    assert!(!out.contains("llvm.xor") && !out.contains("llvm.and"), "{out}");
}

/// `zext(a) * zext(b)`（源 `iN`）；`add` 时乘积再加 `%c`（让给乘加合成）
fn widen_mul(n: u32, add: bool) -> String {
    let (tail, ret) = if add { ("  %s = llvm.add %p, %c : i64\n", "%s") } else { ("", "%p") };
    format!(
        "module {{
  llvm.func @f(%a: i{n}, %b: i{n}, %c: i64) -> i64 {{
  %x = llvm.zext %a : i{n} to i64
  %y = llvm.zext %b : i{n} to i64
  %p = llvm.mul %x, %y : i64
{tail}  llvm.return {ret} : i64
  }}
}}
"
    )
}

/// 正例：两边是 `i32` 的零扩展，选成 `umaddl`（`umull`），两个 `zext` 不再单独出 `ubfm`
#[test]
fn zext_i32_mul_selects_umull() {
    let out = select(&widen_mul(32, false));
    assert!(out.contains("aarch64.umaddl"), "{out}");
    assert!(!out.contains("aarch64.ubfm"), "{out}");
}

/// 反例：源是 `i16`（低 32 位不等于零扩展值的约定不同），不用 `umull`；`zext` 照常转换、不残留
#[test]
fn zext_i16_mul_not_umull() {
    let out = select(&widen_mul(16, false));
    assert!(!out.contains("aarch64.umaddl"), "{out}");
    assert!(!out.contains("llvm.zext") && !out.contains("llvm.mul"), "{out}");
}

/// 反例：乘积只给同块一个 `add` 用，让给乘加合成（`madd`），不出 `umull`
#[test]
fn mul_feeding_add_left_to_madd() {
    let out = select(&widen_mul(32, true));
    assert!(!out.contains("aarch64.umaddl"), "{out}");
    assert!(out.contains("aarch64.madd"), "{out}");
}

/// `cond_br` 以 `icmp p, a, b` 与 `icmp q, c, d` 的 `and` 为条件（`zero` 时两边都和 0 比）
fn and_branch(p: u32, q: u32, zero: bool) -> String {
    let (b, d) = if zero { ("%z", "%z") } else { ("%b", "%d") };
    format!(
        "module {{
  llvm.func @f(%a: i64, %b: i64, %c: i64, %d: i64) -> i64 {{
  %z = llvm.mlir.constant(0 : i64) : i64
  %x = \"llvm.icmp\"(%a, {b}) <{{predicate = {p} : i64}}> : (i64, i64) -> i1
  %y = \"llvm.icmp\"(%c, {d}) <{{predicate = {q} : i64}}> : (i64, i64) -> i1
  %t = llvm.and %x, %y : i1
  \"llvm.cond_br\"(%t)[^bb1, ^bb2] <{{operandSegmentSizes = array<i32: 1, 0, 0>}}> : (i1) -> ()
^bb1:
  llvm.return %a : i64
^bb2:
  llvm.return %c : i64
  }}
}}
"
    )
}

/// 正例：两个一般比较之与给 `cond_br`：`cmp` + `ccmp`，`and`、比较不物化（没有 `cset`）
#[test]
fn compare_and_selects_ccmp_chain() {
    let out = select(&and_branch(2, 8, false));
    assert!(out.contains("aarch64.ccmp"), "{out}");
    assert!(!out.contains("aarch64.csinc") && !out.contains("llvm.and") && !out.contains("llvm.icmp"), "{out}");
}

/// 反例：两边都是和 0 比相等，照 LLVM 拆成两次跳转（`cbz`），不走 `ccmp` 链
#[test]
fn zero_tests_split_not_ccmp() {
    let out = select(&and_branch(0, 0, true));
    assert!(!out.contains("aarch64.ccmp"), "{out}");
    assert!(!out.contains("llvm.and") && !out.contains("llvm.icmp"), "{out}");
}

/// `switch i64 %a` 按 `ks` 分到各自的块（各返回一个常量），其余去 default
fn switch_on(ks: &[i64]) -> String {
    let n = ks.len();
    let vals = ks.iter().map(|k| k.to_string()).collect::<Vec<_>>().join(", ");
    let dests = (1..=n).map(|i| format!("^bb{i}")).collect::<Vec<_>>().join(", ");
    let segs = vec!["0"; n].join(", ");
    let blocks: String = (1..=n).map(|i| format!("^bb{i}:\n  %r{i} = llvm.mlir.constant({i} : i64) : i64\n  llvm.return %r{i} : i64\n")).collect();
    format!(
        "module {{
  llvm.func @f(%a: i64) -> i64 {{
  \"llvm.switch\"(%a)[^bb0, {dests}] <{{case_operand_segments = array<i32: {segs}>, case_values = dense<[{vals}]> : vector<{n}xi64>, operandSegmentSizes = array<i32: 1, 0, 0>}}> : (i64) -> ()
^bb0:
  llvm.return %a : i64
{blocks}  }}
}}
"
    )
}

/// 正例：5 个连续的 case，各去不同的块：查表（`br_table`）
#[test]
fn dense_switch_selects_jump_table() {
    let out = select(&switch_on(&[0, 1, 2, 3, 4]));
    assert!(out.contains("aarch64.br_table"), "{out}");
    assert!(!out.contains("llvm.switch"), "{out}");
}

/// 反例：case 稀疏（密度不到 40%），二分比较、不查表
#[test]
fn sparse_switch_not_jump_table() {
    let out = select(&switch_on(&[0, 100, 200, 300, 400]));
    assert!(!out.contains("aarch64.br_table"), "{out}");
    assert!(!out.contains("llvm.switch"), "{out}");
}

/// 反例：只有 3 个 case（少于 4 个不查表），哪怕连续
#[test]
fn few_cases_not_jump_table() {
    let out = select(&switch_on(&[0, 1, 2]));
    assert!(!out.contains("aarch64.br_table"), "{out}");
    assert!(!out.contains("llvm.switch"), "{out}");
}

/// 一个参数、一个结果的函数：`%r = <body>`（`body` 用 `%a`、`%b`，类型 `iN`）
fn unary_fn(n: u32, body: &str) -> String {
    format!(
        "module {{
  llvm.func @f(%a: i{n}, %b: i{n}) -> i{n} {{
  %r = {body}
  llvm.return %r : i{n}
  }}
}}
"
    )
}

/// 正例：`ctpop i64` 用 `cnt` + `addv`，不出 SWAR 展开（没有 0x5555… 掩码的 `and`）
#[test]
fn ctpop_selects_cnt() {
    let out = select(&unary_fn(64, "llvm.intr.ctpop(%a) : (i64) -> i64"));
    assert!(out.contains("aarch64.cnt_v"), "{out}");
    assert!(!out.contains("llvm.intr.ctpop") && !out.contains("6148914691236517205"), "{out}");
}

/// 正例：64 位无符号饱和加用 `adds` 的进位，不另比一次
#[test]
fn uadd_sat_i64_uses_adds_carry() {
    let out = select(&unary_fn(64, "llvm.intr.uadd.sat(%a, %b) : (i64, i64) -> i64"));
    assert!(out.contains("aarch64.adds_shift"), "{out}");
    assert!(!out.contains("aarch64.subs"), "{out}");
}

/// 正例：32 位无符号饱和减用 32 位的 `subs`
#[test]
fn usub_sat_i32_uses_subs_borrow() {
    let out = select(&unary_fn(32, "llvm.intr.usub.sat(%a, %b) : (i32, i32) -> i32"));
    assert!(out.contains("aarch64.subs_shift"), "{out}");
    // 公共规则先 `sub` 再比一次
    assert!(!out.contains("aarch64.sub_shift") && !out.contains("llvm.intr"), "{out}");
}

/// 反例：16 位的在 64 位里算准再夹，不用 `adds` 的进位
#[test]
fn uadd_sat_i16_not_adds_carry() {
    let out = select(&unary_fn(16, "llvm.intr.uadd.sat(%a, %b) : (i16, i16) -> i16"));
    assert!(!out.contains("aarch64.adds_shift"), "{out}");
    assert!(!out.contains("llvm.intr"), "{out}");
}

/// 正例：`i128` 加用 `adds` + `adc`
#[test]
fn i128_add_uses_adc() {
    let out = select(&unary_fn(128, "llvm.add %a, %b : i128"));
    assert!(out.contains("aarch64.adds_shift") && out.contains("aarch64.adc"), "{out}");
}

/// 正例：`i128` 减用 `subs` + `sbc`
#[test]
fn i128_sub_uses_sbc() {
    let out = select(&unary_fn(128, "llvm.sub %a, %b : i128"));
    assert!(out.contains("aarch64.subs_shift") && out.contains("aarch64.sbc"), "{out}");
}

/// 反例：64 位的加是一条 `add`，不带进位
#[test]
fn i64_add_no_carry() {
    let out = select(&unary_fn(64, "llvm.add %a, %b : i64"));
    assert!(!out.contains("aarch64.adc") && !out.contains("aarch64.adds_shift"), "{out}");
    assert!(!out.contains("llvm.add"), "{out}");
}

/// 正例：乘 5（2 的幂 + 1）拆成 `add x, x, x, lsl #2`，不出 `madd`
#[test]
fn mul_by_five_selects_add_shift() {
    let out = select(&unary_fn(64, "llvm.mul %a, %c5 : i64").replace("  %r =", "  %c5 = llvm.mlir.constant(5 : i64) : i64\n  %r ="));
    assert!(out.contains("aarch64.add_shift"), "{out}");
    assert!(!out.contains("aarch64.madd"), "{out}");
}

/// 反例：乘 11 拆不开，照常 `mul`（`madd` 加零寄存器）
#[test]
fn mul_by_eleven_stays_mul() {
    let out = select(&unary_fn(64, "llvm.mul %a, %c11 : i64").replace("  %r =", "  %c11 = llvm.mlir.constant(11 : i64) : i64\n  %r ="));
    assert!(out.contains("aarch64.madd"), "{out}");
    assert!(!out.contains("llvm.mul"), "{out}");
}

/// `n` 字节的 `memcpy`（`set` 时 memset 字节 0x41）
fn mem_fn(n: u64, set: bool) -> String {
    let call = if set {
        "  %v = llvm.mlir.constant(65 : i8) : i8\n  \"llvm.intr.memset\"(%d, %v, %n) <{isVolatile = false}> : (!llvm.ptr, i8, i64) -> ()".to_string()
    } else {
        "  \"llvm.intr.memcpy\"(%d, %s, %n) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i64) -> ()".to_string()
    };
    format!(
        "module {{
  llvm.func @f(%d: !llvm.ptr, %s: !llvm.ptr) {{
  %n = llvm.mlir.constant({n} : i64) : i64
{call}
  llvm.return
  }}
}}
"
    )
}

/// 正例：3 字节复制就地展开成两个重叠的 2 字节读写（`ldrh` / `strh`），不调库函数
#[test]
fn small_memcpy_uses_halfwords() {
    let out = select(&mem_fn(3, false));
    assert!(out.contains("aarch64.ldrh") && out.contains("aarch64.strh"), "{out}");
    assert!(!out.contains("memcpy"), "{out}");
}

/// 反例：9 字节按 8 字节字展开，不用窄读写
#[test]
fn word_memcpy_no_halfwords() {
    let out = select(&mem_fn(9, false));
    assert!(!out.contains("aarch64.ldrh") && !out.contains("aarch64.ldrb"), "{out}");
    assert!(!out.contains("llvm.intr.memcpy"), "{out}");
}

/// 正例：2 字节 memset 一次 `strh`
#[test]
fn small_memset_uses_halfword() {
    let out = select(&mem_fn(2, true));
    assert!(out.contains("aarch64.strh"), "{out}");
    assert!(!out.contains("memset"), "{out}");
}

/// 选指令后再跑 aarch64 窥孔
fn select_peephole(ir: &str) -> String {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Llvm));
    ds.add(dialect!(Func));
    ds.add(mlirformat::dialects::aarch64::Aarch64::default());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let exec = functable::MultiThreadExecutor::default();
    let mut cfg = ds.parse((&exec, &ctx), ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    PassManager::new().add(LlvmToAarch64::new()).add(mlirpass::Aarch64Peephole::new()).run((&exec, PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    ds.print((&exec, &ctx), &ssa, false)
}

/// `(a & 0xf0) <p> k` 的结果给 `cond_br`
fn and_branch_on(p: u32, k: i64) -> String {
    format!(
        "module {{
  llvm.func @f(%a: i64) -> i64 {{
  %m0 = llvm.mlir.constant(240 : i64) : i64
  %k = llvm.mlir.constant({k} : i64) : i64
  %m = llvm.and %a, %m0 : i64
  %c = \"llvm.icmp\"(%m, %k) <{{predicate = {p} : i64}}> : (i64, i64) -> i1
  \"llvm.cond_br\"(%c)[^bb1, ^bb2] <{{operandSegmentSizes = array<i32: 1, 0, 0>}}> : (i1) -> ()
^bb1:
  llvm.return %a : i64
^bb2:
  llvm.return %m : i64
  }}
}}
"
    )
}

/// 正例：`and` 后与 0 比相等、结果当值用（只看 Z）：窥孔合成 `ands`，不留 `cmp #0`
#[test]
fn and_then_cmp_zero_becomes_ands() {
    let out = select_peephole(
        "module {
  llvm.func @f(%a: i64) -> i1 {
  %m0 = llvm.mlir.constant(240 : i64) : i64
  %k = llvm.mlir.constant(0 : i64) : i64
  %m = llvm.and %a, %m0 : i64
  %c = \"llvm.icmp\"(%m, %k) <{predicate = 0 : i64}> : (i64, i64) -> i1
  llvm.return %c : i1
  }
}
",
    );
    assert!(out.contains("aarch64.ands_imm"), "{out}");
    assert!(!out.contains("aarch64.subs_imm") && !out.contains("aarch64.and_imm"), "{out}");
}

/// 正例：同样的比较只用来跳转时是 `and` + `cbz` / `cbnz`，不写标志；反例见 [`and_then_cmp_one_not_ands`]（与 1 比要 `cmp`）
#[test]
fn and_then_branch_on_zero_uses_cbz() {
    let out = select_peephole(&and_branch_on(0, 0));
    assert!(out.contains("aarch64.cb"), "{out}");
    assert!(!out.contains("aarch64.subs_imm") && !out.contains("aarch64.ands_imm"), "{out}");
}

/// 反例：与 1 比（不是与 0 比），`and` 与 `cmp` 照旧
#[test]
fn and_then_cmp_one_not_ands() {
    let out = select_peephole(&and_branch_on(0, 1));
    assert!(!out.contains("aarch64.ands_imm") && !out.contains("aarch64.cb"), "{out}");
    assert!(out.contains("aarch64.and_imm"), "{out}");
}

/// `load iN` 与常量 34 比相等（`load` 时读内存，否则比参数）
fn narrow_eq(load: bool) -> String {
    let (arg, val) = if load { ("%p: !llvm.ptr", "  %x = llvm.load %p : !llvm.ptr -> i8\n") } else { ("%x: i8", "") };
    format!(
        "module {{
  llvm.func @f({arg}) -> i1 {{
{val}  %k = llvm.mlir.constant(34 : i8) : i8
  %c = \"llvm.icmp\"(%x, %k) <{{predicate = 0 : i64}}> : (i8, i8) -> i1
  llvm.return %c : i1
  }}
}}
"
    )
}

/// 正例：读出的字节只作相等比较：直接符号扩展读出（`ldrsb`），32 位比，不另作符号扩展；反例见参数那条（没有读，要 `sxtb`）
#[test]
fn loaded_byte_compares_without_extend() {
    let out = select(&narrow_eq(true));
    assert!(out.contains("aarch64.ldrsb"), "{out}");
    assert!(!out.contains("aarch64.sbfm"), "{out}");
}

/// 反例：参数里的 `i8` 高位不定，比之前先 `sxtb`
#[test]
fn arg_byte_extends_before_compare() {
    let out = select(&narrow_eq(false));
    assert!(out.contains("aarch64.sbfm"), "{out}");
}

/// `llvm.call musttail`；`target` 是被调用者（`@g(` 或 `%f(`），`n` 个 i64 实参
fn must_tail(target: &str, n: usize, tail: &str) -> String {
    let args: Vec<String> = (0..n).map(|i| format!("%a{i}")).collect();
    let tys = vec!["i64"; n].join(", ");
    let params: Vec<String> = args.iter().map(|a| format!("{a}: i64")).collect();
    let (sig, open) = if target.starts_with('%') { (format!("!llvm.ptr, ({tys}) -> i64"), "%f") } else { (format!("({tys}) -> i64"), "@g") };
    format!(
        "module {{
  llvm.func @g({tys}) -> i64
  llvm.func @h({}, %f: !llvm.ptr) -> i64 {{
  %r = llvm.call musttail {open}({}) : {sig}
{tail}
  }}
}}
",
        params.join(", "),
        args.join(", ")
    )
}

/// 保证的尾调用：直接跳走，没有调用也没有返回；间接的经 x16
#[test]
fn musttail_becomes_jump() {
    let out = select(&must_tail("@g(", 4, "  llvm.return %r : i64"));
    assert!(out.contains("aarch64.tail_b ") && !out.contains("aarch64.bl ") && !out.contains("aarch64.ret"), "{out}");
    let out = select(&must_tail("%f(", 4, "  llvm.return %r : i64"));
    let jump = out.lines().find(|l| l.contains("aarch64.tail_br")).unwrap_or_else(|| panic!("{out}"));
    assert!(jump.contains("!aarch64.x<16>") && !out.contains("aarch64.blr") && !out.contains("aarch64.ret"), "{out}");
}

/// 反例：做不到保证的报错，不退成普通调用——实参要上栈；后面不是直接返回它的结果
#[test]
fn musttail_that_cannot_be_guaranteed_is_an_error() {
    for ir in [must_tail("@g(", 9, "  llvm.return %r : i64"), must_tail("@g(", 2, "  %s = llvm.add %r, %a0 : i64\n  llvm.return %s : i64"), must_tail("@g(", 2, "  llvm.return %a0 : i64")] {
        let r = std::panic::catch_unwind(|| select(&ir));
        assert!(r.is_err(), "{ir}");
    }
}

/// 两个对到一条指令的内建函数
#[test]
fn unary_intrinsics() {
    let f = |name: &str, ty: &str| {
        select(&format!("llvm.func @f(%a: {ty}) -> i32 {{\n  %r = llvm.call_intrinsic \"{name}\"(%a) : ({ty}) -> i32\n  llvm.return %r : i32\n}}\n"))
    };
    assert!(f("llvm.aarch64.fjcvtzs", "f64").contains("aarch64.fjcvtzs"));
    assert!(f("llvm.aarch64.neon.uaddlv.i32.v16i8", "vector<16xi8>").contains("aarch64.uaddlv_b"));
}

/// 尾调用按 `llvm.sret` 分配实参：放结果的地址进 x8，后面的实参从 x0 起；没有这个属性时它就是普通的首个实参
#[test]
fn musttail_sret_goes_to_x8() {
    let ir = |attr: &str| {
        format!(
            "module {{
  llvm.func @g(!llvm.ptr{attr}, i64)
  llvm.func @h(%p: !llvm.ptr{attr}, %n: i64) {{
  llvm.call musttail @g(%p, %n) : (!llvm.ptr{attr}, i64) -> ()
  llvm.return
  }}
}}
"
        )
    };
    let jump = |out: &str| out.lines().find(|l| l.contains("aarch64.tail_b ")).unwrap_or_else(|| panic!("{out}")).to_string();
    let j = jump(&select(&ir(" {llvm.sret = !llvm.array<9 x i64>}")));
    assert!(j.contains("!aarch64.x<8>") && j.contains("!aarch64.x<0>") && !j.contains("!aarch64.x<1>"), "{j}");
    let j = jump(&select(&ir("")));
    assert!(!j.contains("!aarch64.x<8>") && j.contains("!aarch64.x<0>") && j.contains("!aarch64.x<1>"), "{j}");
}

/// 在 256 KiB 栈的线程上选
fn select_on_a_small_stack(ir: &str) -> String {
    let mut ds = Dialects::new();
    ds.add(dialect!(Builtin));
    ds.add(dialect!(Llvm));
    ds.add(mlirformat::dialects::aarch64::Aarch64::default());
    let mut ctx = Context::new();
    ds.declare(&mut ctx);
    let behaviors = Behaviors::upstream(&ds);
    let mut cfg = ds.parse((&one_thread(), &ctx), ir).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let go = || PassManager::new().add(LlvmToAarch64::new()).run((&one_thread(), PassCx::new(&ctx, &ds, &behaviors)), &mut ssa).unwrap();
    std::thread::scope(|s| std::thread::Builder::new().stack_size(256 << 10).spawn_scoped(s, go).unwrap().join().unwrap());
    ds.print((&one_thread(), &ctx), &ssa, false)
}

/// `switch` 的条件是一万个 `and` 连成的一串：上界逐个往上看，在小栈的线程上也选得完；上界取其中最小的掩码（3），
/// 表补满四项就不查范围
#[test]
fn switch_on_a_long_mask_chain() {
    let ir = |masks: &[u32]| {
        let mut s = String::from("module {\n  llvm.func @f(%v0: i32) -> i32 {\n");
        for (i, m) in masks.iter().enumerate() {
            s += &format!("  %m{i} = llvm.mlir.constant({m} : i32) : i32\n  %v{} = llvm.and %v{i}, %m{i} : i32\n", i + 1);
        }
        s += &format!("  llvm.switch %v{} : i32, ^d [\n    0: ^a,\n    1: ^b,\n    2: ^c,\n    3: ^e\n  ]\n", masks.len());
        for (k, b) in ["a", "b", "c", "e", "d"].iter().enumerate() {
            s += &format!("^{b}:\n  %r{k} = llvm.mlir.constant({} : i32) : i32\n  llvm.return %r{k} : i32\n", k * 1000 + 7);
        }
        s + "  }\n}\n"
    };
    let checked = |out: &str| out.contains("aarch64.subs_imm") || out.contains("aarch64.cmp");
    let mut masks = vec![255; 10_000];
    assert!(checked(&select_on_a_small_stack(&ir(&masks))), "上界 255 仍要查范围");
    masks[17] = 3;
    assert!(!checked(&select_on_a_small_stack(&ir(&masks))), "上界 3 不用查范围");
}

/// 向量移位的移位量是两千个常量铺满的按位与：在小栈的线程上也选得完，移位量是各常量与起来的值（立即数形式）
#[test]
fn vector_shift_by_a_long_constant_mask_chain() {
    let n = 2_000;
    // 常量按 rustc 的写法铺满：放进第 0 道，再整个铺开
    let splat = |v: &str, k: u32| {
        format!(
            "  %c{v} = llvm.mlir.constant({k} : i32) : i32
  %i{v} = llvm.insertelement %c{v}, %u[%z : i32] : vector<4xi32>
  %{v} = llvm.shufflevector %i{v}, %u [0, 0, 0, 0] : vector<4xi32>
"
        )
    };
    let mut s = String::from("module {\n  llvm.func @f(%x: vector<4xi32>) -> vector<4xi32> {\n  %z = llvm.mlir.constant(0 : i32) : i32\n  %u = llvm.mlir.undef : vector<4xi32>\n");
    s += &splat("v0", 31);
    for i in 0..n {
        s += &splat(&format!("k{i}"), if i == 9 { 5 } else { 31 });
        s += &format!("  %v{} = llvm.and %v{i}, %k{i} : vector<4xi32>\n", i + 1);
    }
    s += &format!("  %r = llvm.shl %x, %v{n} : vector<4xi32>\n  llvm.return %r : vector<4xi32>\n  }}\n}}\n");
    let out = select_on_a_small_stack(&s);
    let shl: Vec<&str> = out.lines().filter(|l| l.contains("aarch64.shl") || l.contains("aarch64.ushl")).collect();
    assert!(shl.len() == 1 && !shl[0].contains("ushl") && shl[0].contains('5'), "{shl:?}");
}
