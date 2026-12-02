#!/usr/bin/env bash
# Builds every corpus program with a target's own compiler at -O0, runs it, and writes what it
# printed and its exit status to tests/e2e/expected/<program>.<target>.out: the references our
# compiler's programs are compared with. Link-only targets are just linked.
#   ref.sh <target>...      (ELF targets run in the container: m0.sh starts it)
set -u
. "$(dirname "$0")/lib.sh"
mkdir -p "$E2E/expected" "$OUT/ref"
fail=0
for t in "$@"; do
    cc=$(cc_of "$t"); cxx=$(cxx_of "$t"); run=$(runner_of "$t")
    while read -r name srcs; do
        if skipped "$t" "$name"; then continue; fi
        bin=$OUT/ref/$name.$t
        case $srcs in *.cpp) c=$cxx ;; *) c=$cc ;; esac
        if [ -z "$c" ]; then echo "SKIP $t $name: no C++ compiler"; continue; fi
        files=""; for s in $srcs; do files="$files $E2E/$s"; done
        extra=""; case $name in mathlib | complexnum | minmax | nbody) extra="-lm" ;; esac
        if ! $c -O0 -w $files -o "$bin" $extra 2> "$bin.err"; then
            echo "FAIL build $t $name: $(head -3 "$bin.err" | tr '\n' ' ')"; fail=1; continue
        fi
        case " $TARGETS_LINK_ONLY " in *" $t "*) echo "ok   link $t $name"; continue ;; esac
        exp=$E2E/expected/$name.$t.out
        ( cd "$OUT/ref" && tmo 60 $run "$bin" > "$exp.tmp" 2>&1; echo "exit=$?" >> "$exp.tmp" )
        mv "$exp.tmp" "$exp"
        echo "ok   run  $t $name: $(tail -1 "$exp")"
    done < <(programs)
done
exit $fail
