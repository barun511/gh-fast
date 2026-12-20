use ratatui::{
    layout::Constraint,
    style::{Color, Style},
    text::Span,
    widgets::{Row, Table, Widget},
};

use crate::model::types::{Model, PullRequest};

pub struct PullRequestTable<'a> {
    pub model: &'a mut Model,
}

impl Widget for PullRequestTable<'_> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let model = self.model;
        let rows: Vec<Row> = model
            .loaded_pull_requests
            .iter()
            .enumerate()
            .map(|(index, pr)| render_row(index, pr, model.pull_request_table_state.cursor))
            .collect();
        let widths = [Constraint::Length(5)];

        let table = Table::new(rows, widths);

        table.render(area, buf);
    }
}

const SELECTED_STYLE: Style = Style::new().fg(Color::White).bg(Color::DarkGray);

pub fn render_row(index: usize, pr: &PullRequest, cursor: u32) -> Row<'static> {
    let row = Row::new(vec![pr.url.clone()]);
    if cursor as usize == index {
        row.style(SELECTED_STYLE)
    } else {
        row
    }
}
