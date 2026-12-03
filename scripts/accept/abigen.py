#!/usr/bin/env python3
"""M4: writes the ABI conformance programs, a caller and a callee translation unit.

    abigen.py <out-dir> [count] [seed]

callee.c defines `count` functions of random signatures (scalars of every width and signedness,
float / double, pointers, small / mixed / HFA / large structs by value, variadic ones). Each prints
a hash of every argument it got and returns a value made from that hash. caller.c calls each with
fixed arguments and prints a hash of what came back. Compiling one side with the system compiler
and the other with mlirpass must print what the system compiler prints for both.
"""
import os
import random
import sys

SCALARS = {
    # name: (C type, kind, promoted type for `...`)
    "i8": ("int8_t", "int", "int"),
    "u8": ("uint8_t", "int", "int"),
    "i16": ("int16_t", "int", "int"),
    "u16": ("uint16_t", "int", "int"),
    "i32": ("int32_t", "int", "int32_t"),
    "u32": ("uint32_t", "int", "uint32_t"),
    "i64": ("int64_t", "int", "int64_t"),
    "u64": ("uint64_t", "int", "uint64_t"),
    "f32": ("float", "float", "double"),
    "f64": ("double", "double", "double"),
    "ptr": ("const int32_t *", "ptr", "const int32_t *"),
}

# Structs: name -> fields (scalar name, or (scalar name, array length)).
STRUCTS = {
    "S1": ["i8"],
    "S2": ["i16", "i8"],
    "S3": ["i32", "i32"],
    "S4": ["i8", "i32", "f32", "i16"],
    "S5": ["f32", "f32"],
    "S6": ["f32", "f32", "f32", "f32"],
    "S7": ["f64", "f64"],
    "S8": ["f64", "f64", "f64"],
    "S9": [("i64", 5), "i8"],
    "S10": ["f64", "i32"],
    "S11": [("u8", 3)],
    "S12": ["f32", "i32"],
    "S13": ["i32", "f64", "i8"],
    "S14": ["u16", "u16", "u16"],
    "S15": [("f64", 4)],
}


def ctype(t):
    return f"struct {t}" if t in STRUCTS else SCALARS[t][0]


def fields(t):
    """(access path, scalar name) of every scalar in `t`."""
    out = []
    for k, f in enumerate(STRUCTS[t]):
        if isinstance(f, tuple):
            out += [(f".f{k}[{j}]", f[0]) for j in range(f[1])]
        else:
            out.append((f".f{k}", f))
    return out


def literal(rng, s):
    kind = SCALARS[s][1]
    if kind == "float":
        return f"{rng.randint(-4000, 4000) / 8}f"
    if kind == "double":
        return f"{rng.randint(-400000, 400000) / 16}"
    if kind == "ptr":
        return f"&G[{rng.randint(0, 15)}]"
    bits = int(s[1:])
    if s[0] == "u":
        v = rng.randint(0, (1 << bits) - 1)
        return f"UINT{bits}_C({v})" if bits == 64 else str(v)
    v = rng.randint(-(1 << (bits - 1)), (1 << (bits - 1)) - 1)
    if bits == 64:
        return f"INT64_C({v})"
    return f"({SCALARS[s][0]})({v})"


def value(rng, t):
    if t in SCALARS:
        return literal(rng, t)
    parts = []
    for f in STRUCTS[t]:
        if isinstance(f, tuple):
            parts.append("{" + ", ".join(literal(rng, f[0]) for _ in range(f[1])) + "}")
        else:
            parts.append(literal(rng, f))
    return f"(struct {t}){{{', '.join(parts)}}}"


def mix(expr, s):
    """A statement folding scalar `expr` of type `s` into `h`."""
    kind = SCALARS[s][1]
    if kind == "float":
        return f"h = mixf(h, {expr});"
    if kind == "double":
        return f"h = mixd(h, {expr});"
    if kind == "ptr":
        return f"h = mix(h, (uint64_t)(int64_t)*({expr}));"
    return f"h = mix(h, (uint64_t)(int64_t)({expr}));" if s[0] == "i" else f"h = mix(h, (uint64_t)({expr}));"


def mix_value(name, t):
    if t in SCALARS:
        return [mix(name, t)]
    return [mix(name + p, s) for p, s in fields(t)]


def make(name, s, k):
    """An expression of scalar type `s` made from `h` (the `k`-th one made)."""
    kind = SCALARS[s][1]
    sh = (k * 11) % 48
    if kind == "float":
        return f"(float)(int)((h >> {sh}) & 0x3ff) / 4"
    if kind == "double":
        return f"(double)(int64_t)((h >> {sh}) & 0xfffff) / 16"
    if kind == "ptr":
        return f"&G[(h >> {sh}) & 15]"
    return f"({SCALARS[s][0]})(h >> {sh})"


PRELUDE = r"""#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
"""

HELPERS = r"""
static uint64_t mix(uint64_t h, uint64_t v) { return (h ^ v) * UINT64_C(0x100000001b3) + (h >> 29); }
static uint64_t mixf(uint64_t h, float f) { uint32_t b; memcpy(&b, &f, 4); return mix(h, b); }
static uint64_t mixd(uint64_t h, double d) { uint64_t b; memcpy(&b, &d, 8); return mix(h, b); }
"""


def main():
    out = sys.argv[1]
    count = int(sys.argv[2]) if len(sys.argv) > 2 else 300
    rng = random.Random(int(sys.argv[3]) if len(sys.argv) > 3 else 4)
    names = list(SCALARS) + list(STRUCTS)
    structs = "".join(
        "struct %s { %s };\n" % (n, " ".join(f"{SCALARS[f[0]][0]} f{k}[{f[1]}];" if isinstance(f, tuple) else f"{SCALARS[f][0]} f{k};" for k, f in enumerate(fs)))
        for n, fs in STRUCTS.items()
    )
    # ABI_ONLY=3,17: main calls only these (to look at one signature); the functions are the same.
    only = {int(k) for k in os.environ.get("ABI_ONLY", "").split(",") if k}
    decls, callee, caller = [], [], []
    for i in range(count):
        variadic = rng.random() < 0.2
        nargs = rng.randint(0, 14) if rng.random() < 0.3 else rng.randint(0, 6)
        # Some all-float signatures, past the float registers.
        pool = ["f32", "f64", "S5", "S6", "S7", "S8"] if rng.random() < 0.1 else names
        args = [rng.choice(pool) for _ in range(nargs)]
        ret = rng.choice(["void"] + names)
        rt = "void" if ret == "void" else ctype(ret)
        if variadic:
            nfixed = rng.randint(1, max(1, min(3, nargs))) if nargs else 0
            fixed = ["i32"] + args[:nfixed]
            rest = args[nfixed:]
            params = ", ".join(f"{ctype(t)} a{k}" for k, t in enumerate(fixed)) + ", ..."
        else:
            fixed, rest = args, []
            params = ", ".join(f"{ctype(t)} a{k}" for k, t in enumerate(fixed)) or "void"
        decls.append(f"{rt} f{i}({params});")
        body = [f"    uint64_t h = {i + 1};"]
        for k, t in enumerate(fixed):
            body += ["    " + s for s in mix_value(f"a{k}", t)]
        if variadic:
            body.append(f"    va_list ap; va_start(ap, a{len(fixed) - 1});")
            for k, t in enumerate(rest):
                vt = SCALARS[t][2] if t in SCALARS else ctype(t)
                body.append(f"    {{ {vt} v = va_arg(ap, {vt}); {' '.join(mix_value('v', t) if t not in SCALARS else [mix(f'({ctype(t)})v', t)])} }}")
            body.append("    va_end(ap);")
        body.append(f'    printf("f{i} %016llx\\n", (unsigned long long)h);')
        if ret != "void":
            if ret in SCALARS:
                body.append(f"    return {make('h', ret, 0)};")
            else:
                body.append(f"    {rt} r;")
                body += [f"    r{p} = {make('h', s, k + 1)};" for k, (p, s) in enumerate(fields(ret))]
                body.append("    return r;")
        callee.append(f"{rt} f{i}({params}) {{\n" + "\n".join(body) + "\n}\n")
        vals = [value(rng, t) for t in fixed]
        if variadic:
            vals[0] = str(len(rest))
            vals += [f"({SCALARS[t][2]})({value(rng, t)})" if t in SCALARS else value(rng, t) for t in rest]
        call = f"f{i}({', '.join(vals)})"
        if only and i not in only:
            continue
        if ret == "void":
            caller.append(f"    {call};")
        else:
            caller.append(f"    {{ {rt} r = {call}; uint64_t h = 0; {' '.join(mix_value('r', ret))} printf(\"r{i} %016llx\\n\", (unsigned long long)h); }}")
    gdecl = "extern const int32_t G[16];\n"
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, "callee.c"), "w") as f:
        f.write(PRELUDE + structs + gdecl + HELPERS + "\n" + "\n".join(callee))
    with open(os.path.join(out, "caller.c"), "w") as f:
        f.write(PRELUDE + structs + "const int32_t G[16] = {" + ", ".join(str(rng.randint(-99999, 99999)) for _ in range(16)) + "};\n"
                + HELPERS + "\n" + "\n".join(decls) + "\n\nint main(void) {\n    setvbuf(stdout, NULL, _IONBF, 0);\n" + "\n".join(caller) + "\n    return 0;\n}\n")


if __name__ == "__main__":
    main()
