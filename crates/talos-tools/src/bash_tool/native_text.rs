//! Conservative text contracts for one Windows foreground PowerShell call.
//! This parser selects a decoder only. The original source always goes
//! through normal command approval and reaches PowerShell unchanged.

pub(crate) mod gbk;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum NativeText {
    #[default]
    System,
    ExplicitUtf8,
    Utf8,
    PythonUtf8,
    Gbk {
        raw_out: bool,
        raw_err: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PythonIo {
    Unset,
    Utf8,
    Gbk,
    Other,
}

impl PythonIo {
    pub(crate) fn from_env(value: Option<&std::ffi::OsStr>) -> Self {
        let Some(value) = value else {
            return Self::Unset;
        };
        let Some(value) = value.to_str() else {
            return Self::Other;
        };
        let name = value.split(':').next().unwrap_or_default();
        match name.to_ascii_lowercase().as_str() {
            "utf-8" | "utf8" | "utf_8" | "cp65001" => Self::Utf8,
            "gbk" | "cp936" | "936" | "ms936" => Self::Gbk,
            _ => Self::Other,
        }
    }
}

impl NativeText {
    pub(crate) fn select(source: &str, inherited: PythonIo, explicit: bool) -> Self {
        if explicit {
            Self::ExplicitUtf8
        } else {
            recognize(source, inherited).unwrap_or_default()
        }
    }

    // The additional Execute resource is displayed in the approval scope.
    // Keep the explicit option's existing identity distinct from defaults.
    pub(super) fn scope(self) -> Option<&'static str> {
        match self {
            Self::System => None,
            Self::ExplicitUtf8 => Some("native-utf-8"),
            Self::Utf8 => Some("private-utf-8"),
            Self::PythonUtf8 => Some("private-utf-8:PYTHONIOENCODING=utf-8"),
            Self::Gbk { .. } => Some("private-gbk"),
        }
    }
}

// Only literal assignments, a single text producer, optional stderr
// merge and simple selectors. Reject substitutions, extra statements,
// redirections and any unconsumed source. Never execute a parser probe.
fn recognize(source: &str, inherited: PythonIo) -> Option<NativeText> {
    if source.len() > 3 * 32_767 || source.contains(['\0', '‘', '’', '‚', '‛', '“', '”', '„', '‟'])
    {
        return None;
    }
    let mut input = Words(source.trim_matches([' ', '\t', '\n', '\r']));
    let mut encoding = None;
    let mut code = false;
    while input.0.starts_with('$') {
        let (name, rest) = input.0.split_once('=')?;
        let name = name.trim_end_matches([' ', '\t']);
        input.0 = rest.trim_start_matches([' ', '\t']);
        let value = input.quoted()?;
        if name.eq_ignore_ascii_case("$env:PYTHONIOENCODING") && encoding.is_none() {
            encoding = Some(PythonIo::from_env(Some(std::ffi::OsStr::new(value))));
        } else if name.eq_ignore_ascii_case("$code") && !code {
            code = true;
        } else {
            return None;
        }
        input.0 = input
            .0
            .strip_prefix([';', '\r', '\n'])?
            .trim_start_matches([' ', '\t', '\n', '\r']);
    }
    let invoked = input.take("&");
    let program = if invoked {
        input.literal()?
    } else {
        input.bare()?
    };
    // A bare name relies on normal command resolution. Never identify a
    // path by an extensionless basename or accept a wildcard executable.
    let file = program.rsplit(['/', '\\']).next()?.to_ascii_lowercase();
    if program.contains(['*', '?', '[', ']'])
        || (file.len() != program.len() && !file.ends_with(".exe"))
    {
        return None;
    }
    let program = file.strip_suffix(".exe").unwrap_or(&file);
    let python = match program {
        "python" | "python3" | "py" => true,
        "node" if encoding.is_none() => false,
        _ => return None,
    };
    if python {
        // Only an explicit Python 3 inline call. A script's shebang can
        // make the Python launcher select another interpreter or options.
        if program == "py" {
            let v = input.bare()?;
            if v != "-3" && v.strip_prefix("-3.")?.parse::<u8>().is_err() {
                return None;
            }
        }
        while input.0.starts_with('-') && !input.0.starts_with("-c") && !input.0.starts_with("-m") {
            match input.bare()? {
                "-X" if input.bare()? == "utf8" => {}
                "-Xutf8" => {}
                flag if flag.len() > 1 && flag[1..].bytes().all(|b| b"BbOqSsuv".contains(&b)) => {}
                _ => return None,
            }
        }
    }
    let inline = if python {
        input.take("-c")
    } else {
        input.take("-e") || input.take("--eval") || input.take("-p") || input.take("--print")
    };
    if program == "py" && !inline {
        return None;
    }
    if code {
        if !python || !inline || !input.take("$code") {
            return None;
        }
    } else if python && !inline && input.take("-m") {
        let module = input.bare()?;
        if !module
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_'))
        {
            return None;
        }
    } else {
        let target = input.literal()?;
        if !inline {
            let ext = target.rsplit_once('.')?.1.to_ascii_lowercase();
            if target.starts_with('-')
                || !matches!(
                    (python, ext.as_str()),
                    (true, "py" | "pyz") | (false, "js" | "cjs" | "mjs")
                )
            {
                return None;
            }
        }
    }
    while !input.0.is_empty() && !input.0.starts_with("2>&1") && !input.0.starts_with('|') {
        input.literal()?;
    }
    let merge = input.take("2>&1");
    let filtered = input.take("|");
    if filtered {
        if !matches!(
            input.bare()?.to_ascii_lowercase().as_str(),
            "select-object" | "select"
        ) {
            return None;
        }
        if !input.0.is_empty() {
            if !matches!(
                input.bare()?.to_ascii_lowercase().as_str(),
                "-last" | "-first" | "-skip"
            ) {
                return None;
            }
            let count = input.bare()?;
            if !count.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            count.parse::<i32>().ok()?;
        }
    }
    if !input.0.is_empty() {
        return None;
    }
    Some(if !python {
        NativeText::Utf8
    } else {
        match encoding.unwrap_or(inherited) {
            PythonIo::Unset => NativeText::PythonUtf8,
            PythonIo::Utf8 => NativeText::Utf8,
            PythonIo::Gbk => NativeText::Gbk {
                raw_out: !filtered,
                raw_err: !merge,
            },
            PythonIo::Other => NativeText::System,
        }
    })
}

struct Words<'a>(&'a str);

impl<'a> Words<'a> {
    fn take(&mut self, token: &str) -> bool {
        let Some(rest) = self.0.strip_prefix(token) else {
            return false;
        };
        if token != "|" && !rest.is_empty() && !rest.starts_with([' ', '\t', '|']) {
            return false;
        }
        self.0 = rest.trim_start_matches([' ', '\t']);
        true
    }

    fn bare(&mut self) -> Option<&'a str> {
        let n = self.0.find([' ', '\t', '|']).unwrap_or(self.0.len());
        let word = &self.0[..n];
        if word.is_empty()
            || !word
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_-.:/\\".contains(&b))
        {
            return None;
        }
        self.0 = self.0[n..].trim_start_matches([' ', '\t']);
        Some(word)
    }

    fn literal(&mut self) -> Option<&'a str> {
        if self.0.starts_with(['\'', '"']) {
            self.quoted()
        } else {
            self.bare()
        }
    }

    fn quoted(&mut self) -> Option<&'a str> {
        let quote = self.0.chars().next()?;
        if !matches!(quote, '\'' | '"') {
            return None;
        }
        // Doubled delimiters are literal characters, including apostrophes
        // in Python code. Keep the original bytes for all matching.
        let body = &self.0[1..];
        let mut remaining = body;
        let rest = loop {
            let (_, rest) = remaining.split_once(quote)?;
            if let Some(more) = rest.strip_prefix(quote) {
                remaining = more;
            } else {
                break rest;
            }
        };
        let text = &body[..body.len() - rest.len() - 1];
        if (quote == '"' && text.contains(['$', '\x60']))
            || (!rest.is_empty() && !rest.starts_with([' ', '\t', ';', '\r', '\n', '|']))
        {
            return None;
        }
        self.0 = rest.trim_start_matches([' ', '\t']);
        Some(text)
    }
}

#[cfg(test)]
mod tests;
