#!/usr/bin/env python3
"""SPEC phase 1, the verifier's layers: moves the op checks of `dialects/<d>/_verify.rs` (the
arms of its `match &*op.name { "d.op" => .. }`, reached from its `DialectRules::op`) to an
`impl VerifyOp` in each op's own file, and marks the op's `#[mlir::op(..)]` with `verifier`.

    python3 scripts/restructure/verify_ops.py <dialect>...

What a script cannot move safely (an arm that reads a local of its function, an op with no
op file, a match that is not a statement of its own) stays and is listed.
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import rustsrc  # noqa: E402

SRC = Path(__file__).resolve().parents[2] / "crates" / "mlirformat" / "src"


def statements(s: str, a: int, b: int):
    """The statements of the block body `s[a:b]`: (start, end) each"""
    out = []
    i = a
    while True:
        while i < b and (s[i].isspace()):
            i += 1
        j = rustsrc.skip(s, i)
        while j != i and i < b:
            i = j
            while i < b and s[i].isspace():
                i += 1
            j = rustsrc.skip(s, i)
        if i >= b:
            return out
        start = i
        depth_end = None
        while i < b:
            j = rustsrc.skip(s, i)
            if j != i:
                i = j
                continue
            c = s[i]
            if c in "([{":
                i = rustsrc.close(s, i)
                # a block-like statement (`match .. { }`, `if .. { }`, `for ..`) ends at its `}`
                if c == "{" and re.match(r"\s*(?:$|[^\s.?=;)\],a-z]|let\b|if\b|match\b|for\b|return\b|Self\b|while\b)", s[i:b]) and re.match(r"(?:match|if|for|while|loop)\b", s[start:]):
                    nxt = re.match(r"\s*else\b", s[i:b])
                    if not nxt:
                        depth_end = i
                        break
                continue
            if c == ";":
                depth_end = i + 1
                break
            i += 1
        out.append((start, depth_end if depth_end else b))
        i = depth_end if depth_end else b


def arms(s: str, a: int, b: int):
    """The arms of the match body `s[a:b]`: (patterns, guard, body, start, end)"""
    out = []
    i = a
    while True:
        while i < b and (s[i].isspace() or s[i] == ","):
            i += 1
        if s.startswith("//", i) or s.startswith("/*", i):
            i = rustsrc.skip(s, i)
            continue
        if i >= b:
            return out
        start = i
        k = s.index("=>", i)
        head = s[i:k].strip()
        i = k + 2
        while s[i].isspace():
            i += 1
        if s[i] == "{":
            e = rustsrc.close(s, i)
            body = s[i + 1:e - 1]
            braced = True
        else:
            e = i
            while e < b:
                j = rustsrc.skip(s, e)
                if j != e:
                    e = j
                    continue
                if s[e] in "([{":
                    e = rustsrc.close(s, e)
                    continue
                if s[e] == ",":
                    break
                e += 1
            body = s[i:e].strip()
            braced = False
        m = re.fullmatch(r'((?:"[\w.]+"\s*\|\s*)*"[\w.]+")(?:\s+if\s+(.*))?', head, re.S)
        pats = re.findall(r'"([\w.]+)"', m.group(1)) if m else None
        guard = m.group(2) if m else None
        out.append((pats, guard, body, braced, head, start, e))
        i = e


def dedent(text: str) -> str:
    lines = text.split("\n")
    while lines and not lines[0].strip():
        lines.pop(0)
    while lines and not lines[-1].strip():
        lines.pop()
    ind = min((len(l) - len(l.lstrip()) for l in lines if l.strip()), default=0)
    return "\n".join(l[ind:] if l.strip() else "" for l in lines)


def indent(text: str, n: int) -> str:
    return "\n".join((" " * n + l) if l else "" for l in text.split("\n"))


class Dialect:
    def __init__(self, name: str):
        self.dir = SRC / "dialects" / name
        self.path = self.dir / "_verify.rs"
        self.s = self.path.read_text()
        m = re.search(r"\nimpl DialectRules for (\w+) \{", self.s)
        self.rules = m.group(1)
        self.cut: list[tuple[int, int, str]] = []  # (start, end, replacement) in self.s
        self.checks: dict[str, list[str]] = {}
        self.left: list[str] = []
        self.fns = {}
        for im in re.finditer(rf"\nimpl {self.rules} \{{", self.s):
            e = rustsrc.close(self.s, im.end() - 1)
            for a, b, n in rustsrc.fns(self.s, im.end() - 1, e):
                self.fns[n] = (a, b)
        self.op_files = {}
        for f in self.dir.glob("*.rs"):
            if f.name.startswith("_") or f.name == "mod.rs":
                continue
            for om in re.finditer(r'#\[mlir::op\("([\w.]+)"', f.read_text()):
                self.op_files[om.group(1)] = f

    def entry(self):
        a, b = self.fns["op"] if "op" in self.fns else self.dr_op()
        body = self.s[a:b]
        return re.findall(r"Self::(\w+)\(", body)

    def dr_op(self):
        m = re.search(rf"\nimpl DialectRules for {self.rules} \{{", self.s)
        e = rustsrc.close(self.s, m.end() - 1)
        for a, b, n in rustsrc.fns(self.s, m.end() - 1, e):
            if n == "op":
                return a, b
        raise KeyError("op")

    def walk(self, fname: str, seen: set):
        if fname in seen or fname not in self.fns:
            return
        seen.add(fname)
        a, b = self.fns[fname]
        sig = self.s[a:self.s.index("{", self.s.index("fn " + fname, a))]
        if "Result<(), String>" not in sig:
            self.left.append(f"{fname}: not a `Result<(), String>` check")
            return
        params = re.findall(r"(\w+): &", sig)
        ob = a + len(sig)
        cb = rustsrc.close(self.s, ob) - 1
        prelude: list[str] = []
        sts = statements(self.s, ob + 1, cb)
        for k, (st, en) in enumerate(sts):
            text = self.s[st:en]
            cm = re.fullmatch(r"Self::(\w+)\((\w+(?:, \w+)?)\)(\?;)?", text.strip())
            if cm and (cm.group(3) or k == len(sts) - 1) and not any("return Ok" in p for p in prelude):
                self.walk(cm.group(1), seen)
                continue
            mm = re.match(r"match &\*op\.name \{", text)
            if mm and "op" in params:
                tail = k == len(sts) - 1 and not text.rstrip().endswith(";")
                self.split(st + mm.end() - 1, prelude, tail)
                continue
            prelude.append(text)

    def split(self, ob: int, prelude: list, tail: bool):
        cb = rustsrc.close(self.s, ob) - 1
        stmt_start = self.s.rindex("match", 0, ob)
        keep = []
        moved_any = False
        for pats, guard, body, braced, head, st, en in arms(self.s, ob + 1, cb):
            ok = pats is not None and all(p in self.op_files for p in pats)
            if not ok:
                if pats:
                    self.left.append(f"{'/'.join(pats)}: no op file")
                keep.append(self.s[st:en])
                continue
            moved_any = True
            if tail:
                # the match is the function's value: an arm's value is the check's
                value = dedent(body) if braced else body.strip()
                code = f"if {' '.join(guard.split())} {{\n    return {{\n{indent(value, 8)}\n    }};\n}}" if guard else (value if braced else value)
                if guard or not braced:
                    code = code if guard else value
                code = code + ("\n@OK" if guard else "\n@VALUE")
            else:
                code = dedent(body) if braced else body.strip() + ";"
                if guard:
                    code = f"if {' '.join(guard.split())} {{\n{indent(code, 4)}\n}}"
            code = self.with_prelude(code, prelude)
            for p in pats:
                self.checks.setdefault(p, []).append(code)
        if not moved_any:
            return
        if tail and keep and not any(re.match(r"_\s*=>", k.strip()) for k in keep):
            keep.append("_ => Ok(())")
        rest = [k for k in keep if not re.fullmatch(r"_\s*=>\s*(\{\s*\}|\(\)|Ok\(\(\)\))", k.strip())]
        if rest:
            rest = keep
        end = cb + 1
        if not rest and tail:
            self.cut.append((stmt_start, end, "Ok(())"))
        elif not rest:
            # the statement goes, with its trailing `;` if any
            if self.s[end:end + 1] == ";":
                end += 1
            self.cut.append((stmt_start, end, ""))
        else:
            ind = " " * (len(self.s[:stmt_start]) - len(self.s[:stmt_start].rstrip(" ")))
            self.cut.append((ob + 1, cb, "\n" + ",\n".join(indent(dedent(k), len(ind) + 4) for k in rest) + "\n" + ind))

    def with_prelude(self, code: str, prelude: list) -> str:
        """`code` after the statements of its function before the match it was an arm of: those
        that may return (control flow, `let .. else`), and the `let`s and `fn`s it reads"""
        take = [False] * len(prelude)
        for i, p in enumerate(prelude):
            if "return Ok" in p and (not re.match(r"(let|fn|const)\b", p.strip()) or re.search(r"\belse\s*\{", p)):
                take[i] = True
        changed = True
        while changed:
            changed = False
            text = code + "\n".join(p for p, t in zip(prelude, take) if t)
            for i, p in enumerate(prelude):
                if take[i]:
                    continue
                names = re.findall(r"^(?:let (?:mut )?|fn |const )(\w+)", p.strip())
                names += re.findall(r"\w+", m.group(1)) if (m := re.match(r"let \(([^)]*)\)", p.strip())) else []
                if any(re.search(rf"\b{n}\b", text) for n in names):
                    take[i] = True
                    changed = True
        pre = [dedent(p) for p, t in zip(prelude, take) if t]
        return "\n".join(pre + [code]) if pre else code

    def prune(self, s: str) -> str:
        """Takes away the checks left empty, and the `DialectRules` once it checks nothing"""
        while True:
            changed = False
            fns = {}
            for im in re.finditer(rf"\nimpl {self.rules} \{{", s):
                e = rustsrc.close(s, im.end() - 1)
                for a, b, n in rustsrc.fns(s, im.end() - 1, e):
                    fns[n] = (a, b)
            for n, (a, b) in fns.items():
                body = s[a:b]
                ob = body.index("{", body.index("fn " + n))
                if "Result<(), String>" in body[:ob] and re.fullmatch(r"\s*Ok\(\(\)\)\s*", body[ob + 1:-1]):
                    s = s[:a] + s[b:]
                    s = re.sub(rf"\n[ \t]*Self::{n}\(\w+(?:, \w+)?\)\?;", "", s)
                    changed = True
                    break
            if not changed:
                break
        m = re.search(rf"\nimpl DialectRules for {self.rules} \{{", s)
        e = rustsrc.close(s, m.end() - 1)
        op = [(a, b) for a, b, n in rustsrc.fns(s, m.end() - 1, e) if n == "op"]
        if op:
            a, b = op[0]
            called = re.findall(r"Self::(\w+)\(", s[a:b])
            remaining = {n for im in re.finditer(rf"\nimpl {self.rules} \{{", s) for _, _, n in rustsrc.fns(s, im.end() - 1, rustsrc.close(s, im.end() - 1))}
            if called and not any(c in remaining for c in called) and re.fullmatch(r"\s*(?:Self::\w+\(\w+(?:, \w+)?\)(?:\.and_then\(\|\(\)\| )?)+\)?\.map_err\([^;]*\)\s*", s[s.index("{", a) + 1:b - 1]):
                s = s[:m.start()] + s[e:]
                s = re.sub(r"\bDialectRules, ", "", s)
                s = re.sub(r", DialectRules\b", "", s)
                op_rs = SRC / "op.rs"
                t = op_rs.read_text()
                t = re.sub(rf"\n[ \t]*#\[cfg\(feature = \"dialect\.{re.escape(self.dir.name)}\"\)\]\n[ \t]*opt\.rules\(crate::dialects::(?:r#)?{re.escape(self.dir.name)}::Rules\);", "", t)
                op_rs.write_text(t)
                mod = self.dir / "mod.rs"
                mod.write_text(re.sub(r"\npub\(crate\) use _verify::\w+ as Rules;", "", mod.read_text()))
                self.left.append("DialectRules removed")
        return s

    def use_map(self):
        """name → path, of the `use` lines of `_verify.rs`"""
        out = {}
        for um in re.finditer(r"^use ([^;]+);", self.s, re.M):
            u = um.group(1).strip()
            bm = re.fullmatch(r"(.*)::\{(.*)\}", u, re.S)
            items = [(bm.group(1), x.strip()) for x in bm.group(2).split(",") if x.strip()] if bm else [(u.rsplit("::", 1)[0], u.rsplit("::", 1)[1])]
            for base, it in items:
                nm = re.fullmatch(r"(\w+)(?: as (\w+))?", it)
                if not nm:
                    continue
                name = nm.group(2) or nm.group(1)
                out[name] = f"{base}::{nm.group(1)}" + (f" as {nm.group(2)}" if nm.group(2) else "")
        return out

    def top_items(self):
        names = set(re.findall(r"^(?:pub(?:\([^)]*\))? )?(?:fn|struct|enum|const|type|static) (\w+)", self.s, re.M))
        names |= set(re.findall(r"keywords! \{\s*(?:pub(?:\([^)]*\))? )?enum (\w+)", self.s))
        return names - {self.rules}

    def apply(self):
        uses = self.use_map()
        tops = self.top_items()
        needed_tops = set()
        for op, codes in sorted(self.checks.items()):
            f = self.op_files[op]
            t = f.read_text()
            m = re.search(rf'#\[mlir::op\("{re.escape(op)}"', t)
            end = rustsrc.close(t, m.end() - len(op) - 3)
            sm = re.compile(r"\]\s*(?:(?:#\[[^\n]*\]|///[^\n]*)\s*)*pub struct (\w+)(<[^>{]*>)?").match(t, end)
            assert sm, op
            ty = sm.group(1) + ("<'_>" if sm.group(2) else "")
            inner = t[m.end() - len(op) - 2:end - 1]
            if not re.search(r"\bverifier\b", inner):
                t = t[:end - 1] + ", verifier" + t[end - 1:]
            calls = []
            for code in codes:
                code = re.sub(r"\bSelf::", "Rules::", code)
                v = "v" if re.search(r"\bv\b", code) else "_"
                o = "op" if re.search(r"\bop\b", code) else "_"
                if code.endswith("\n@VALUE"):
                    code, tail = code[: -len("\n@VALUE")], ""
                elif code.endswith("\n@OK"):
                    code, tail = code[: -len("\n@OK")], "\nOk(())"
                else:
                    tail = "" if re.search(r"(^|\n)return [^\n]*;$", code) else "\nOk(())"
                calls.append(f"cx.check(|{v}, {o}| {{\n{indent(code + tail, 4)}\n}})")
            body = "?;\n".join(calls)
            impl = f"\nimpl crate::VerifyOp for {ty} {{\n    fn verify(&self, cx: &crate::VerifyCx<'_, '_>) -> Result<(), crate::Invalid> {{\n{indent(body, 8)}\n    }}\n}}\n"
            at = t.find("#[cfg(test)]")
            at = len(t) if at < 0 else at
            t = t[:at].rstrip("\n") + "\n" + impl + ("\n" if at < len(t) else "") + t[at:]
            allcode = "\n".join(codes)
            imports = []
            if "Self::" in allcode:
                imports.append(f"use super::_verify::{self.rules} as Rules;")
            for n in sorted(tops):
                if re.search(rf"\b{n}\b", allcode):
                    imports.append(f"use super::_verify::{n};")
                    needed_tops.add(n)
            for n, path in sorted(uses.items()):
                if n in ("DialectRules", "VerifyCx"):
                    continue
                hit = re.search(rf"\b{n}\b", allcode) or (n == "ToString" and ".to_string()" in allcode)
                if hit and not re.search(rf"^use [^;]*\b{n}\b[^;]*;", t, re.M):
                    imports.append(f"use {path};")
            if imports:
                um = list(re.finditer(r"^use [^;]*;\n", t, re.M))
                at = um[-1].end() if um else 0
                t = t[:at] + "".join(i + "\n" for i in imports) + t[at:]
            f.write_text(t)
        s = self.s
        for a, b, r in sorted(self.cut, reverse=True):
            s = s[:a] + r + s[b:]
        # what the op files use of `_verify.rs` is seen from them
        s = re.sub(rf"(\nimpl {self.rules} \{{)", r"\1", s)
        for im in list(re.finditer(rf"\nimpl {self.rules} \{{", s))[::-1]:
            e = rustsrc.close(s, im.end() - 1)
            block = s[im.end():e]
            block = re.sub(r"\n(    (?:#\[inline\]\n    )?)fn ", r"\n\1pub(super) fn ", block)
            s = s[:im.end()] + block + s[e:]
        s = self.prune(s)
        s = re.sub(rf"(?m)^struct {self.rules};", f"pub(crate) struct {self.rules};", s)
        for n in needed_tops:
            s = re.sub(rf"(?m)^((?:const|fn|struct|enum|type|static) {n}\b)", r"pub(super) \1", s)
            sm = re.search(rf"(?m)^pub(?:\([^)]*\))? struct {n}\b[^{{;(]*\{{", s)
            if sm:
                e = rustsrc.close(s, sm.end() - 1)
                s = s[:sm.end()] + re.sub(r"\n(\s+)(\w+):", r"\n\1pub(super) \2:", s[sm.end():e]) + s[e:]
            s = re.sub(rf"(keywords! \{{\s*)(enum {n}\b)", r"\1pub(super) \2", s)
        self.path.write_text(s)


def main():
    for name in sys.argv[1:]:
        d = Dialect(name)
        seen = set()
        for f in d.entry():
            d.walk(f, seen)
        d.apply()
        print(f"{name}: {len(d.checks)} ops moved" + ("; left: " + "; ".join(d.left) if d.left else ""))


if __name__ == "__main__":
    main()
