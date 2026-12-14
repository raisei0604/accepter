use std::sync::{Arc, Mutex};

#[derive(Clone, Default, PartialEq)]
pub struct Status {
    pub connected: bool,
    pub phase: Option<String>,
}

pub type SharedStatus = Arc<Mutex<Status>>;
