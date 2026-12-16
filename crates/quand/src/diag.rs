use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, Clone)]
pub struct Diag {
    pub file: String,
    pub span: Span,
    pub msg: String,
    /// Stable diagnostic code (see `quand explain <code>`). Prefer setting
    /// this explicitly via [`Diag::coded`] at the construction site; the
    /// substring-derived fallback in [`Diag::new`] exists only for call
    /// sites that have not been migrated yet (Phase 03, TD-02).
    pub code: &'static str,
    /// Optional one-line remediation hint rendered by the CLI.
    pub help: Option<&'static str>,
}

impl Diag {
    /// Legacy constructor: derives the code from the message text via
    /// [`code_for`]. New code should use [`Diag::coded`].
    pub fn new(file: &str, span: Span, msg: impl Into<String>) -> Self {
        let msg = msg.into();
        Diag {
            code: code_for(&msg),
            file: file.to_string(),
            span,
            msg,
            help: None,
        }
    }

    /// Structured constructor with an explicit, stable diagnostic code.
    pub fn coded(file: &str, span: Span, code: &'static str, msg: impl Into<String>) -> Self {
        Diag {
            file: file.to_string(),
            span,
            msg: msg.into(),
            code,
            help: None,
        }
    }

    pub fn with_help(mut self, help: &'static str) -> Self {
        self.help = Some(help);
        self
    }
}

/// Legacy substring-based code derivation. Retained only as the fallback
/// for not-yet-migrated `Diag::new` call sites; do not add new mappings
/// here — use [`Diag::coded`] with an explicit code instead.
pub fn code_for(msg: &str) -> &'static str {
    let m = msg;
    if m.contains("too large")
        || m.contains("too many tokens")
        || m.contains("maximum")
        || m.contains("exceeds maximum")
        || m.contains("too deep")
        || m.contains("step limit")
        || m.contains("call depth")
    {
        "E001"
    } else if m.contains("unknown identifier")
        || m.contains("unknown function")
        || m.contains("unknown type")
        || m.contains("unknown variant")
        || m.contains("has no field")
    {
        "E002"
    } else if m.contains("type mismatch")
        || m.contains("expects")
            && (m.contains("found")
                || m.contains("List")
                || m.contains("Int")
                || m.contains("Bool")
                || m.contains("String"))
    {
        "E003"
    } else if m.contains("immutable") {
        "E008"
    } else if m.contains("without returning") || m.contains("return value") {
        "E009"
    } else if m.contains("non-exhaustive") || m.contains("duplicate match arm") {
        "E010"
    } else if m.contains("index out of bounds") {
        "E005"
    } else if m.contains("permission denied") {
        "E006"
    } else if m.contains("assertion failed") {
        "E007"
    } else if m.contains("division by zero")
        || m.contains("integer overflow")
        || m.contains("non-finite")
    {
        "E011"
    } else if m.contains("expected")
        || m.contains("unexpected")
        || m.contains("unterminated")
        || m.contains("inconsistent indentation")
        || m.contains("tab character")
    {
        "E004"
    } else {
        "E000"
    }
}

impl fmt::Display for Diag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}:{}: error[{}]: {}",
            self.file, self.span.line, self.span.col, self.code, self.msg
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coded_diag_display_uses_explicit_code() {
        let d = Diag::coded(
            "main.qd",
            Span { line: 3, col: 5 },
            "E003",
            "type mismatch: expected Int, found String",
        );
        assert_eq!(
            d.to_string(),
            "main.qd:3:5: error[E003]: type mismatch: expected Int, found String"
        );
    }

    #[test]
    fn coded_diag_ignores_message_wording_for_code() {
        // The explicit code wins even if the wording would fall back to E000.
        let d = Diag::coded(
            "a.qd",
            Span { line: 1, col: 1 },
            "E002",
            "something entirely custom",
        );
        assert_eq!(d.code, "E002");
        assert!(d.to_string().contains("error[E002]"));
    }

    #[test]
    fn diag_help_is_stored_for_renderer() {
        let d = Diag::coded("a.qd", Span { line: 1, col: 1 }, "E003", "mismatch")
            .with_help("provide an integer value");
        assert_eq!(d.help, Some("provide an integer value"));
    }

    #[test]
    fn legacy_new_fallback_classifies_known_phrases() {
        // Fallback behaviour is pinned so unmigrated sites keep stable codes.
        assert_eq!(
            Diag::new("a.qd", Span { line: 1, col: 1 }, "x exceeds maximum").code,
            "E001"
        );
        assert_eq!(
            Diag::new("a.qd", Span { line: 1, col: 1 }, "unknown identifier 'y'").code,
            "E002"
        );
        assert_eq!(
            Diag::new("a.qd", Span { line: 1, col: 1 }, "unclassified problem").code,
            "E000"
        );
    }
}
