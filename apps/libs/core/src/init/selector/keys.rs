//! Key decoding for the full-screen selector.

use std::io::{self, Read};

/// A key recognized by the selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// Move the cursor to the previous selectable row.
    Up,
    /// Move the cursor to the next selectable row.
    Down,
    /// Toggle the row under the cursor.
    Toggle,
    /// Select every selectable row.
    SelectAll,
    /// Clear every selectable row.
    SelectNone,
    /// Confirm the current selection.
    Confirm,
    /// The input stream ended; confirm the current selection.
    EndOfInput,
    /// Show or hide the help overlay.
    Help,
    /// Abort without writing anything.
    Interrupt,
    /// A byte or escape sequence that has no command.
    Ignore,
}

/// A source of selector keys.
pub trait KeySource {
    /// Reads the next key.
    ///
    /// # Errors
    ///
    /// Returns the read error when the underlying stream fails.
    fn next_key(&mut self) -> io::Result<Key>;
}

/// Reads selector keys from a byte stream.
pub struct ByteKeySource<R: Read> {
    input: R,
    pending: Option<u8>,
}

impl<R: Read> ByteKeySource<R> {
    /// Creates a key source over a byte stream.
    pub fn new(input: R) -> Self {
        Self {
            input,
            pending: None,
        }
    }
}

/// The fixed command set: a byte maps to one selector command.
const COMMANDS: &[(u8, Key)] = &[
    (b'j', Key::Down),
    (b'k', Key::Up),
    (b' ', Key::Toggle),
    (b'a', Key::SelectAll),
    (b'n', Key::SelectNone),
    (b'\n', Key::Confirm),
    (b'\r', Key::Confirm),
    (b'?', Key::Help),
];

impl<R: Read> KeySource for ByteKeySource<R> {
    fn next_key(&mut self) -> io::Result<Key> {
        let Some(byte) = read_byte(&mut self.input, &mut self.pending)? else {
            return Ok(Key::EndOfInput);
        };
        match byte {
            b'\x1b' => read_escape(&mut self.input, &mut self.pending),
            0x03 => Ok(Key::Interrupt),
            0x04 => Ok(Key::EndOfInput),
            _ => Ok(command(byte)),
        }
    }
}

fn command(byte: u8) -> Key {
    COMMANDS
        .iter()
        .find_map(|(candidate, key)| (*candidate == byte).then_some(*key))
        .unwrap_or(Key::Ignore)
}

fn read_escape<R: Read>(input: &mut R, pending: &mut Option<u8>) -> io::Result<Key> {
    let Some(first) = read_byte(input, pending)? else {
        return Ok(Key::Ignore);
    };
    if !matches!(first, b'[' | b'O') {
        *pending = Some(first);
        return Ok(Key::Ignore);
    }
    match read_byte(input, pending)? {
        Some(b'A') => Ok(Key::Up),
        Some(b'B') => Ok(Key::Down),
        _ => Ok(Key::Ignore),
    }
}

fn read_byte<R: Read>(input: &mut R, pending: &mut Option<u8>) -> io::Result<Option<u8>> {
    if let Some(byte) = pending.take() {
        return Ok(Some(byte));
    }
    let mut buffer = [0_u8; 1];
    match input.read(&mut buffer)? {
        0 => Ok(None),
        _ => Ok(Some(buffer[0])),
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::{ByteKeySource, Key, KeySource};

    fn keys(bytes: &[u8]) -> Vec<Key> {
        let mut source = ByteKeySource::new(Cursor::new(bytes.to_vec()));
        let mut decoded = Vec::new();
        loop {
            let key = source.next_key().expect("cursor read cannot fail");
            if key == Key::EndOfInput {
                break;
            }
            decoded.push(key);
        }
        decoded
    }

    #[test]
    fn should_decode_the_fixed_command_set() {
        assert_eq!(
            keys(b"jk an?\n\r"),
            vec![
                Key::Down,
                Key::Up,
                Key::Toggle,
                Key::SelectAll,
                Key::SelectNone,
                Key::Help,
                Key::Confirm,
                Key::Confirm,
            ]
        );
        let mut source = ByteKeySource::new(Cursor::new(b"\x04\x03".to_vec()));
        assert_eq!(
            source.next_key().expect("cursor read cannot fail"),
            Key::EndOfInput
        );
        assert_eq!(
            source.next_key().expect("cursor read cannot fail"),
            Key::Interrupt
        );
    }

    #[test]
    fn should_decode_arrow_escape_sequences() {
        assert_eq!(
            keys(b"\x1b[B\x1bOB\x1b[A\x1bOA"),
            vec![Key::Down, Key::Down, Key::Up, Key::Up,]
        );
    }

    #[test]
    fn should_ignore_a_lone_escape_and_unrecognised_sequences() {
        assert_eq!(keys(b"\x1b\x1b[Zx\x1c\x1a"), vec![Key::Ignore; 5]);
    }

    #[test]
    fn should_report_end_of_input_for_an_empty_stream() {
        assert_eq!(keys(b""), Vec::new());
    }
}
