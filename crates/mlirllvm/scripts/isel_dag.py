"""The SelectionDAG patterns of a target, for `isel.py`: what `llvm-tblgen -gen-dag-isel` matches
(its `Src` / `Dst` comments, the patterns with tblgen's types inferred, in the matcher's order) and
the pattern predicates on the way to each (`OPC_CheckPatternPredicate`), kept when the subtarget
has them, their types are scalar, and every node is one the target's lowering builds."""

import re
import sys

# The nodes each target's lowering (`src/codegen/<t>/dag.rs`, as `X86ISelLowering` /
# `AArch64ISelLowering` would leave them) builds from the llvm dialect.
LOWERED = {
    "x86_64": set("""bb add sub mul and or xor shl srl sra ld st imm timm fpimm X86cmp X86setcc X86brcond X86cmov
        trunc zext sext fadd fsub fmul fdiv fsqrt sint_to_fp fp_to_sint fpextend fpround bitconvert""".split()),
    "aarch64": set("""bb add sub mul and or xor shl srl sra ld st imm timm fpimm trunc zext sext fadd fsub fmul fdiv
        fsqrt fma sint_to_fp uint_to_fp fp_to_sint fp_to_uint fpextend fpround bitconvert AArch64brcond AArch64csel
        AArch64sub_flag fneg vector_extract vector_insert AArch64dup AArch64duplane8 AArch64duplane16 AArch64duplane32
        AArch64duplane64 AArch64rev16 AArch64rev32 AArch64rev64 AArch64ext AArch64zip1 AArch64zip2 AArch64uzp1 AArch64uzp2
        AArch64trn1 AArch64trn2 AArch64uaddv""".split()),
    # The fast selector alone so far: their lowerings build no nodes.
    "x86": set(),
    "mips32": set(),
    "mips64": set(),
    "riscv32": set(),
}

# Pseudo instructions a pattern may give, and what each is (`X86InstrInfo::expandPostRAPseudo`).
PSEUDO = {"x86_64": {"MOV32r0"}, "aarch64": set(), "x86": {"MOV32r0"}, "mips32": set(), "mips64": set(), "riscv32": set()}

# The nodes of a result that are not instructions.
SPECIAL = {"EXTRACT_SUBREG", "INSERT_SUBREG", "SUBREG_TO_REG", "IMPLICIT_DEF", "COPY", "COPY_TO_REGCLASS"}

SCALAR = {"i1": "I1", "i8": "I8", "i16": "I16", "i32": "I32", "i64": "I64", "f32": "F32", "f64": "F64", "iPTR": "I64"}

# The vector types a target's lowering keeps (`Legal::vectors`), as `Mvt` names them: NEON's 64-
# and 128-bit ones.
VECTOR = {
    "aarch64": {"v8i8": "V8I8", "v16i8": "V16I8", "v4i16": "V4I16", "v8i16": "V8I16", "v2i32": "V2I32", "v4i32": "V4I32",
                "v2i64": "V2I64", "v2f32": "V2F32", "v4f32": "V4F32", "v2f64": "V2F64"},
}
UNTYPED = {"isVoid", "Other", "untyped"}

TOK = re.compile(r"\s*(\(|\)|,|<<P:\w+>>|<<X:\w+>>|\{ \*:\[[^\]]*\] \}|:|\$\w+|-?\d+|[A-Za-z_][\w.]*|\?)")
OFF = re.compile(r"^/\*\s*(\d+)\*/(.*)$")


def tokens(s):
    out, i = [], 0
    while i < len(s):
        m = TOK.match(s, i)
        if not m or m.end() == i:
            if s[i].isspace():
                i += 1
                continue
            raise ValueError(s[i:])
        out.append(m.group(1))
        i = m.end()
    return out


def parse(s):
    """A pattern's text as a tree: {op, ty, kids, preds, name} or {leaf, ty, preds, name}."""
    t, pos = tokens(s), [0]

    def peek(k=0):
        return t[pos[0] + k] if pos[0] + k < len(t) else None

    def take():
        pos[0] += 1
        return t[pos[0] - 1]

    def types():
        ty = []
        while peek() == ":" and (peek(1) or "").startswith("{"):
            take()
            ty.append(take()[5:-3])
        return ty

    def item():
        if peek() == "(":
            take()
            n = {"op": take(), "kids": []}
            n["ty"] = types()
            while peek() != ")":
                if peek() == ",":
                    take()
                    continue
                n["kids"].append(item())
            take()
        else:
            n = {"leaf": take()}
            n["ty"] = types()
        n["preds"] = []
        while (peek() or "").startswith("<<"):
            n["preds"].append(take()[4:-2].removeprefix("Predicate_"))
        if peek() == ":" and (peek(1) or "").startswith("$"):
            take()
            n["name"] = take()[1:]
        return n

    r = item()
    if pos[0] != len(t):
        raise ValueError(s)
    return r


def read(text):
    """(src text, complexity, pattern predicates, dst text) in the matcher's order."""
    stack, pats, last = [], [], None
    for line in text.splitlines():
        m = OFF.match(line)
        if m:
            o, rest = int(m[1]), m[2]
            while stack and o >= stack[-1][0]:
                stack.pop()
            e = re.search(r"// ->(\d+)\s*$", rest)
            if e and ("Scope" in rest or "Switch" in rest):
                stack.append([int(e[1]), []])
            elif "OPC_CheckPatternPredicate" in rest:
                stack[-1][1].append(re.search(r"//\s*(.*)$", rest)[1])
            continue
        s = line.strip()
        if s.startswith("// Src:"):
            src, cx = s[8:].rsplit(" - Complexity = ", 1)
            last = [src, int(cx), [p for _, ps in stack for p in ps]]
        elif s.startswith("// Dst:") and last:
            last.append(s[8:])
            pats.append(last)
            last = None
    return pats


def walk(n):
    yield n
    for k in n.get("kids", []):
        yield from walk(k)


def scalar(n):
    return all(x.strip() in SCALAR or x.strip() in UNTYPED for t in n["ty"] for x in t.split(","))


def mvt(n):
    t = n["ty"][0] if n["ty"] else None
    return f"Some(Mvt::{SCALAR[t]})" if t in SCALAR else "None"


def pointer(iptr):
    """`iPTR` as the backend's pointers are."""
    SCALAR["iPTR"] = iptr


def vectors(target):
    """The target's vector types among the ones patterns may have."""
    for k in [k for k in SCALAR if k.startswith("v")]:
        del SCALAR[k]
    SCALAR.update(VECTOR.get(target, {}))


def combines(target):
    """Patterns LLVM forms after selection (`MachineCombiner`'s multiply-accumulates), as
    `-gen-dag-isel` writes its own: a product added to or taken from a value, the product used
    there alone."""
    if target != "aarch64":
        return ""
    out = []
    for w, rc, t in (("W", "GPR32", "i32"), ("X", "GPR64", "i64")):
        v = lambda n: f"{rc}:{{ *:[{t}] }}:${n}"
        mul = f"(mul:{{ *:[{t}] }} {v('Rn')}, {v('Rm')})"
        for src, inst in ((f"(add:{{ *:[{t}] }} {v('Ra')}, {mul})", "MADD"), (f"(add:{{ *:[{t}] }} {mul}, {v('Ra')})", "MADD"), (f"(sub:{{ *:[{t}] }} {v('Ra')}, {mul})", "MSUB")):
            out.append(f"// Src: {src} - Complexity = 9")
            out.append(f"// Dst: ({inst}{w}rrr:{{ *:[{t}] }} {v('Rn')}, {v('Rm')}, {v('Ra')})")
    return "\n".join(out)


class Dag:
    """The kept patterns of one target and the names they use, ready to write as Rust."""

    def __init__(self, rec, target, text, holds, camel, encodable, expand, iptr="I64", illegal=()):
        pointer(iptr)
        vectors(target)
        self.rec, self.target, self.camel, self.expand = rec, target, camel, expand
        self.sd, self.preds, self.complex, self.xforms, self.subregs = set(), set(), set(), set(), set()
        self.insts, self.classes, self.regs = set(), set(), set()
        self.kept = []
        seen = set()
        for src_text, cx, conds, dst_text in read(text) + read(combines(target)):
            try:
                src, dst = parse(src_text), parse(dst_text)
            except ValueError:
                continue
            if not all(scalar(n) for n in walk(src)) or not all(scalar(n) for n in walk(dst)):
                continue
            # A type the target has no registers for (`i64` on a 32-bit target).
            if any(SCALAR.get(x.strip()) in illegal for n in [*walk(src), *walk(dst)] for t in n["ty"] for x in t.split(",")):
                continue
            try:
                if not all(holds(c) for c in conds):
                    continue
            except SystemExit:
                continue
            if not all(n["op"] in LOWERED[target] or self.rec.isa(n["op"], "ComplexPattern") for n in walk(src) if "op" in n):
                continue
            if not self.result_ok(dst, encodable):
                continue
            try:
                names = self.names(src)
                self.src(src, names)
                self.dst(dst, names)
            except ValueError:
                continue
            key = (src_text, dst_text)
            if key in seen:
                continue
            seen.add(key)
            self.kept.append((src, dst, cx))
        for src, dst, _ in self.kept:
            for n in walk(src):
                if "op" in n and self.rec.isa(n["op"], "ComplexPattern"):
                    self.complex.add(n["op"])
                elif "op" in n:
                    self.sd.add(n["op"])
                elif self.rec.isa(n["leaf"], "ComplexPattern"):
                    self.complex.add(n["leaf"])
                elif self.rec.isa(n["leaf"], "Register"):
                    self.regs.add(n["leaf"])
                elif self.rec.reg_class(n["leaf"]):
                    self.classes.add(self.rec.reg_class(n["leaf"]))
                self.preds.update(n["preds"])
            for n in walk(dst):
                op = n.get("op")
                if op and self.rec.isa(op, "Instruction") and op not in SPECIAL:
                    self.insts.add(op)
                    if op in self.expand:
                        self.insts.add(self.expand[op])
                elif op and self.rec.isa(op, "SDNodeXForm"):
                    self.xforms.add(op)
                leaf = n.get("leaf")
                if leaf and self.rec.isa(leaf, "SubRegIndex"):
                    self.subregs.add(leaf)
                elif leaf and self.rec.isa(leaf, "Register"):
                    self.regs.add(leaf)
                elif leaf and self.rec.reg_class(leaf):
                    self.classes.add(self.rec.reg_class(leaf))

    def result_ok(self, dst, encodable):
        for n in walk(dst):
            op = n.get("op")
            if not op or op in SPECIAL or op in ("imm", "timm", "fpimm", "bb") or self.rec.isa(op, "SDNodeXForm"):
                continue
            if not self.rec.isa(op, "Instruction"):
                return False
            if op not in PSEUDO[self.target] and op not in self.expand and not encodable(op):
                return False
        return True

    def names(self, src):
        out = []
        for n in walk(src):
            if "op" in n and self.rec.isa(n["op"], "ComplexPattern"):
                continue
            if "name" in n and n["name"] not in out:
                out.append(n["name"])
        return out

    def src(self, n, names):
        name = f"Some({names.index(n['name'])})" if "name" in n else "None"
        preds = "&[" + ", ".join(f"Pred::{self.camel(p)}" for p in n["preds"]) + "]"
        if "op" in n and self.rec.isa(n["op"], "ComplexPattern"):
            subs = [k.get("name") for k in n["kids"]]
            if None in subs or any("op" in k for k in n["kids"]):
                raise ValueError("a complex pattern over nodes")
            return f"DagSrc::Complex {{ pat: Complex::{self.camel(n['op'])}, names: &[{', '.join(str(names.index(x)) for x in subs)}] }}"
        if "op" in n:
            kids = ", ".join(self.src(k, names) for k in n["kids"])
            return f"DagSrc::Node {{ op: Sd::{self.camel(n['op'])}, vt: {mvt(n)}, kids: &[{kids}], preds: {preds}, name: {name} }}"
        leaf = n["leaf"]
        if re.fullmatch(r"-?\d+", leaf):
            return f"DagSrc::Int({leaf})"
        if self.rec.isa(leaf, "ComplexPattern"):
            return f"DagSrc::Complex {{ pat: Complex::{self.camel(leaf)}, names: &[{names.index(n['name'])}] }}"
        if self.rec.isa(leaf, "Register"):
            return f"DagSrc::Phys(Reg::{leaf})"
        if leaf == "bb":
            return f"DagSrc::Bb({names.index(n['name'])})"
        cls = self.rec.reg_class(leaf)
        if cls:
            return f"DagSrc::Class {{ class: Class::{cls}, vt: {mvt(n)}, preds: {preds}, name: {name} }}"
        if leaf == "?":
            return f"DagSrc::Any {{ name: {name} }}"
        raise ValueError(f"source leaf {leaf}")

    def dst(self, n, names):
        if "op" in n:
            op, kids = n["op"], [self.dst(k, names) for k in n["kids"]]
            if op in ("imm", "timm", "fpimm", "bb"):
                return f"DagDst::Ref({names.index(n['name'])})"
            if op == "EXTRACT_SUBREG":
                return f"DagDst::Extract(&{kids[0]}, {kids[1]})"
            if op == "INSERT_SUBREG":
                return f"DagDst::Insert(&{kids[0]}, &{kids[1]}, {kids[2]})"
            if op == "SUBREG_TO_REG":
                return f"DagDst::SubregToReg(&{kids[-2]}, {kids[-1]})"
            if op == "IMPLICIT_DEF":
                return f"DagDst::ImplicitDef({mvt(n)})"
            if op in ("COPY", "COPY_TO_REGCLASS"):
                return f"DagDst::Copy(&{kids[0]})"
            if self.rec.isa(op, "SDNodeXForm"):
                return f"DagDst::XForm(XForm::{self.camel(op)}, &{kids[0]})"
            return f"DagDst::Inst {{ op: Opcode::{op}, vt: {mvt(n)}, kids: &[{', '.join(kids)}] }}"
        leaf = n["leaf"]
        if "name" in n and n["name"] in names:
            return f"DagDst::Ref({names.index(n['name'])})"
        if re.fullmatch(r"-?\d+", leaf):
            return f"DagDst::Int({leaf})"
        if self.rec.isa(leaf, "SubRegIndex"):
            return f"SubReg::{self.camel(leaf)}"
        if self.rec.isa(leaf, "Register"):
            return f"DagDst::Phys(Reg::{leaf})"
        raise ValueError(f"result leaf {leaf}")

    def rust(self):
        out = ["/// The SelectionDAG patterns (`-gen-dag-isel`), in the matcher's order: complexity, then table order.",
               "pub const PATTERNS: &[DagPattern<'_, Opcode, Class, Reg, Pred, Complex, SubReg, XForm>] = &["]
        order = sorted(range(len(self.kept)), key=lambda i: -self.kept[i][2])
        for i in order:
            src, dst, cx = self.kept[i]
            names = self.names(src)
            out.append(f"    DagPattern {{ complexity: {cx}, src: {self.src(src, names)}, dst: {self.dst(dst, names)} }},")
        out += ["];", ""]
        return out
