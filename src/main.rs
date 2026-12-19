use std::{io, time::Duration};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::Rect,
    symbols::border,
    widgets::{Block, Widget},
};

#[derive(Debug, Default)]
pub struct Model {
    counter: u8,
    exit: bool,
}

#[derive(PartialEq)]
enum Message {
    Exit,
}

pub fn view(model: &mut Model, frame: &mut Frame) {
    let block = Block::bordered().border_set(border::THICK);
    block.render(frame.area(), frame.buffer_mut());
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

fn main() -> io::Result<()> {
    let mut model = Model {
        counter: 0,
        exit: false,
    };

    let mut terminal = ratatui::init();

    while !model.exit {
        terminal.draw(|f| view(&mut model, f))?;
        let mut current_msg = handle_event(&mut model);
    }

    ratatui::restore();
    Ok(())
}
