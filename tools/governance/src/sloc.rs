//! Source-line counting for Rust.
//!
//! A line counts when it holds at least one non-whitespace character outside a comment.
//! String contents count as code. Blank lines and comment-only lines (including doc
//! comments) do not count, and a line with code plus a trailing comment counts once.

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Code,
    LineComment,
    BlockComment(u32),
    Str,
    RawStr(usize),
}

/// Counts the source lines of code in a Rust file.
pub fn count_sloc(source: &str) -> usize {
    let chars: Vec<char> = source.chars().collect();
    let mut state = State::Code;
    let mut count = 0;
    let mut line_has_code = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c == '\n' {
            count += usize::from(line_has_code);
            line_has_code = false;
            if state == State::LineComment {
                state = State::Code;
            }
            i += 1;
            continue;
        }
        let in_comment = matches!(state, State::LineComment | State::BlockComment(_));
        let opens_comment = state == State::Code && c == '/' && matches!(next, Some('/' | '*'));
        if !c.is_whitespace() && !in_comment && !opens_comment {
            line_has_code = true;
        }
        let (new_state, advance) = step(&chars, i, state);
        state = new_state;
        i += advance;
    }
    count + usize::from(line_has_code)
}

/// Advances the state machine by one token starting at `i`; returns the new state and how
/// many characters were consumed. Newlines are handled by the caller.
fn step(chars: &[char], i: usize, state: State) -> (State, usize) {
    let c = chars[i];
    let next = chars.get(i + 1).copied();
    match state {
        State::Code => step_code(chars, i),
        State::LineComment => (state, 1),
        State::BlockComment(depth) => match (c, next) {
            ('/', Some('*')) => (State::BlockComment(depth + 1), 2),
            ('*', Some('/')) if depth == 1 => (State::Code, 2),
            ('*', Some('/')) => (State::BlockComment(depth - 1), 2),
            _ => (state, 1),
        },
        State::Str => match c {
            '\\' if next.is_some_and(|n| n != '\n') => (state, 2),
            '"' => (State::Code, 1),
            _ => (state, 1),
        },
        State::RawStr(hashes) => {
            if c == '"' && closes_raw(chars, i + 1, hashes) {
                (State::Code, 1 + hashes)
            } else {
                (state, 1)
            }
        }
    }
}

fn step_code(chars: &[char], i: usize) -> (State, usize) {
    let c = chars[i];
    let next = chars.get(i + 1).copied();
    match (c, next) {
        ('/', Some('/')) => (State::LineComment, 2),
        ('/', Some('*')) => (State::BlockComment(1), 2),
        ('"', _) => (State::Str, 1),
        ('r', _) => match raw_string_open(chars, i) {
            Some((hashes, len)) => (State::RawStr(hashes), len),
            None => (State::Code, 1),
        },
        ('\'', _) => (State::Code, char_literal_len(chars, i).unwrap_or(1)),
        _ => (State::Code, 1),
    }
}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// If an `r` at `i` opens a raw string (`r"`, `r#"`, `br"` …), returns the number of `#`
/// and the length of the opening delimiter.
fn raw_string_open(chars: &[char], i: usize) -> Option<(usize, usize)> {
    let prev = i.checked_sub(1).map(|p| chars[p]);
    let prev_ok = match prev {
        None => true,
        Some('b') => i < 2 || !is_ident_char(chars[i - 2]),
        Some(p) => !is_ident_char(p),
    };
    if !prev_ok {
        return None;
    }
    let mut j = i + 1;
    while chars.get(j) == Some(&'#') {
        j += 1;
    }
    (chars.get(j) == Some(&'"')).then_some((j - i - 1, j - i + 1))
}

fn closes_raw(chars: &[char], from: usize, hashes: usize) -> bool {
    (0..hashes).all(|k| chars.get(from + k) == Some(&'#'))
}

/// If the `'` at `i` opens a char literal, returns its full length; `None` for a lifetime.
fn char_literal_len(chars: &[char], i: usize) -> Option<usize> {
    match chars.get(i + 1) {
        Some('\\') => (i + 3..(i + 13).min(chars.len()))
            .find(|&j| chars[j] == '\'')
            .map(|j| j - i + 1),
        Some('\n') | None => None,
        Some(_) => (chars.get(i + 2) == Some(&'\'')).then_some(3),
    }
}
