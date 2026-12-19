use std::{io, time::Duration};

use crate::{
    model::{initialize_model::initialize_model, types::Model},
    widgets::pull_request_table::PullRequestTable,
};
use crossterm::event::{self, Event};
use ratatui::{
    Frame,
    symbols::border,
    widgets::{Block, Widget},
};

pub mod model;
pub mod widgets;

#[derive(PartialEq)]
enum Message {
    Exit,
}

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
        model.exit = true;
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
