use ratatui::{
    layout::Constraint,
    widgets::{Row, Table, Widget},
};

use crate::model::types::Model;

pub struct PullRequestTable<'a> {
    pub model: &'a mut Model,
}

impl Widget for PullRequestTable<'_> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let model = self.model;
        let rows: Vec<Row> = model
            .loaded_pull_requests
            .iter()
            .map(|pr| Row::new(vec![pr.url.clone()]))
            .collect();
        let widths = [Constraint::Length(5)];

        let table = Table::new(rows, widths);

        table.render(area, buf);
    }
}
