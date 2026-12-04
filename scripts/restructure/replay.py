#!/usr/bin/env python3
"""SPEC phase 1, P1-3: a move script's `--check <before>`.

The script runs again on the files of commit `before`, kept in memory (no checkout, no copy of the
repository on disk: every file of the repository is read from `before` and every write stays in
memory), and what it writes is compared byte for byte with the commit that made the move: the
commit right after `before` (`before` is the move commit's parent).

    python3 scripts/restructure/<script>.py --check <before> [the script's own arguments]
    python3 scripts/restructure/replay.py <script>.py <before> [the script's own arguments]
    python3 scripts/restructure/replay.py --all       (every move of MOVES)

Exit status 0 when every file the script writes or removes is as the move commit has it.
"""
import builtins
import fnmatch
import io
import os
import pathlib
import re
import runpy
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]


def git(*args, text=True):
    return subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=text, check=True).stdout


class Tree:
    """The files of a commit, read when asked, and the writes on top of them"""

    def __init__(self, rev):
        self.rev = rev
        self.names = set(git("ls-tree", "-r", "--name-only", rev).split("\n")) - {""}
        self.written = {}  # rel -> bytes, or None: removed

    def has(self, rel):
        if rel in self.written:
            return self.written[rel] is not None
        return rel in self.names

    def read(self, rel):
        if rel in self.written:
            if self.written[rel] is None:
                raise FileNotFoundError(rel)
            return self.written[rel]
        if rel not in self.names:
            raise FileNotFoundError(rel)
        return subprocess.run(["git", "cat-file", "blob", f"{self.rev}:{rel}"], cwd=ROOT, capture_output=True, check=True).stdout

    def write(self, rel, data):
        self.written[rel] = data

    def remove(self, rel):
        if not self.has(rel):
            raise FileNotFoundError(rel)
        self.written[rel] = None

    def files(self):
        out = {n for n in self.names if self.written.get(n, b"") is not None}
        return out | {n for n, d in self.written.items() if d is not None}

    def is_dir(self, rel):
        pre = rel.rstrip("/") + "/" if rel else ""
        return rel == "" or any(f.startswith(pre) for f in self.files())


def rel_of(p):
    """`p` relative to the repository, or None outside it"""
    try:
        r = pathlib.Path(os.path.abspath(os.fspath(p))).relative_to(ROOT)
    except ValueError:
        return None
    r = r.as_posix()
    return "" if r == "." else r


def pattern(glob_):
    out, i = "", 0
    while i < len(glob_):
        if glob_.startswith("**/", i):
            out += "(?:.*/)?"
            i += 3
        elif glob_[i] == "*":
            out += "[^/]*"
            i += 1
        elif glob_[i] == "?":
            out += "[^/]"
            i += 1
        else:
            out += re.escape(glob_[i])
            i += 1
    return re.compile(out + r"\Z")


def install(tree):
    P = pathlib.Path
    real = {n: getattr(P, n) for n in ["read_text", "read_bytes", "write_text", "write_bytes", "exists", "is_file", "is_dir", "iterdir", "glob", "rglob", "unlink", "mkdir", "rmdir", "rename"]}
    real_open, real_run = builtins.open, subprocess.run
    real_os = {n: getattr(os.path, n) for n in ["exists", "isfile", "isdir"]}
    real_makedirs, real_listdir, real_remove = os.makedirs, os.listdir, os.remove

    def mine(p):
        return rel_of(p) is not None

    def read_text(self, encoding=None, errors=None, newline=None):
        return tree.read(rel_of(self)).decode(encoding or "utf-8") if mine(self) else real["read_text"](self, encoding, errors)

    def read_bytes(self):
        return tree.read(rel_of(self)) if mine(self) else real["read_bytes"](self)

    def write_text(self, data, encoding=None, errors=None, newline=None):
        if mine(self):
            tree.write(rel_of(self), data.encode(encoding or "utf-8"))
            return len(data)
        return real["write_text"](self, data, encoding, errors)

    def write_bytes(self, data):
        if mine(self):
            tree.write(rel_of(self), bytes(data))
            return len(data)
        return real["write_bytes"](self, data)

    def exists(self, **_):
        r = rel_of(self)
        return (tree.has(r) or tree.is_dir(r)) if r is not None else real["exists"](self)

    def is_file(self, **_):
        r = rel_of(self)
        return tree.has(r) if r is not None else real["is_file"](self)

    def is_dir(self, **_):
        r = rel_of(self)
        return tree.is_dir(r) if r is not None else real["is_dir"](self)

    def iterdir(self):
        r = rel_of(self)
        if r is None:
            yield from real["iterdir"](self)
            return
        pre = r + "/" if r else ""
        seen = set()
        for f in sorted(tree.files()):
            if f.startswith(pre):
                head = f[len(pre):].split("/", 1)[0]
                if head not in seen:
                    seen.add(head)
                    yield self / head

    def glob(self, pat, **_):
        r = rel_of(self)
        if r is None:
            yield from real["glob"](self, pat)
            return
        pre = r + "/" if r else ""
        rx = pattern(pat)
        cands = set(tree.files())
        dirs = {"/".join(f.split("/")[:k]) for f in cands for k in range(1, f.count("/") + 1)}
        for f in sorted(cands | dirs):
            if f.startswith(pre) and rx.match(f[len(pre):]):
                yield ROOT / f

    def rglob(self, pat, **_):
        if not mine(self):
            yield from real["rglob"](self, pat)
            return
        yield from glob(self, "**/" + pat)

    def unlink(self, missing_ok=False):
        r = rel_of(self)
        if r is None:
            return real["unlink"](self, missing_ok)
        try:
            tree.remove(r)
        except FileNotFoundError:
            if not missing_ok:
                raise

    def mkdir(self, *a, **k):
        if not mine(self):
            return real["mkdir"](self, *a, **k)

    def rmdir(self):
        if not mine(self):
            return real["rmdir"](self)

    def rename(self, target):
        r, t = rel_of(self), rel_of(target)
        if r is None:
            return real["rename"](self, target)
        if tree.has(r):
            tree.write(t, tree.read(r))
            tree.remove(r)
        else:  # a directory: each file under it
            for f in sorted(tree.files()):
                if f.startswith(r + "/"):
                    tree.write(t + f[len(r):], tree.read(f))
                    tree.remove(f)
        return P(target)

    for n, f in dict(read_text=read_text, read_bytes=read_bytes, write_text=write_text, write_bytes=write_bytes, exists=exists, is_file=is_file, is_dir=is_dir, iterdir=iterdir, glob=glob, rglob=rglob, unlink=unlink, mkdir=mkdir, rmdir=rmdir, rename=rename).items():
        setattr(P, n, f)

    class Sink(io.StringIO):
        def __init__(self, rel, binary):
            super().__init__()
            self.rel, self.binary = rel, binary

        def close(self):
            tree.write(self.rel, self.getvalue().encode())
            super().close()

        def __exit__(self, *a):
            self.close()

    def open_(file, mode="r", *a, **k):
        r = rel_of(file) if isinstance(file, (str, os.PathLike)) else None
        if r is None:
            return real_open(file, mode, *a, **k)
        if "w" in mode or "a" in mode:
            s = Sink(r, "b" in mode)
            if "a" in mode and tree.has(r):
                s.write(tree.read(r).decode())
            return s
        data = tree.read(r)
        return io.BytesIO(data) if "b" in mode else io.StringIO(data.decode())

    builtins.open = open_
    os.path.exists = lambda p: exists(pathlib.Path(p)) if mine(p) else real_os["exists"](p)
    os.path.isfile = lambda p: is_file(pathlib.Path(p)) if mine(p) else real_os["isfile"](p)
    os.path.isdir = lambda p: is_dir(pathlib.Path(p)) if mine(p) else real_os["isdir"](p)
    os.makedirs = lambda p, *a, **k: None if mine(p) else real_makedirs(p, *a, **k)
    os.listdir = lambda p=".": [c.name for c in iterdir(pathlib.Path(p))] if mine(p) else real_listdir(p)
    os.remove = lambda p: unlink(pathlib.Path(p)) if mine(p) else real_remove(p)

    def run(args, *a, **k):
        if isinstance(args, (list, tuple)) and args[:1] == ["git"]:
            cmd = args[1] if len(args) > 1 else ""
            out = ""
            if cmd == "mv":
                src, dst = [x for x in args[2:] if not x.startswith("-")][-2:]
                rename(pathlib.Path(ROOT / src), ROOT / dst)
            elif cmd == "rm":
                for x in args[2:]:
                    if not x.startswith("-"):
                        try:
                            tree.remove(rel_of(ROOT / x))
                        except FileNotFoundError:
                            pass
            elif cmd == "diff":
                out = ""  # the tree of `before` has no changes of anyone's
            elif cmd == "add":
                out = ""
            else:
                return real_run(args, *a, **k)
            text = k.get("text") or k.get("universal_newlines")
            return subprocess.CompletedProcess(args, 0, out if text else out.encode(), "" if text else b"")
        return real_run(args, *a, **k)

    subprocess.run = run


def check(script, argv):
    """Runs `script` on the tree of the commit after `--check` in `argv`; compares with the move
    commit"""
    argv = list(argv)
    i = argv.index("--check")
    before = argv[i + 1]
    rest = argv[1:i] + argv[i + 2:]
    script = pathlib.Path(script).resolve()
    srel = script.relative_to(ROOT).as_posix()
    after = git("rev-list", "--reverse", "--ancestry-path", f"{before}..HEAD").split()
    if not after:
        print(f"replay: no commit comes after {before}")
        return 2
    after = after[0]
    tree = Tree(before)
    install(tree)
    sys.argv = [str(script), *rest]
    out = io.StringIO()
    so = sys.stdout
    sys.stdout = out
    try:
        runpy.run_path(str(script), run_name="__main__")
    except SystemExit as e:
        if e.code not in (None, 0):
            sys.stdout = so
            print(out.getvalue())
            print(f"replay: {srel} exited with {e.code}")
            return 2
    finally:
        sys.stdout = so
    want = set(git("ls-tree", "-r", "--name-only", after).split("\n")) - {""}
    bad = []
    for rel, data in sorted(tree.written.items()):
        if data is None:
            if rel in want:
                bad.append(f"removed, but {after[:8]} has it: {rel}")
            continue
        if rel not in want:
            bad.append(f"written, but {after[:8]} has no such file: {rel}")
            continue
        got = subprocess.run(["git", "cat-file", "blob", f"{after}:{rel}"], cwd=ROOT, capture_output=True).stdout
        if got != data:
            if rel in KNOWN.get((script.name, after[:8]), ()):
                print(f"replay: differs from {after[:8]} (known: the commit holds more than the move): {rel}")
                continue
            bad.append(f"differs from {after[:8]}: {rel}")
    changed = len([1 for d in tree.written.values()])
    for b in bad[:40]:
        print("replay: " + b)
    print(f"replay: {srel} on {before[:8]}: {changed} files written or removed, {len(bad)} unlike {after[:8]}")
    return 1 if bad else 0


# each move: the script, and the commit that made the move (its `--check` runs on that commit's
# parent)
MOVES = [
    ("split_ops.py", "e1a3225b"),
    ("annotate_traits.py", "f8c53d3b"),
    ("annotate_ods.py", "dc0cfac9"),
    ("merge_dialects.py", "3a2a30f2"),
    ("fix_merged_dialects.py", "a7af53e0"),
    ("expand_families.py", "60c446f4"),
    ("move_verifiers.py", "7c9c8f4b"),
    ("executor_api_tests.py", "9147289b"),
    ("merge_core.py", "3c06f745"),
    ("split_interfaces.py", "4faa23e0"),
    ("ods_result_names.py", "b873e6cd"),
    ("spirv_scopes.py", "e382aff5"),
    ("spirv_tosa_formats.py", "ec5a624b"),
    ("llvm_lowerings_to_mlirpass.py", "8f07fe47"),
    ("default_dialects.py", "253b31e7"),
    ("split_leftover_ops.py", "516a8ccb"),
    ("drop_tblgen_headers.py", "e2f0bc17"),
    ("nostd_test.py", "4d1bc6f7"),
    ("test_dialect_to_mlirformat.py", "19f80e93"),
    ("rocdl_cache_policy_defaults.py", "734b2163"),
]

# the files a move commit changed beyond its script: (script, move) -> paths. 253b31e7 also holds
# test cases another session appended to these op files
KNOWN = {
    ("default_dialects.py", "253b31e7"): ("crates/mlirformat/src/dialects/pdl/rewrite.rs", "crates/mlirformat/src/dialects/transform/foreach.rs"),
}


def check_all():
    """Every move of `MOVES`, each in a process of its own"""
    bad = 0
    for script, move in MOVES:
        p = subprocess.run([sys.executable, __file__, str(ROOT / "scripts/restructure" / script), f"{move}^"], cwd=ROOT, capture_output=True, text=True)
        print((p.stdout.strip().split("\n") or [""])[-1] or p.stderr.strip().split("\n")[-1])
        bad += p.returncode != 0
    print(f"replay: {len(MOVES) - bad} of {len(MOVES)} moves reproduced")
    return 1 if bad else 0


if __name__ == "__main__":
    if sys.argv[1:] == ["--all"]:
        sys.exit(check_all())
    if len(sys.argv) < 3:
        print(__doc__)
        sys.exit(2)
    script, before, *rest = sys.argv[1:]
    sys.exit(check(script, [script, *rest, "--check", before]))
