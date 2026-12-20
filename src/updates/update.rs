use crate::{
    model::types::Model,
    updates::update_table_state::{TableStateMessage, update_table_state},
};

#[derive(PartialEq)]
pub enum TopLevelMessage {
    Exit,
    TableStateMessage(TableStateMessage),
}

pub fn update(model: &Model, msg: TopLevelMessage) -> Model {
    match msg {
        TopLevelMessage::Exit => Model {
            exit: true,
            ..model.clone()
        },
        TopLevelMessage::TableStateMessage(table_state_message) => Model {
            pull_request_table_state: update_table_state(model, table_state_message),
            ..model.clone()
        },
    }
}
