use std::process::Command;

use crate::model::types::{Model, PullRequest, PullRequestTableState};

pub fn list_all_open_prs_command() -> Vec<PullRequest> {
    let raw_output = Command::new("gh")
        .args([
            "search",
            "prs",
            "--author",
            "@me",
            "--state",
            "open",
            "--json",
            "url,title",
            "--jq",
            ".[] | [.title,.url] | @csv",
        ])
        .output()
        .expect("gh cli must be installed")
        .stdout;
    let output = str::from_utf8(&raw_output).expect("Expected result to be a valid string");
    let pull_requests: Vec<PullRequest> = output
        .split("\n")
        .filter(|s| !s.is_empty())
        .map(parse_pull_request)
        .collect();
    pull_requests
}

pub fn parse_pull_request(s: &str) -> PullRequest {
    let columns: Vec<&str> = s.split(',').collect();
    PullRequest {
        title: String::from(columns[0]),
        url: String::from(columns[1]),
    }
}

pub async fn initialize_model() -> Model {
    Model {
        counter: 1,
        exit: false,
        loaded_pull_requests: list_all_open_prs_command(),
        pull_request_table_state: PullRequestTableState { cursor: 0 },
    }
}
