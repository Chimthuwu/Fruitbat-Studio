#!/usr/bin/env bash
# Temporary: run the full-frame probe and aggregate its section timings.
cd "$(dirname "$0")" || exit 1
export RUSTUP_HOME=/z/rustup
export CARGO_TARGET_DIR='Z:\GITHUB\_APPS\Fruitbat-Studio\build-target'
export PATH="/z/mingw64/mingw64/bin:$PATH"
export LIBCLANG_PATH='Z:\LLVM\bin'
export BINDGEN_EXTRA_CLANG_ARGS='--target=x86_64-pc-windows-gnu -resource-dir=Z:/LLVM/lib/clang/20 -mmmx -IZ:/mingw64/mingw64/x86_64-w64-mingw32/include -IZ:/mingw64/mingw64/include'
export RUSTFLAGS="-C link-self-contained=yes -C linker-flavor=ld -C linker=Z:/mingw64/mingw64/x86_64-w64-mingw32/bin/ld.exe"
cargo +stable-x86_64-pc-windows-gnu test -p os-app --bin lemonstudio probe_full_frame_with_a_vst3 -- --ignored --nocapture 2>&1 \
  | tee /tmp/probe.txt \
  | grep -E '^  tick |^steady|^error|^hosted|^stopped|^playing|^split|^toolbar|^frame|^  without|^test result' >>/tmp/probe-summary.txt
grep -E '^  tick ' /tmp/probe.txt | awk -F'[: ]+' '{s[$3]+=$4; n[$3]++; if($4>m[$3]+0) m[$3]=$4}
  END {for (k in s) printf "%-30s avg %.3f worst %.3f (n=%d)\n", k, s[k]/n[k], m[k], n[k]}'
tail -20 /tmp/probe-summary.txt
