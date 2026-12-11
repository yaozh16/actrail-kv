#!/usr/bin/env bash
# 从综合案例生成一份 HTML 报告及配套分析 JSON、Markdown，隔离用户配置。
set -euo pipefail
case_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$case_root"
mkdir -p target
case_output="$(mktemp -d "$case_root/target/diagnostic-case.XXXXXX")"
cargo build --release -p actrail-kv-analyze -p actrail-kv-report
target/release/actrail-kv-analyze \
  --config "$case_output/settings.toml" \
  --input examples/cases/requests.ndjson \
  --output "$case_output/analysis.json"
target/release/actrail-kv-report \
  --config "$case_output/settings.toml" \
  --input "$case_output/analysis.json" \
  --output "$case_output/report.html" --locale zh-CN
printf 'HTML: %s/report.html\nMarkdown: %s/report.md\n' "$case_output" "$case_output"
