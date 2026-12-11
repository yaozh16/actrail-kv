//! 按投影来源和字节边界拆分证据，角色与结构标记不作为正文展示。

use actrail_kv_artifacts::SourceLocation;

pub(crate) struct EvidencePart {
    pub(crate) role: String,
    pub(crate) color: &'static str,
    pub(crate) content: String,
}

impl EvidencePart {
    pub(crate) fn split(text: &str, sources: &[SourceLocation]) -> Vec<Self> {
        if text.is_empty() {
            return Vec::new();
        }
        let mut ordered: Vec<_> = sources.iter().collect();
        ordered.sort_by_key(|source| (source.unit_index, source.byte_start));
        let mut offset = 0usize;
        let mut parts = Vec::new();
        for source in ordered {
            if offset == text.len() {
                break;
            }
            let Some(length) = source
                .byte_end
                .zip(source.byte_start)
                .and_then(|(end, start)| end.checked_sub(start))
            else {
                return vec![Self::new(source.role.as_deref(), text)];
            };
            let end = offset.saturating_add(length).min(text.len());
            let Some(content) = text.get(offset..end) else {
                return vec![Self::new(None, text)];
            };
            offset = end;
            // 这些是投影器专用来源；正文中的同名词不参与分类。
            if matches!(source.json_path.as_str(), "$.messages" | "$.tools") {
                continue;
            }
            let is_role = source.json_path.starts_with("$.messages[")
                && source
                    .json_path
                    .split_once(']')
                    .is_some_and(|(_, tail)| tail == ".role");
            if is_role {
                parts.push(Self::new(source.role.as_deref().or(Some(content)), ""));
            } else {
                let role = source.role.as_deref().unwrap_or("");
                if let Some(previous) = parts
                    .last_mut()
                    .filter(|part| part.role == role && part.content.is_empty())
                {
                    previous.content = content.to_string();
                } else {
                    parts.push(Self::new(source.role.as_deref(), content));
                }
            }
        }
        if offset < text.len() {
            parts.push(Self::new(None, &text[offset..]));
        }
        parts
    }

    fn new(role: Option<&str>, content: &str) -> Self {
        let role = role.unwrap_or("");
        Self {
            role: role.to_string(),
            color: match role {
                "system" | "developer" => "#d9e8ff",
                "user" => "#d7f2e4",
                "assistant" => "#eadfff",
                "tool" => "#ffe5c2",
                _ => "#e5e9ed",
            },
            content: content.to_string(),
        }
    }
}

#[cfg(test)]
#[path = "../../../../tests/unit/reporter/context_chart.rs"]
mod tests;
