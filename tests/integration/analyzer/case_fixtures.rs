//! 验证综合业务案例在默认预算下覆盖全部结构事实、会话刷新及两种缓存指标来源。

use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;

use actrail_kv_analyzer::run::{analyze_reader, AnalyzeConfig};
use actrail_kv_artifacts::{CacheMetricBasis, DefectFactKind};

#[test]
fn diagnostic_case_exposes_core_diagnostics_with_default_options() {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/cases/requests.ndjson");
    let result = analyze_reader(
        BufReader::new(File::open(path).expect("case exists")),
        AnalyzeConfig::default(),
    )
    .expect("analysis succeeds");

    assert_eq!(result.run.analyzed_records, 35);
    assert!(result.run.skipped_records.is_empty());
    // 每个业务组件都必须产生对应证据，不能由其他组件偶然满足事实覆盖。
    for (agent, kind) in [
        ("coding-time", DefectFactKind::ContentVariation),
        ("release-long-context", DefectFactKind::ContentVariation),
        ("support-policy", DefectFactKind::FixedVariants),
        ("account-context", DefectFactKind::StructuredDataEquivalent),
        ("user-memory", DefectFactKind::InsertionDeletion),
        ("tool-router", DefectFactKind::Reorder),
    ] {
        assert!(
            result.defects.iter().any(|defect| {
                defect.comparison_group.agent_key.as_deref() == Some(agent)
                    && defect.mismatch.facts.iter().any(|fact| fact.kind == kind)
            }),
            "missing {kind:?} for {agent}"
        );
    }
    for defect in &result.defects {
        for variant in &defect.mismatch.variants {
            let prefix = variant
                .representative
                .prefix
                .as_ref()
                .expect("prefix evidence");
            assert_eq!(prefix.content.len(), prefix.utf8_bytes);
        }
    }
    for agent in ["coding-time", "user-memory"] {
        let defect = result
            .defects
            .iter()
            .find(|defect| defect.comparison_group.agent_key.as_deref() == Some(agent))
            .unwrap();
        assert!(defect.mismatch.variants.iter().all(|variant| variant
            .representative
            .prefix
            .as_ref()
            .unwrap()
            .content
            .contains("研发助手")));
    }
    assert!(result.top_k.len() >= 5);
    assert!(result.templates.iter().any(|template| template
        .prefix_view
        .as_ref()
        .is_some_and(|view| !view.nodes.is_empty())));

    let refresh = result
        .session_reports
        .iter()
        .find(|report| report.session_key == "incident-refresh")
        .expect("refresh session");
    let clean = result
        .session_reports
        .iter()
        .find(|report| report.session_key == "incident-append-only")
        .expect("append session");
    assert_eq!(refresh.context_refresh_count, 1);
    assert!(refresh.total_abandoned_prefix_bytes > 0);
    assert_eq!(clean.context_refresh_count, 0);
    let reuse = result.prefix_reuse.as_ref().expect("structural reuse");
    assert!(reuse.potential_ratio > reuse.ratio);
    assert!(result
        .cache_metrics
        .iter()
        .any(
            |metric| matches!(metric.basis, CacheMetricBasis::Reported) && metric.ttft_ms.is_some()
        ));
    assert!(result.cache_metrics.iter().all(|metric| matches!(
        metric.basis,
        CacheMetricBasis::Reported
    ) && metric.prompt_tokens.is_some()
        && metric.cached_tokens <= metric.prompt_tokens));
}
