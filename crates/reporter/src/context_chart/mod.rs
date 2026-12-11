//! 共用编译期 SVG 模板，使 HTML 与 Markdown 展示相同的真实请求证据。

mod evidence;
mod model;
pub(crate) use evidence::EvidencePart;

use anyhow::Result;
use askama::Template;
pub(crate) use model::ContextChart;

#[derive(Template)]
#[template(path = "report/sections/defects/context.svg", escape = "html")]
struct ContextTemplate<'a> {
    chart: &'a ContextChart,
}

impl ContextChart {
    pub(crate) fn render(&self) -> Result<String> {
        Ok(ContextTemplate { chart: self }
            .render()?
            .lines()
            .filter(|line| !line.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\n"))
    }
}
