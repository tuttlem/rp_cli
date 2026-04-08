use heapless::Vec;

pub const MAX_TOKENS: usize = 8;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    TooManyTokens,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedCommandLine<'a> {
    raw_line: &'a str,
    tokens: Vec<&'a str, MAX_TOKENS>,
}

impl<'a> ParsedCommandLine<'a> {
    pub fn parse(raw_line: &'a str) -> Result<Self, ParseError> {
        let mut tokens = Vec::new();

        for token in raw_line.split_whitespace() {
            if tokens.push(token).is_err() {
                return Err(ParseError::TooManyTokens);
            }
        }

        Ok(Self { raw_line, tokens })
    }

    pub fn raw_line(&self) -> &'a str {
        self.raw_line
    }

    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }

    pub fn command_name(&self) -> Option<&'a str> {
        self.tokens.first().copied()
    }

    pub fn arguments(&self) -> &[&'a str] {
        if self.tokens.len() <= 1 {
            &[]
        } else {
            &self.tokens[1..]
        }
    }
}
