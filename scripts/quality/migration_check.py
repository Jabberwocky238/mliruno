#!/usr/bin/env python3
"""迁移完整性校验（SPEC 12.23 T43 常量存数值 / T45 Context 驻留）：用正则数旧写法还剩多少处。

用法：
  python3 scripts/quality/migration_check.py            # 打印每项计数
  python3 scripts/quality/migration_check.py -v U2      # 列出某一项的每处命中（文件:行）
  python3 scripts/quality/migration_check.py --gate     # 与 baseline.json 比，任一项变多则返回 1
  python3 scripts/quality/migration_check.py --update   # 把当前计数写回 baseline.json（只许变少）

每批迁移提交时跑一次报数字；迁完的项应为 0（或只剩 ALLOW 白名单）；任何一项都不许比基线多。
"""
import argparse, json, os, re, sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
BASELINE = os.path.join(os.path.dirname(__file__), "baseline.json")
PASS_DIRS = ["crates/mlirpass/src", "crates/mlirformat/src"]
TARGET_DIRS = ["crates/mlirtarget/src"]
RUSTC_DIRS = ["exts/rustc_codegen_mliruno/src"]
# trait 本身、文本解析器、select 的 trait 方法不算旧写法
EXCLUDE = ["constant_like.rs", "text/cursor.rs", "behaviors/select/mod.rs"]
# 不套用 EXCLUDE 的项：试验开关在哪个文件读都算（select/mod.rs 的 IselExp 读了十几个）
NO_EXCLUDE = {"V6"}

U1_NAMES = "ty_of|const_int|konst|cint|index_const|i32c|const_index|static_shape|is_int|int_attr|attr_int|float_bits"

# (编号, 说明, 搜索目录, 正则列表)

H21B_DEF = re.compile(r'let (\w+) = (?:[\w.()&*]+\.to_string\(\)|(?:alloc::)?format!\("\{[\w.]*\}"(?:, [\w.]+)?\));')


def h21b(lines):
    """两步写法：先 let s = x.to_string() / format!("{x}")，之后 12 行内对 s 做文本判断（1f 的 h21b_scan.py）"""
    out = []
    for i, l in enumerate(lines):
        m = H21B_DEF.search(l)
        if not m:
            continue
        use = re.compile(r"\b" + m.group(1) + r"\.(strip_prefix|starts_with|split|find|rsplit|contains|ends_with|strip_suffix|trim)")
        if any(use.search(lines[j]) for j in range(i + 1, min(i + 12, len(lines)))):
            out.append(i)
    return out


def x2(lines):
    """registry.rs 的 FnSetOf::OF 里无条件 ::<T> 实例化的包装（每个 op 各单态化一份）；按钩子常量 .is_some() 有条件实例化的不计"""
    return [i for i, l in enumerate(lines) for _ in re.findall(r"\b\w+::<T>", l)
            if ".is_some()" not in l and "OpRecord::of" not in l and not l.lstrip().startswith("//")]


CHECKS = [
    ("U1", "12.17.4-2 原验收：重复的常量 / 类型小工具", PASS_DIRS,
     [rf"^\s*(pub(\([^)]*\))?\s+)?fn ({U1_NAMES})\b"]),
    ("U2", "pass 层直接拆常量字面量（绕过 ConstQuery）", PASS_DIRS, [r"Attribute::Int \{ lit"]),
    ("U3a", "解析字面量 parse_int(", PASS_DIRS, [r"parse_int\("]),
    ("U3b", "解析字面量 lit.trim()", PASS_DIRS, [r"lit\.trim\(\)"]),
    ("U3c", "解析字面量 lit.parse", PASS_DIRS, [r"lit\.parse"]),
    ("U3d", "解析字面量 .int().ok()", PASS_DIRS, [r"\.int\(\)\.ok\(\)"]),
    ("U4", "pass 层自己 format! 出常量字面量（绕过 IrBuild::int_const）", PASS_DIRS,
     [r"Attribute::Int \{[^}]*format!"]),
    ("U5", "Attribute 里的字面量字段（常量存数值后应为 0）", ["crates/mlircontext/src/data.rs"],
     [r"\blit: Str\b", r"values: Box<\[Str"]),
    ("U6a", "类型深拷贝 .clone().into_static()", PASS_DIRS, [r"\.clone\(\)\.into_static\(\)"]),
    ("U6b", "类型深拷贝 .ty().clone()", PASS_DIRS, [r"\.ty\(\)\.clone\(\)"]),
    ("U7", "结构化比类型 .ty() ==（驻留后变成比句柄）", PASS_DIRS, [r"\.ty\(\) [=!]= "]),
    ("U8a", "op 判类型比字符串 strip_prefix(T::DIALECT)", PASS_DIRS + ["crates/mlircontext/src"],
     [r"strip_prefix\(T::DIALECT\)"]),
    ("U8b", "按名字判 op name() == \"...\"", PASS_DIRS, [r"name\(\)\s*(==|!=)\s*\""]),
    ("U8c", "按名字分派 op：match 臂 \"dialect.op\" =>（match op.name() / 名字到枚举、到 op 的映射表；应改 is::<T>() 或挂到 op 本身）；只许变少", ["crates/mlirpass/src"],
     [r"^\s*\"[a-z_]+\.[a-z_0-9.]+\"(\s*\|\s*\"[^\"]+\")*\s*(if [^=]*)?=>"]),
    # ---- V：bc9850 第 2–5 轮其余可数的项（Q37 / R39 / S41 / S42 / E15 / E16），同样只许变少 ----
    ("V1", "Q37 只为判类型调 get：get::<T>().is_some() / is_none()（应换 is::<T>()）", PASS_DIRS + TARGET_DIRS,
     [r"get::<[A-Za-z0-9_:]+>\(\)\.is_(some|none)\(\)"]),
    ("V2", "Q37 get::<T>().is_some_and(..)（只看一两个字段时也整个物化）", PASS_DIRS + TARGET_DIRS,
     [r"get::<[A-Za-z0-9_:]+>\(\)\.is_some_and\("]),
    ("V3", "R39 rustc 前端用字符串表示类型（\"i64\" / \"ptr\" …）", RUSTC_DIRS,
     [r"\"(i1|i8|i16|i32|i64|i128|ptr|f32|f64)\""]),
    ("V4", "R39 rustc 前端从类型字符串里抠位宽 trim_start_matches('i')", RUSTC_DIRS,
     [r"trim_start_matches\('i'\)"]),
    ("V5", "R39 rustc 后端把文本重新 parse（直接建 SsaCfg 后应为 0）", RUSTC_DIRS, [r"dialects\.parse\("]),
    ("V6", "S41 读试验开关的地方：代码行里的 \"MLIRUNO_EXP_*\" 字面量（直接 env::var_os 与经 on(\"..\") 之类包装读的都算；注释不算；建 pass 时读一次、判完删开关，只许变少）",
     PASS_DIRS + TARGET_DIRS + RUSTC_DIRS + ["crates/unoalloc/src", "src"], [r"^(?!\s*//).*\"MLIRUNO_EXP_[A-Z0-9_]+\""]),
    ("V7", "S42 开关没开就跳过的单测（var_os(..).is_none() {，测试应自己开开关）", PASS_DIRS,
     [r"env::var_os\(\"MLIRUNO_EXP_[A-Z0-9_]+\"\)\.is_none\(\) \{"]),
    ("V8", "E15 按块线性查序号 blocks.iter().position(", PASS_DIRS + TARGET_DIRS,
     [r"blocks\w*(\(\))?\.iter\(\)\.position\("]),
    ("V9", "E16 旧支配树 Dominators（全换 moremath::DomTree 后应为 0）", PASS_DIRS,
     [r"\bDominators\b"]),
    ("W1", "用户 12-15：禁止使用锁（可用原子量）：Mutex / RwLock / Condvar", ["crates", "exts/rustc_codegen_mliruno/src", "src"],
     [r"\b(Mutex|RwLock|Condvar)\b"]),
    ("U3e", "T43 读接口收敛：.int_value( / .int_values( / .dense_values( 调用与 Attribute 上公开的 int() 定义应为 0（Scalar::int()、汇编游标 p.int() 不算）", PASS_DIRS + ["crates/mlircontext/src"],
     [r"(?<!self)\.(int_value|int_values|dense_values)\(", r"pub fn int\(&self\) -> Result"]),
    ("X1", "宏源码里给重泛型算法传闭包（生成代码里每个 op 各单态化一整份，如 ad77ba8bc 前的 sort_by 7519 份）；只许变少", ['crates/mlirformat/macros/src', 'crates/moremath/macros/src'],
     [r"\.(sort_by|sort_unstable_by|sort_by_key|sort_by_cached_key|dedup_by|dedup_by_key|retain|retain_mut|binary_search_by|binary_search_by_key)\(\s*(move\s*)?\|"]),
    ("Q37", "只判 op 种类却整个物化：.get::<T>().is_some() / .is_none()（应改 is::<T>()）；只许变少", PASS_DIRS + TARGET_DIRS + RUSTC_DIRS,
     [r"\.get::<[^>]+>\(\)\s*\.\s*is_(some|none)\(\)"]),
    ("H21", "用打印文本判断类型 / 属性（应改结构化查询）；只许变少。局限：先 let s = format!() 再下一行判断的两步写法搜不到", ["crates/mlirpass/src"],
     ['(to_string\\(\\)|format!\\("\\{[a-z_.]*\\}"\\))(\\.as_str\\(\\))?\\s*(==|!=|\\.(starts_with|ends_with|contains)\\()|match\\s+(alloc::)?(format!\\("\\{[a-z_.]*\\}"\\)|[a-z_.]+\\.to_string\\(\\))\\.as_str\\(\\)|matches!\\([^,]*(to_string\\(\\)|format!\\("\\{[a-z_.]*\\}"\\))\\.as_str\\(\\)']),
    ("H21b", "H21 两步写法：先打印成文本，12 行内再对文本 strip_prefix / split / contains …；只许变少", ["crates/mlirpass/src"], h21b),
    ("X2", "registry.rs 每 op 无条件单态化的包装（FnSetOf 里 ::<T>，钩子常量 .is_some() 有条件的不计）；只许变少", ["crates/mlirformat/src/registry.rs"], x2),
    ("X3", "ssacfg 以外改后继 successors_mut()：控制流只许经 SsaCfg 的接口改（它维护控制流版本 cfg_version，支配缓存靠它判断失效）；基线 0", ["crates", "exts/rustc_codegen_mliruno/src", "src"],
     [r"\.successors_mut\(\)"]),
]

# 白名单：(编号, 相对路径)，迁完后确实要保留的命中放这里
# (编号, 文件相对路径)：确认不是旧写法的命中
ALLOW = {
    ("X3", "crates/mlirformat/src/ssacfg/mod.rs"),  # SsaCfg 自己：建 op 时填后继，版本在插入块末尾时加
    ("X3", "crates/mlirformat/src/ssacfg/op_ref.rs"),  # SsaCfg 自己：update / set_successor，改后继时版本加一
    ("H21", "crates/mlirpass/src/passes/transforms/riscv_sched.rs"),  # 单测里断言错误文本，不是判类型
    ("U1", "crates/mlirpass/src/passes/dialects/llvm/constraint_elim.rs"),  # Lin::konst 是线性式构造器，不是常量小工具（统筹 12-15）
    ("U1", "crates/mlirpass/src/passes/transforms/sccp.rs"),  # konst 查格里推出的常量，不是"定义它的是常量 op"
    ("U1", "crates/mlirpass/src/passes/transforms/scf_for_peeling.rs"),  # 仿射合成后的常量
    ("U1", "crates/mlirpass/src/behaviors/rewrite/tosa.rs"),  # fold 折出的元素常量
}


def files(dirs):
    for d in dirs:
        p = os.path.join(ROOT, d)
        if os.path.isfile(p):
            yield p
            continue
        for base, _, names in os.walk(p):
            for n in names:
                if n.endswith(".rs"):
                    yield os.path.join(base, n)



def scan(check):
    cid, _, dirs, pats = check
    hits = []
    if callable(pats):
        for f in files(dirs):
            rel = os.path.relpath(f, ROOT)
            if (cid not in NO_EXCLUDE and any(rel.endswith(e) for e in EXCLUDE)) or (cid, rel) in ALLOW:
                continue
            with open(f, encoding="utf-8", errors="replace") as fh:
                lines = fh.read().split("\n")
            hits += [f"{rel}:{i + 1}: {lines[i].strip()[:120]}" for i in pats(lines)]
        return hits
    rx = [re.compile(x) for x in pats]
    for f in files(dirs):
        rel = os.path.relpath(f, ROOT)
        if (cid not in NO_EXCLUDE and any(rel.endswith(e) for e in EXCLUDE)) or (cid, rel) in ALLOW:
            continue
        with open(f, encoding="utf-8", errors="replace") as fh:
            for i, line in enumerate(fh, 1):
                if any(r.search(line) for r in rx):
                    hits.append(f"{rel}:{i}: {line.strip()[:120]}")
    return hits


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("-v", metavar="ID", help="列出该项每处命中")
    ap.add_argument("--gate", action="store_true", help="与基线比，变多返回 1")
    ap.add_argument("--update", action="store_true", help="写回基线（只许变少）")
    a = ap.parse_args()
    base = json.load(open(BASELINE)) if os.path.exists(BASELINE) else {}
    now, bad = {}, []
    for c in CHECKS:
        hits = scan(c)
        now[c[0]] = len(hits)
        b = base.get(c[0])
        mark = "" if b is None else ("  ↑ 比基线多" if len(hits) > b else ("  ↓" if len(hits) < b else ""))
        if b is not None and len(hits) > b:
            bad.append(c[0])
        print(f"{c[0]:4} {len(hits):5}  (基线 {b if b is not None else '-':>5})  {c[1]}{mark}")
        if a.v == c[0]:
            print("\n".join("      " + h for h in hits))
    if a.update:
        if bad:
            print("有项比基线多，不写回：" + ", ".join(bad))
            return 1
        json.dump(now, open(BASELINE, "w"), indent=1, ensure_ascii=False)
        print("已写回 " + os.path.relpath(BASELINE, ROOT))
    if a.gate and bad:
        print("门槛失败（变多）：" + ", ".join(bad))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
