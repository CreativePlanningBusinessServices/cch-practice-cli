pub mod account;
pub mod api;
pub mod call;
pub mod config_cmd;
pub mod graphql;
pub mod raw;
pub mod skill;
pub mod update;

use std::io::Read;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::client::{ApiResponse, FormPart, FormValue, RequestBody};
use crate::error::CliError;

/// The request-body flags shared by every command that sends a request. At most one of `data`,
/// `form` and `body_file` may be used.
#[derive(Debug, Default)]
pub struct BodyArgs {
    /// JSON: inline, `@file`, or `-` for stdin.
    pub data: Option<String>,
    /// Multipart fields: `name=value` or `name=@file`.
    pub form: Vec<String>,
    /// File sent verbatim as the request body.
    pub body_file: Option<PathBuf>,
    /// Content type for `body_file`.
    pub content_type: Option<String>,
}

impl BodyArgs {
    /// Turns the flags into the body to send, or `None` when no body flag was given.
    ///
    /// # Errors
    ///
    /// Returns [`CliError::Usage`] if more than one body flag is set, `--data` is not valid JSON,
    /// a `--form` field is malformed, or a referenced file cannot be read.
    pub fn into_request_body(self) -> Result<Option<RequestBody>, CliError> {
        let sources_given = usize::from(self.data.is_some())
            + usize::from(!self.form.is_empty())
            + usize::from(self.body_file.is_some());
        if sources_given > 1 {
            return Err(CliError::Usage(
                "use only one of --data, --form and --body-file".into(),
            ));
        }
        if self.content_type.is_some() && self.body_file.is_none() {
            return Err(CliError::Usage(
                "--content-type applies only to --body-file".into(),
            ));
        }
        if let Some(raw_data) = &self.data {
            return Ok(Some(RequestBody::Json(read_data_arg(raw_data)?)));
        }
        if let Some(body_path) = &self.body_file {
            return Ok(Some(RequestBody::Raw {
                bytes: read_file_bytes(body_path)?,
                content_type: self
                    .content_type
                    .unwrap_or_else(|| "application/octet-stream".into()),
            }));
        }
        if self.form.is_empty() {
            return Ok(None);
        }
        let parts = self
            .form
            .iter()
            .map(|field| parse_form_field(field))
            .collect::<Result<Vec<FormPart>, CliError>>()?;
        Ok(Some(RequestBody::Multipart(parts)))
    }
}

/// Shapes a success response for stdout, or writes its body to `output_path`.
///
/// Without an output path, a JSON body is returned as is, an empty body becomes `{"status"}`,
/// other text is wrapped as `{"status", "contentType", "text"}`, and a binary body is described
/// rather than printed.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if `output_path` already exists or cannot be written.
pub fn render_response(
    response: &ApiResponse,
    output_path: Option<&Path>,
) -> Result<Value, CliError> {
    if let Some(path) = output_path {
        if path.exists() {
            return Err(CliError::Usage(format!(
                "output file already exists: {}",
                path.display()
            )));
        }
        std::fs::write(path, &response.bytes).map_err(|write_error| {
            CliError::Usage(format!("cannot write {}: {write_error}", path.display()))
        })?;
        return Ok(json!({
            "status": response.status,
            "written": path.display().to_string(),
            "bytes": response.bytes.len(),
            "contentType": response.content_type,
        }));
    }
    if response.bytes.iter().all(u8::is_ascii_whitespace) {
        return Ok(json!({"status": response.status}));
    }
    if let Some(json_body) = response.json() {
        return Ok(json_body);
    }
    match std::str::from_utf8(&response.bytes) {
        Ok(text) => Ok(json!({
            "status": response.status,
            "contentType": response.content_type,
            "text": text,
        })),
        Err(_) => Ok(json!({
            "status": response.status,
            "contentType": response.content_type,
            "bytes": response.bytes.len(),
            "note": "binary response body not shown; re-run with --output <file> to save it",
        })),
    }
}

/// Reads a `--data` argument as JSON: `-` reads stdin, `@path` reads a file, and anything else is
/// parsed as inline JSON.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if stdin or the file cannot be read, or the text is not valid JSON.
pub fn read_data_arg(raw: &str) -> Result<Value, CliError> {
    let text = read_text_arg(raw)?;
    serde_json::from_str(&text)
        .map_err(|parse_error| CliError::Usage(format!("--data is not valid JSON: {parse_error}")))
}

/// Reads an argument that may be given inline, as `@path`, or as `-` for stdin.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if stdin or the file cannot be read.
pub fn read_text_arg(raw: &str) -> Result<String, CliError> {
    if raw == "-" {
        let mut buffer = String::new();
        std::io::stdin()
            .read_to_string(&mut buffer)
            .map_err(|io_error| CliError::Usage(format!("cannot read stdin: {io_error}")))?;
        Ok(buffer)
    } else if let Some(file_path) = raw.strip_prefix('@') {
        std::fs::read_to_string(file_path)
            .map_err(|io_error| CliError::Usage(format!("cannot read {file_path}: {io_error}")))
    } else {
        Ok(raw.to_string())
    }
}

/// Parses repeated `--query key=value` flags.
///
/// # Errors
///
/// Returns [`CliError::Usage`] naming `flag_name` if any pair has no `=`.
pub fn parse_key_value_pairs(
    pairs: &[String],
    flag_name: &str,
) -> Result<Vec<(String, String)>, CliError> {
    pairs
        .iter()
        .map(|pair| {
            let (key, value) = pair.split_once('=').ok_or_else(|| {
                CliError::Usage(format!(
                    "{flag_name} must be in key=value form, got '{pair}'"
                ))
            })?;
            Ok((key.to_string(), value.to_string()))
        })
        .collect()
}

/// Parses repeated `--header 'Name: value'` flags.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if any pair has no `:`.
pub fn parse_header_pairs(pairs: &[String]) -> Result<Vec<(String, String)>, CliError> {
    pairs
        .iter()
        .map(|pair| {
            let (name, value) = pair.split_once(':').ok_or_else(|| {
                CliError::Usage(format!(
                    "--header must be in 'Name: value' form, got '{pair}'"
                ))
            })?;
            Ok((name.trim().to_string(), value.trim().to_string()))
        })
        .collect()
}

fn parse_form_field(field: &str) -> Result<FormPart, CliError> {
    let (name, raw_value) = field.split_once('=').ok_or_else(|| {
        CliError::Usage(format!(
            "--form must be in name=value or name=@file form, got '{field}'"
        ))
    })?;
    let value = match raw_value.strip_prefix('@') {
        Some(file_path) => {
            let path = PathBuf::from(file_path);
            FormValue::File {
                bytes: read_file_bytes(&path)?,
                path,
            }
        }
        None => FormValue::Text(raw_value.to_string()),
    };
    Ok(FormPart {
        name: name.to_string(),
        value,
    })
}

fn read_file_bytes(path: &Path) -> Result<Vec<u8>, CliError> {
    std::fs::read(path)
        .map_err(|io_error| CliError::Usage(format!("cannot read {}: {io_error}", path.display())))
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    fn response(bytes: &[u8], content_type: &str) -> ApiResponse {
        ApiResponse {
            status: 200,
            content_type: Some(content_type.into()),
            bytes: bytes.to_vec(),
        }
    }

    #[test]
    fn reads_inline_json_and_json_from_a_file() {
        assert_eq!(
            read_data_arg(r#"{"ClientGuid": "abc"}"#).unwrap(),
            json!({"ClientGuid": "abc"})
        );
        let mut temp_file = tempfile::NamedTempFile::new().unwrap();
        write!(temp_file, r#"{{"PageSize": 10}}"#).unwrap();
        let file_arg = format!("@{}", temp_file.path().display());
        assert_eq!(read_data_arg(&file_arg).unwrap(), json!({"PageSize": 10}));
    }

    #[test]
    fn rejects_invalid_json_and_missing_files() {
        assert!(matches!(read_data_arg("not json"), Err(CliError::Usage(_))));
        assert!(matches!(
            read_data_arg("@/nonexistent"),
            Err(CliError::Usage(_))
        ));
    }

    #[test]
    fn body_flags_are_mutually_exclusive() {
        let args = BodyArgs {
            data: Some("{}".into()),
            form: vec!["a=b".into()],
            ..BodyArgs::default()
        };
        assert!(matches!(args.into_request_body(), Err(CliError::Usage(_))));
        let content_type_alone = BodyArgs {
            content_type: Some("text/xml".into()),
            ..BodyArgs::default()
        };
        assert!(matches!(
            content_type_alone.into_request_body(),
            Err(CliError::Usage(_))
        ));
    }

    #[test]
    fn body_file_is_sent_verbatim_with_its_content_type() {
        let mut temp_file = tempfile::NamedTempFile::new().unwrap();
        temp_file.write_all(b"<Return/>").unwrap();
        let args = BodyArgs {
            body_file: Some(temp_file.path().to_path_buf()),
            content_type: Some("text/xml".into()),
            ..BodyArgs::default()
        };
        let Some(RequestBody::Raw {
            bytes,
            content_type,
        }) = args.into_request_body().unwrap()
        else {
            panic!("expected a raw body");
        };
        assert_eq!(bytes, b"<Return/>");
        assert_eq!(content_type, "text/xml");
    }

    #[test]
    fn form_fields_accept_text_and_files() {
        let mut temp_file = tempfile::NamedTempFile::new().unwrap();
        temp_file.write_all(b"data").unwrap();
        let args = BodyArgs {
            form: vec![
                "kind=import".into(),
                format!("file=@{}", temp_file.path().display()),
            ],
            ..BodyArgs::default()
        };
        let Some(RequestBody::Multipart(parts)) = args.into_request_body().unwrap() else {
            panic!("expected a multipart body");
        };
        assert_eq!(parts.len(), 2);
        assert!(matches!(&parts[0].value, FormValue::Text(text) if text == "import"));
        assert!(matches!(&parts[1].value, FormValue::File { bytes, .. } if bytes == b"data"));
    }

    #[test]
    fn render_response_passes_json_through_and_wraps_everything_else() {
        assert_eq!(
            render_response(&response(br#"[{"Id":1}]"#, "application/json"), None).unwrap(),
            json!([{"Id": 1}])
        );
        assert_eq!(
            render_response(&response(b"", "application/json"), None).unwrap(),
            json!({"status": 200})
        );
        assert_eq!(
            render_response(&response(b"<ok/>", "text/xml"), None).unwrap(),
            json!({"status": 200, "contentType": "text/xml", "text": "<ok/>"})
        );
        let binary =
            render_response(&response(&[0xff, 0xfe, 0x00], "application/pdf"), None).unwrap();
        assert_eq!(binary["bytes"], 3);
        assert!(binary["note"].as_str().unwrap().contains("--output"));
    }

    #[test]
    fn render_response_writes_the_body_to_a_new_file_only() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("return.pdf");
        let written = render_response(&response(b"%PDF", "application/pdf"), Some(&path)).unwrap();
        assert_eq!(written["bytes"], 4);
        assert_eq!(std::fs::read(&path).unwrap(), b"%PDF");
        assert!(matches!(
            render_response(&response(b"%PDF", "application/pdf"), Some(&path)),
            Err(CliError::Usage(_))
        ));
    }

    #[test]
    fn header_and_query_pairs_are_validated() {
        assert_eq!(
            parse_header_pairs(&["Accept: text/csv".into()]).unwrap(),
            vec![("Accept".to_string(), "text/csv".to_string())]
        );
        assert!(parse_header_pairs(&["nocolon".into()]).is_err());
        assert_eq!(
            parse_key_value_pairs(&["$top=5".into()], "--query").unwrap(),
            vec![("$top".to_string(), "5".to_string())]
        );
        assert!(parse_key_value_pairs(&["novalue".into()], "--query").is_err());
    }
}
