//! 从请求自身的投影顺序提取当前变化之前的完整内容，保留之前的插入片段。

use super::variant::LocatedPart;
use crate::discovery::template::{CoordinateBindingState, MemberCoordinateMap};
use crate::model::projection::CacheSequence;
use actrail_kv_artifacts::{PrefixEvidence, SourceLocation};

pub(super) fn extract(
    member: &CacheSequence,
    map: &MemberCoordinateMap,
    recovery_start: usize,
    parts: &[LocatedPart],
) -> PrefixEvidence {
    // 缺失变体没有 X 正文，以该请求中恢复段的起点为界。
    let boundary = parts
        .iter()
        .filter(|part| part.kind != "gap")
        .filter_map(|part| Some((part.source.unit_index?, part.source.byte_start?)))
        .min()
        .or_else(|| {
            map.bindings[recovery_start..]
                .iter()
                .find_map(|binding| match &binding.state {
                    CoordinateBindingState::Present(fragment) => {
                        Some((fragment.unit_index, fragment.utf8_bytes.start))
                    }
                    CoordinateBindingState::Gap => None,
                })
        })
        .unwrap_or((member.units.len(), 0));
    let mut content = String::new();
    let mut sources = Vec::new();
    for (index, unit) in member.units.iter().enumerate().take(boundary.0 + 1) {
        let end = if index == boundary.0 {
            boundary.1
        } else {
            unit.content.len()
        };
        if end == 0 {
            continue;
        }
        content.push_str(&unit.content[..end]);
        sources.push(SourceLocation {
            json_path: unit.source.json_path.clone(),
            logical_scope: vec![],
            unit_index: Some(index),
            byte_start: Some(0),
            byte_end: Some(end),
            role: unit.source.role.clone(),
        });
    }
    PrefixEvidence {
        utf8_bytes: content.len(),
        content,
        sources,
    }
}
