mod notification;
mod parser;

pub(crate) use notification::NotificationIpc;
pub(crate) use parser::{IpcMessage, parse_ipc_message};
