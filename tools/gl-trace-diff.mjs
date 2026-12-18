// Compare two OpenGL call traces ([Debug] GlTrace=1, modern/gl_shims.cpp; round 10, 2026-12-18) and name the first
// frame, kind of call and, with C lines for that frame (GlTraceDumpFrom / GlTraceDumpTo), the first call that differs.
// usage: node tools/gl-trace-diff.mjs A.txt B.txt [--all] [--common]     exit code 0 identical, 1 different, 2 usage
// The comparison itself is tools/gr-trace-diff.mjs: both traces have the same format.
import "./gr-trace-diff.mjs";
