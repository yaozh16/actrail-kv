//! 根据诊断事实和位置生成双格式报告共用的缺陷名称。

use crate::locale::LocaleModule;
use actrail_kv_artifacts::{ContextDefect, DefectFactKind};
use anyhow::Result;

pub(crate) struct DefectTitle;

impl DefectTitle {
    pub(crate) fn build(defect: &ContextDefect, locale: LocaleModule) -> Result<String> {
        // 优先采用具体结构事实，避免将修复建议或泛化的内容变化当作名称。
        let key = [
            (
                DefectFactKind::StructuredDataEquivalent,
                "title_serialization",
            ),
            (DefectFactKind::Reorder, "title_reorder"),
            (DefectFactKind::InsertionDeletion, "title_insertion"),
            (DefectFactKind::FixedVariants, "title_versions"),
            (DefectFactKind::ContentVariation, "title_variation"),
        ]
        .into_iter()
        .find(|(kind, _)| defect.mismatch.facts.iter().any(|fact| fact.kind == *kind))
        .map(|(_, key)| key)
        .unwrap_or("title_context");
        let location = defect
            .mismatch
            .variants
            .iter()
            .flat_map(|variant| &variant.representative.sources)
            .next()
            .map(|source| source.json_path.as_str());
        let mut title = locale.get(key)?.to_string();
        if let Some(agent) = &defect.comparison_group.agent_key {
            title.push_str(" · ");
            title.push_str(agent);
        }
        if let Some(location) = location {
            title.push_str(" · ");
            title.push_str(location);
        }
        Ok(title)
    }
}
