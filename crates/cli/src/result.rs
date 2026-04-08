use heapless::String;

pub const MAX_OUTPUT_LEN: usize = 512;

pub type FormattedOutput = String<MAX_OUTPUT_LEN>;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CommandStatus {
    Ok,
    Err,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandResult {
    status: CommandStatus,
    detail: FormattedOutput,
}

impl CommandResult {
    pub fn ok() -> Self {
        Self {
            status: CommandStatus::Ok,
            detail: FormattedOutput::new(),
        }
    }

    pub fn ok_message(message: &str) -> Self {
        let mut detail = FormattedOutput::new();
        push_truncated(&mut detail, message);

        Self {
            status: CommandStatus::Ok,
            detail,
        }
    }

    pub fn err(message: &str) -> Self {
        let mut detail = FormattedOutput::new();
        push_truncated(&mut detail, message);

        Self {
            status: CommandStatus::Err,
            detail,
        }
    }

    pub fn status(&self) -> CommandStatus {
        self.status
    }

    pub fn detail(&self) -> &str {
        self.detail.as_str()
    }

    pub fn format(&self) -> FormattedOutput {
        let mut output = FormattedOutput::new();

        match self.status {
            CommandStatus::Ok => {
                push_truncated(&mut output, "ok");
                if !self.detail.is_empty() {
                    push_truncated(&mut output, "\r\n");
                    push_truncated(&mut output, self.detail());
                }
            }
            CommandStatus::Err => {
                push_truncated(&mut output, "err: ");
                push_truncated(&mut output, self.detail());
            }
        }

        output
    }
}

pub fn push_truncated(output: &mut FormattedOutput, text: &str) {
    if output.len() >= output.capacity() {
        return;
    }

    let remaining = output.capacity() - output.len();
    let mut end = text.len().min(remaining);

    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }

    if end == 0 {
        return;
    }

    let _ = output.push_str(&text[..end]);
}
