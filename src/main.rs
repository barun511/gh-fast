use std::{io, time::Duration};

use crate::{
    model::{initialize_model::initialize_model, types::Model},
    updates::{
        update::{TopLevelMessage, update},
        update_table_state::TableStateMessage,
    },
    widgets::pull_request_table::PullRequestTable,
};
use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    Frame,
    symbols::border,
    widgets::{Block, Widget},
};

pub mod model;
pub mod updates;
pub mod widgets;

pub fn view(model: &mut Model, frame: &mut Frame) {
    let block = Block::bordered().border_set(border::THICK);

    let table = PullRequestTable { model };

    frame.render_widget(&block, frame.area());
    table.render(block.inner(frame.area()), frame.buffer_mut())
}

pub fn handle_event(model: &mut Model) -> std::io::Result<()> {
    if event::poll(Duration::from_millis(250))?
        && let Event::Key(key) = event::read()?
        && key.kind == event::KeyEventKind::Press
    {
        if key.code == KeyCode::Char('j') {
            *model = update(
                model,
                TopLevelMessage::TableStateMessage(TableStateMessage::CursorDown),
            );
        } else if key.code == KeyCode::Char('k') {
            *model = update(
                model,
                TopLevelMessage::TableStateMessage(TableStateMessage::CursorUp),
            );
        } else {
            *model = update(model, TopLevelMessage::Exit);
        }
    }
    Ok(())
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let mut model = initialize_model().await;
    let mut terminal = ratatui::init();

    while !model.exit {
        terminal.draw(|f| view(&mut model, f))?;
        let mut current_msg = handle_event(&mut model);
    }

    ratatui::restore();
    Ok(())
}
