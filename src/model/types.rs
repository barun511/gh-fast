#[derive(Debug, Default, Clone)]
pub struct Model {
    pub counter: u8,
    pub loaded_pull_requests: Vec<PullRequest>,
    pub exit: bool,

    pub pull_request_table_state: PullRequestTableState,
}

#[derive(Debug, Default, Clone)]
pub struct PullRequest {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Default, Clone)]
pub struct PullRequestTableState {
    pub cursor: u32,
}
