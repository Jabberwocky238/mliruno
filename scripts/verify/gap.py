#!/usr/bin/env python3
"""上游 MLIR 有约束 / hasVerifier、而 mliruno op 没写任何检查的 op 清单（SPEC 12.17.3）。

用法：scripts/verify/gap.py [缺口清单输出文件]
  1. 用 llvm-tblgen --dump-json 导出 ~/llvm-project/mlir/include 下全部 *Ops.td（缓存在 $TMPDIR/mliruno-td/）；
  2. 上游 op 带 hasVerifier / hasRegionVerifier / 非 AnyType 的类型约束 / 属性约束 / 会做检查的 trait 时算"上游有校验"；
  3. mliruno op（#[mlir::op] / #[mlir::linalg_named]）的 traits(..) 里至少一项会生成检查时算"有校验"（同 macros/src/op/verify.rs）。
按方言打印表；缺口清单每行："op 名 上游原因"。导不出 JSON 的 td（OpenMP、OpenACC、ArmSME、LinalgStructuredOps、SMT、部分 SPIR-V）列在最后。
"""
import collections, glob, json, os, re, subprocess, sys

HOME = os.path.expanduser("~")
INC = f"{HOME}/llvm-project/mlir/include"
TBLGEN = f"{HOME}/llvm-project/build/bin/llvm-tblgen"
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../crates/mlirformat/src/dialects")
CACHE = os.path.join(os.environ.get("TMPDIR", "/tmp"), "mliruno-td")

# 会生成检查的项（与 macros/src/op/verify.rs、mem_access.rs 一致）
TYPE = {"I1", "BoolLike", "SignlessIntegerOrIndex", "FloatLike", "SignlessIntegerOrIndexLike", "NonZeroSignlessIntegerOrIndexLike",
        "SignlessFixedWidthIntegerLike", "IndexCastLike", "BitcastLike"}
TRAIT = {"SameTypeOperands", "SameOperandsShape", "SameOperandsAndResultShape", "SameOperandsElementType",
         "SameOperandsAndResultElementType", "SameOperandsAndResultType", "Elementwise", "SingleBlock", "NoRegionArguments",
         "AttrSizedOperandSegments", "AttrSizedResultSegments"}
MEM = {"Reads", "Writes", "ReadsBytes", "WritesBytes", "Ordered", "AliasScopes"}
# 上游会做检查的 trait
UP_TRAITS = TRAIT | {"HasParent", "ParentOneOf", "AttrSizedOperandSegments", "AttrSizedResultSegments", "AllTypesMatch", "TypesMatchWith",
                     "AllShapesMatch", "AllElementTypesMatch", "AllElementCountsMatch", "AllRanksMatch", "PredOpTrait",
                     "SameVariadicOperandSize", "SameVariadicResultSize"}


def upstream():
    os.makedirs(CACHE, exist_ok=True)
    tds = subprocess.run(["find", "mlir/Dialect", "-name", "*Ops.td"], cwd=INC, capture_output=True, text=True).stdout.split()
    up, failed = {}, []
    for td in sorted(t for t in tds if "test" not in t.lower()):
        out = os.path.join(CACHE, td.replace("/", "_") + ".json")
        if not os.path.exists(out):
            r = subprocess.run([TBLGEN, "--dump-json", "-I", ".", "-I", f"{HOME}/llvm-project/llvm/include", td, "-o", out], cwd=INC, capture_output=True)
            if r.returncode:
                failed.append(td)
                continue
        j = json.load(open(out))
        for name in j["!instanceof"].get("Op", []):
            r = j[name]
            op = j[r["opDialect"]["def"]]["name"] + "." + r["opName"]
            why = []
            if r.get("hasVerifier"):
                why.append("hasVerifier")
            if r.get("hasRegionVerifier"):
                why.append("hasRegionVerifier")
            cons = []
            for dag in (r.get("arguments", {}), r.get("results", {})):
                for a, _ in dag.get("args", []):
                    d = a.get("def", "") if isinstance(a, dict) else ""
                    if d in j and d != "AnyType":
                        cons.append(d)
            if any("TypeConstraint" in j[d].get("!superclasses", []) for d in cons):
                why.append("types")
            if any("AttrConstraint" in j[d].get("!superclasses", []) and "Attr" in d for d in cons):
                why.append("attrs")
            for t in r.get("traits", []):
                d = t.get("def", "") if isinstance(t, dict) else ""
                sc = set(j.get(d, {}).get("!superclasses", [])) | {d}
                hit = sc & UP_TRAITS
                if hit:
                    why.append("trait:" + sorted(hit)[0])
            up[op] = sorted(set(why))
    return up, failed


def mine():
    out = {}
    for dp, _, fs in os.walk(ROOT):
        for f in fs:
            if not f.endswith(".rs"):
                continue
            t = open(os.path.join(dp, f)).read()
            for m in re.finditer(r'#\[mlir::(op|linalg_named)\(\s*"([^"]+)"', t):
                i, d = m.end(), 1
                while d:
                    d += {"(": 1, ")": -1}.get(t[i], 0)
                    i += 1
                body, chk = t[m.end():i - 1], False
                tm = re.search(r"traits\(", body)
                if tm:
                    j, d, cur, items = tm.end(), 1, "", []
                    while d:
                        ch = body[j]
                        d += {"(": 1, ")": -1}.get(ch, 0)
                        if ch == "," and d == 1:
                            items.append(cur.strip())
                            cur = ""
                        elif d > 0:
                            cur += ch
                        j += 1
                    items.append(cur.strip())
                    for it in items:
                        n, a = it.split("(")[0].strip(), "(" in it
                        if (n in TYPE and a) or n in TRAIT or n == "HasParent" or (a and n not in MEM):
                            chk = True
                out[m.group(2)] = chk
    return out


def main():
    up, failed = upstream()
    my = mine()
    per = collections.defaultdict(collections.Counter)
    miss = []
    for op, why in sorted(up.items()):
        c = per[op.split(".")[0]]
        if op not in my:
            c["absent"] += 1
            continue
        c["ported"] += 1
        c["up_any"] += bool(why)
        c["up_hasVerifier"] += "hasVerifier" in why or "hasRegionVerifier" in why
        if why and not my[op]:
            c["missing"] += 1
            c["miss_hasVerifier"] += "hasVerifier" in why
            miss.append(f"{op} {','.join(why)}")
    print(f"{'dialect':16}{'ported':>7}{'up_any':>7}{'up_hV':>6}{'missing':>8}{'miss_hV':>8}")
    tot = collections.Counter()
    for d, c in sorted(per.items(), key=lambda x: -x[1]["missing"]):
        if c["ported"]:
            tot += c
            print(f"{d:16}{c['ported']:7}{c['up_any']:7}{c['up_hasVerifier']:6}{c['missing']:8}{c['miss_hasVerifier']:8}")
    print(f"{'TOTAL':16}{tot['ported']:7}{tot['up_any']:7}{tot['up_hasVerifier']:6}{tot['missing']:8}{tot['miss_hasVerifier']:8}")
    if failed:
        print("导不出 JSON 的 td：" + " ".join(failed))
    if len(sys.argv) > 1:
        open(sys.argv[1], "w").write("\n".join(miss) + "\n")


if __name__ == "__main__":
    main()
