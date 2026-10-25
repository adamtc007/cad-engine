//! The add-in's reply, decoded: one JSON line per request (the protocol in
//! `substrate/fusion/README.md`). What the script printed is its report,
//! one `RESULT key=value` line per fact, as cad-freecad's scripts print
//! theirs; the decoder reads them and takes nothing else from the text.

use std::collections::BTreeMap;

use serde_json::Value;

/// Why a script did not run to its end, as the add-in reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScriptError {
    /// The script raised: the exception's type name, its message and the
    /// traceback.
    Raised {
        kind: String,
        message: String,
        traceback: String,
    },
    /// It did not finish within the request's timeout.
    Timeout(String),
    /// The add-in could not read the request.
    Request(String),
    /// The script ran, and its document could not be closed.
    Close(String),
}

impl std::fmt::Display for ScriptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ScriptError::Raised { kind, message, .. } => {
                write!(f, "the script raised {kind}: {message}")
            }
            ScriptError::Timeout(m) => write!(f, "the script timed out: {m}"),
            ScriptError::Request(m) => write!(f, "the add-in could not read the request: {m}"),
            ScriptError::Close(m) => write!(f, "the script's document did not close: {m}"),
        }
    }
}

/// A request's reply: whether the script ran to its end, what it printed
/// on stdout and stderr, why not where it did not, Fusion's version, and
/// how long it took the add-in.
#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    id: Option<u64>,
    stdout: String,
    stderr: String,
    error: Option<ScriptError>,
    fusion: String,
    seconds: f64,
}

/// Why a reply line is not a reply.
pub(crate) fn decode(line: &str) -> Result<Reply, String> {
    let v: Value = serde_json::from_str(line).map_err(|e| format!("not JSON: {e}"))?;
    let text = |k: &str| -> Result<String, String> {
        match v.get(k) {
            Some(Value::String(s)) => Ok(s.clone()),
            Some(Value::Null) | None => Ok(String::new()),
            Some(_) => Err(format!("`{k}` is not text")),
        }
    };
    let ok = v
        .get("ok")
        .and_then(Value::as_bool)
        .ok_or("no `ok` in the reply")?;
    let error = match v.get("error") {
        Some(Value::Null) | None => None,
        Some(e) => {
            let field = |k: &str| e.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
            let message = field("message");
            Some(match field("type").as_str() {
                "Timeout" => ScriptError::Timeout(message),
                "Request" => ScriptError::Request(message),
                "Close" => ScriptError::Close(message),
                other => ScriptError::Raised {
                    kind: other.to_owned(),
                    message,
                    traceback: field("traceback"),
                },
            })
        }
    };
    if ok == error.is_some() {
        return Err("`ok` and `error` disagree".to_owned());
    }
    Ok(Reply {
        id: v.get("id").and_then(Value::as_u64),
        stdout: text("stdout")?,
        stderr: text("stderr")?,
        error,
        fusion: text("fusion")?,
        seconds: v.get("seconds").and_then(Value::as_f64).unwrap_or(0.0),
    })
}

impl Reply {
    /// The request's id it answers, where it names one.
    pub(crate) fn id(&self) -> Option<u64> {
        self.id
    }

    /// Whether the script ran to its end.
    pub fn ok(&self) -> bool {
        self.error.is_none()
    }

    /// What the script printed.
    pub fn stdout(&self) -> &str {
        &self.stdout
    }

    /// What the script wrote to stderr.
    pub fn stderr(&self) -> &str {
        &self.stderr
    }

    /// Why it did not run to its end.
    pub fn error(&self) -> Option<&ScriptError> {
        self.error.as_ref()
    }

    /// Fusion's version, as its API gives it.
    pub fn fusion(&self) -> &str {
        &self.fusion
    }

    /// How long the add-in took over it, in seconds.
    pub fn seconds(&self) -> f64 {
        self.seconds
    }

    /// The script's report: each `RESULT key=value` line it printed, the
    /// last of a key's.
    pub fn results(&self) -> BTreeMap<String, String> {
        self.stdout
            .lines()
            .filter_map(|l| l.strip_prefix("RESULT "))
            .filter_map(|l| l.split_once('='))
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reply_is_decoded_and_its_report_read() {
        let r = decode(r#"{"id": 7, "ok": true, "stdout": "noise\nRESULT body.count=1\nRESULT body.isValid=True\n", "stderr": "", "error": null, "fusion": "2.0.21508", "seconds": 1.25}"#).unwrap();
        assert!(r.ok());
        assert_eq!(r.id(), Some(7));
        assert_eq!(r.fusion(), "2.0.21508");
        let res = r.results();
        assert_eq!(res["body.count"], "1");
        assert_eq!(res["body.isValid"], "True");
        assert_eq!(res.len(), 2);
    }

    #[test]
    fn an_error_is_typed() {
        let raised = decode(r#"{"id": 1, "ok": false, "stdout": "", "stderr": "", "error": {"type": "RuntimeError", "message": "3 : invalid profile", "traceback": "Traceback ..."}, "fusion": "x", "seconds": 0.1}"#).unwrap();
        assert!(
            matches!(raised.error(), Some(ScriptError::Raised { kind, .. }) if kind == "RuntimeError")
        );
        let late = decode(r#"{"id": 1, "ok": false, "stdout": "", "stderr": "", "error": {"type": "Timeout", "message": "not finished in 5 s", "traceback": ""}, "fusion": "x", "seconds": 0}"#).unwrap();
        assert_eq!(
            late.error(),
            Some(&ScriptError::Timeout("not finished in 5 s".to_owned()))
        );
    }

    #[test]
    fn a_line_that_is_not_a_reply_is_refused() {
        assert!(decode("RESULT x=1").is_err());
        assert!(decode(r#"{"stdout": ""}"#).is_err());
        assert!(decode(r#"{"ok": true, "error": {"type": "Timeout"}}"#).is_err());
    }
}
