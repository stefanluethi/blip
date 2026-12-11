//! What the parser makes of a message: the inputs of the model and what only the
//! session handles (the Hello, answers to invocations, messages that cannot be read).

use super::ingest::{Input, Times};
use super::time_base::TimeBase;
use super::value::ValueRef;

/// A message as the session sees it, borrowed from the parser's buffers or the bytes of
/// the message.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Said<'a> {
    Input(Input<'a>),
    Hello(&'a proto::Hello),
    ActionResult(&'a proto::ActionResult),
    /// A message that cannot be read, only from bytes: its name if it has one, and why.
    Unreadable {
        name: Option<&'a str>,
        error: &'a str,
    },
}

impl<'a> Said<'a> {
    /// A sample, or with `full` false (not recording) the latest value at `path`.
    pub(crate) fn sample(full: bool, timestamp: u64, path: &'a str, value: ValueRef<'a>) -> Self {
        Said::Input(if full {
            Input::Sample {
                timestamp,
                path,
                value,
            }
        } else {
            Input::Latest {
                timestamp,
                path,
                value,
            }
        })
    }

    /// The input of the store for this message, the clock for a Hello; `None` for the
    /// answers to invocations and the messages that cannot be read.
    pub(crate) fn input(self) -> Option<Input<'a>> {
        match self {
            Said::Input(input) => Some(input),
            Said::Hello(hello) => Some(Input::Clock(hello.clock.map(TimeBase::from))),
            Said::ActionResult(_) | Said::Unreadable { .. } => None,
        }
    }

    /// The protocol message of what arrived typed, to record it; `None` for what is no
    /// message, the latest value of a sample.
    pub(crate) fn message(self) -> Option<proto::Message> {
        use proto::Message;
        Some(match self {
            Said::Hello(hello) => Message::Hello(hello.clone()),
            Said::ActionResult(result) => Message::ActionResult(result.clone()),
            Said::Input(Input::Metadata(metadata)) => Message::TraceMetadata(metadata.clone()),
            Said::Input(Input::Actions(actions)) => Message::Actions(actions.to_vec()),
            Said::Input(Input::Sample {
                timestamp,
                path,
                value,
            }) => Message::Sample(proto::Sample {
                timestamp,
                path: path.to_owned(),
                value: value.to_data(),
            }),
            Said::Input(Input::Samples {
                path,
                times,
                values,
            }) => Message::Samples(proto::Samples {
                path: path.to_owned(),
                values: values.iter().map(ValueRef::to_data).collect(),
                times: match times {
                    Times::Period { timestamp, period } => {
                        proto::SampleTimes::Period { timestamp, period }
                    }
                    Times::Each(list) => proto::SampleTimes::Each(list.to_vec()),
                },
            }),
            Said::Input(Input::Log {
                timestamp,
                path,
                level,
                message,
            }) => Message::Log(proto::LogRecord {
                timestamp,
                path: path.to_owned(),
                level,
                message: message.to_owned(),
            }),
            Said::Input(Input::Latest { .. } | Input::Clock(_)) | Said::Unreadable { .. } => {
                return None;
            }
        })
    }
}

/// The notice for a block of samples of `source` that was dropped as malformed.
pub(crate) fn malformed_block(source: &str) -> String {
    if source.is_empty() {
        "Dropped a malformed block of samples".to_owned()
    } else {
        format!("Dropped a malformed block of samples from {source}")
    }
}
