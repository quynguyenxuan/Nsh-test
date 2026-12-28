mod proto {
    connectrpc::include_generated!();
}

pub use proto::greet::v1::*;

pub const GREET_PATH: &str = GREET_SERVICE_GREET_SPEC.procedure;
