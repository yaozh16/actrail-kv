//! 验证投影来源驱动的角色分离、截断正文与空白区域展示。

use super::EvidencePart;
use actrail_kv_artifacts::SourceLocation;

fn source(path: &str, index: usize, bytes: usize) -> SourceLocation {
    SourceLocation {
        json_path: path.into(),
        logical_scope: vec![],
        unit_index: Some(index),
        byte_start: Some(0),
        byte_end: Some(bytes),
        role: Some("system".into()),
    }
}

#[test]
fn restores_source_order_and_preserves_role_words_in_actual_body() {
    let body = "<memory>system 是服务名称</memory>";
    let text = format!("messages:startsystem{body}");
    let parts = EvidencePart::split(
        &text,
        &[
            source("$.messages[0].content", 2, body.len()),
            source("$.messages", 0, "messages:start".len()),
            source("$.messages[0].role", 1, 6),
        ],
    );
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].role, "system");
    assert_eq!(parts[0].content, body);
}

#[test]
fn truncated_excerpt_keeps_visible_body_and_missing_content_is_blank() {
    let parts = EvidencePart::split(
        "system<memory>用户偏好",
        &[
            source("$.messages[0].content", 2, 100),
            source("$.messages[0].role", 1, 6),
        ],
    );
    assert_eq!(parts[0].content, "<memory>用户偏好");
    assert!(EvidencePart::split("", &[]).is_empty());
}
