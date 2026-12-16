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
# trait 本身、文本解析器、select 的 trait 方法不算旧写法
EXCLUDE = ["constant_like.rs", "text/cursor.rs", "behaviors/select/mod.rs"]

U1_NAMES = "ty_of|const_int|konst|cint|index_const|i32c|const_index|static_shape|is_int|int_attr|attr_int|float_bits"

# (编号, 说明, 搜索目录, 正则列表)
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
]

# 白名单：(编号, 相对路径)，迁完后确实要保留的命中放这里
ALLOW = set()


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
    rx = [re.compile(x) for x in pats]
    hits = []
    for f in files(dirs):
        rel = os.path.relpath(f, ROOT)
        if any(rel.endswith(e) for e in EXCLUDE) or (cid, rel) in ALLOW:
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
