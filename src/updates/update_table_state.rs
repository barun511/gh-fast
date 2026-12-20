use crate::model::types::{Model, PullRequestTableState};

#[derive(PartialEq)]
pub enum TableStateMessage {
    CursorDown,
    CursorUp,
}

pub fn update_table_state(model: &Model, msg: TableStateMessage) -> PullRequestTableState {
    let table_state = &model.pull_request_table_state;
    match msg {
        TableStateMessage::CursorDown => PullRequestTableState {
            cursor: (table_state.cursor + 1) % (model.loaded_pull_requests.len()) as u32,
        },
        TableStateMessage::CursorUp => PullRequestTableState {
            cursor: (table_state.cursor + (model.loaded_pull_requests.len() as u32) - 1)
                % (model.loaded_pull_requests.len()) as u32,
        },
    }
}
