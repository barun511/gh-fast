use crate::model::types::Model;

#[derive(PartialEq)]
pub enum TopLevelMessage {
    Exit,
}

pub fn update(model: &Model, msg: TopLevelMessage) -> Model {
    match msg {
        TopLevelMessage::Exit => Model {
            exit: true,
            ..model.clone()
        },
    }
}
