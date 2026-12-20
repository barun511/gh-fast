use std::iter;

use ratatui::{
    layout::Constraint,
    style::{Color, Style},
    widgets::{Row, Table, Widget},
};

const MAX_TITLE_CHAR_LENGTH: u16 = 100;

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
        // Titles are truncated
        let widths = [Constraint::Max(MAX_TITLE_CHAR_LENGTH)];

        let table = Table::new(rows, widths);

        table.render(area, buf);
    }
}

const SELECTED_STYLE: Style = Style::new().fg(Color::Black).bg(Color::LightBlue);

pub fn render_row(index: usize, pr: &PullRequest, cursor: u32) -> Row<'static> {
    let row = Row::new(vec![maybe_truncated_title(pr.title.clone())]);
    if cursor as usize == index {
        row.style(SELECTED_STYLE)
    } else {
        row
    }
}

pub fn maybe_truncated_title(title: String) -> String {
    if title.chars().count() >= MAX_TITLE_CHAR_LENGTH as usize {
        let mut truncated_title: String = title.chars().take(29).collect();
        truncated_title.extend(iter::once('…'));
        truncated_title
    } else {
        title
    }
}
