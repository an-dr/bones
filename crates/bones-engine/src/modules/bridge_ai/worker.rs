use std::sync::mpsc::Receiver;

use crate::infra::bus::BridgePublisher;
use bones_engine_lib_ai::{Response, Setup};
use bones_engine_messages::ai::Result as AiResult;
use bones_engine_messages::EncodeMessage;

use crate::modules::bridge_ai::Workspace;

/// One `ai/request`, with who asked.
pub struct Job {
    pub requester: String,
    pub request_id: u32,
    pub request: String,
}

/// Does all the module's file work on one thread: requests run in the order
/// they came, so two never edit the same file at once. Ends when the module
/// drops its sender.
pub fn run(
    jobs: Receiver<Job>,
    mut setup: Setup,
    workspace: Workspace,
    publisher: BridgePublisher,
) {
    for job in jobs {
        setup.set_workspace(workspace.get());
        let response = setup.perform_json(&job.request);
        answer(&publisher, &job.requester, job.request_id, &response);
    }
}

pub fn answer(publisher: &BridgePublisher, requester: &str, request_id: u32, response: &Response) {
    let message = AiResult {
        requester,
        request_id,
        result: &response.to_json(),
    };
    publisher.publish(Some(u64::from(request_id)), message.encode());
}
