//! 将真实请求证据组织为带角色标签、完整前部正文和自适应高度的对照图。

use super::EvidencePart;
use crate::locale::LocaleModule;
use actrail_kv_artifacts::ContextDefect;
use anyhow::Result;

pub(crate) struct ContextChart {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) insufficient: String,
    pub(crate) note: String,
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) rows: Vec<ContextNode>,
    pub(crate) prefixes: Vec<ContextNode>,
    pub(crate) stable: ContextNode,
    pub(crate) edges: Vec<String>,
}

pub(crate) struct ContextNode {
    pub(crate) x: usize,
    pub(crate) y: usize,
    pub(crate) height: usize,
    pub(crate) label: String,
    pub(crate) badge: Option<String>,
    pub(crate) badge_width: usize,
    pub(crate) color: &'static str,
    pub(crate) cell: ContextCell,
}

pub(crate) struct ContextCell {
    pub(crate) x: usize,
    pub(crate) lines: Vec<ContextLine>,
}

#[derive(PartialEq)]
pub(crate) struct ContextLine {
    pub(crate) y: usize,
    pub(crate) text_y: usize,
    pub(crate) text: String,
    pub(crate) is_role: bool,
    pub(crate) is_omitted: bool,
    pub(crate) bytes: usize,
    pub(crate) color: &'static str,
    pub(crate) width: usize,
}

impl ContextChart {
    pub(crate) fn build(defect: &ContextDefect, locale: LocaleModule) -> Result<Self> {
        let count = defect.mismatch.variants.len();
        let total_requests: usize = defect
            .mismatch
            .variants
            .iter()
            .map(|variant| variant.member_request_ids.len())
            .sum();
        let width = (count * 330 + 40).max(700);
        let mut prefixes: Vec<ContextNode> = Vec::new();
        let mut rows = Vec::new();
        let mut parents = Vec::new();
        for (index, variant) in defect.mismatch.variants.iter().enumerate() {
            let evidence = &variant.representative;
            let parts = match &evidence.prefix {
                Some(prefix) => EvidencePart::split(&prefix.content, &prefix.sources),
                None if defect.actual_prefix_bytes > 0 => {
                    EvidencePart::split(locale.get("chart_missing_prefix")?, &[])
                }
                None => Vec::new(),
            };
            let cell = ContextCell::build(13, parts);
            let parent = prefixes
                .iter()
                .position(|node| node.cell.lines == cell.lines)
                .unwrap_or_else(|| {
                    let index = prefixes.len();
                    prefixes.push(ContextNode::new(
                        locale.get("chart_prefix").unwrap_or("P1").to_string(),
                        "#e7f1fa",
                        cell,
                    ));
                    index
                });
            parents.push(parent);
            let mut node = ContextNode::new(
                format!("X{}", index + 1),
                "#fff0ef",
                ContextCell::build(
                    13,
                    EvidencePart::split(
                        evidence.excerpt.as_deref().unwrap_or(""),
                        &evidence.sources,
                    ),
                ),
            );
            let requests = variant.member_request_ids.len();
            let share = if total_requests == 0 {
                "—".to_string()
            } else {
                format!("{:.1}%", requests as f64 * 100.0 / total_requests as f64)
            };
            node.badge = Some(locale.format(
                "chart_variant_share",
                &[
                    ("count", requests.to_string()),
                    ("total", total_requests.to_string()),
                    ("share", share),
                ],
            )?);
            node.badge_width = node
                .badge
                .as_deref()
                .unwrap_or("")
                .chars()
                .map(|ch| if ch.is_ascii() { 7 } else { 11 })
                .sum::<usize>()
                + 12;
            node.x = 20 + index * 330;
            rows.push(node);
        }
        let prefix_count = prefixes.len();
        for (index, node) in prefixes.iter_mut().enumerate() {
            node.compact_context(locale)?;
            node.x = (width - prefix_count * 330 + 30) / 2 + index * 330;
            node.y = 20;
        }
        let x_y = prefixes
            .iter()
            .map(|node| node.y + node.height)
            .max()
            .unwrap_or(20)
            + 80;
        for node in &mut rows {
            node.y = x_y;
        }
        let mut stable = ContextNode::new(
            locale.get("chart_stable")?.to_string(),
            "#fff6df",
            ContextCell::build(
                13,
                EvidencePart::split(
                    &defect.recovered_stable.excerpt,
                    &defect.recovered_stable.sources,
                ),
            ),
        );
        stable.compact_context(locale)?;
        stable.x = (width - 300) / 2;
        stable.y = rows
            .iter()
            .map(|node| node.y + node.height)
            .max()
            .unwrap_or(x_y)
            + 80;
        let mut edges = Vec::new();
        for (node, parent) in rows.iter().zip(parents) {
            let prefix = &prefixes[parent];
            edges.push(Self::edge(prefix, node));
            edges.push(Self::edge(node, &stable));
        }
        Ok(Self {
            id: defect.id.clone(),
            title: locale.get("chart_title")?.to_string(),
            insufficient: locale.get("chart_insufficient")?.to_string(),
            note: locale.get("chart_note")?.to_string(),
            width,
            height: stable.y + stable.height + 20,
            rows,
            prefixes,
            stable,
            edges,
        })
    }

    fn edge(from: &ContextNode, to: &ContextNode) -> String {
        let (x1, y1, x2, y2) = (from.x + 150, from.y + from.height, to.x + 150, to.y);
        let middle = (y1 + y2) / 2;
        format!("M{x1} {y1} C{x1} {middle} {x2} {middle} {x2} {y2}")
    }
}

impl ContextNode {
    fn compact_context(&mut self, locale: LocaleModule) -> Result<()> {
        if self.cell.lines.len() <= 12 {
            return Ok(());
        }
        // 首尾保留真实上下文；省略发生在共享节点判定之后。
        let tail = self.cell.lines.split_off(self.cell.lines.len() - 5);
        let omitted_bytes: usize = self.cell.lines[5..].iter().map(|line| line.bytes).sum();
        self.cell.lines.truncate(5);
        self.cell.lines.push(ContextLine {
            y: 0,
            text_y: 0,
            text: locale.format("chart_omitted", &[("bytes", omitted_bytes.to_string())])?,
            is_omitted: true,
            bytes: 0,
            is_role: false,
            color: "none",
            width: 0,
        });
        self.cell.lines.extend(tail);
        for (index, line) in self.cell.lines.iter_mut().enumerate() {
            line.y = 40 + index * 24;
            line.text_y = 55 + index * 24;
        }
        self.height = 70 + self.cell.lines.len() * 24;
        Ok(())
    }

    fn new(label: String, color: &'static str, cell: ContextCell) -> Self {
        Self {
            x: 0,
            y: 0,
            height: 70 + cell.lines.len().max(1) * 24,
            label,
            badge: None,
            badge_width: 0,
            color,
            cell,
        }
    }
}

impl ContextCell {
    fn build(x: usize, parts: Vec<EvidencePart>) -> Self {
        let mut lines = Vec::new();
        for part in parts {
            if !part.role.is_empty() {
                lines.push(ContextLine {
                    y: 40 + lines.len() * 24,
                    text_y: 55 + lines.len() * 24,
                    width: 18 + part.role.chars().count() * 9,
                    text: part.role,
                    is_role: true,
                    is_omitted: false,
                    bytes: 0,
                    color: part.color,
                });
            }
            for (text, bytes) in Self::wrap(&part.content) {
                lines.push(ContextLine {
                    y: 40 + lines.len() * 24,
                    text_y: 55 + lines.len() * 24,
                    text,
                    is_role: false,
                    is_omitted: false,
                    bytes,
                    color: "none",
                    width: 0,
                });
            }
        }
        Self { x, lines }
    }

    fn wrap(text: &str) -> Vec<(String, usize)> {
        if text.is_empty() {
            return Vec::new();
        }
        let mut lines = vec![(String::new(), 0)];
        let mut width = 0;
        for ch in text.chars() {
            let size = if ch.is_ascii() { 1 } else { 2 };
            if ch == '\n' || width + size > 36 {
                if ch == '\n' {
                    lines.last_mut().unwrap().1 += ch.len_utf8();
                }
                lines.push((String::new(), 0));
                width = 0;
                if ch == '\n' {
                    continue;
                }
            }
            let line = lines.last_mut().unwrap();
            line.0.push(ch);
            line.1 += ch.len_utf8();
            width += size;
        }
        lines
    }
}
