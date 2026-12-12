// SPDX-License-Identifier: MIT OR Apache-2.0
//! Soil bootstrap interpreter as a `wasm32-wasip2` command.
//!
//! Wasmtime links the `wasi:cli` and `wasi:io` imports. This binary maps the
//! dynamic Soil `host-call` names onto those imports. It is the temporary
//! runner until the Soil compiler emits direct WIT imports.

use soil_lang::sexp::Value;
use soil_lang::{Host, Runtime};

use wasip2::io::poll::Pollable;

wit_bindgen::generate!({ path: "wit", world: "service-host", generate_all });

use wasip2::io::streams::{InputStream, OutputStream, StreamError};

struct WasmHost {
    stdin: Option<InputStream>,
    stdout: Option<OutputStream>,
    stderr: Option<OutputStream>,
    pollables: Vec<Pollable>,
}

impl WasmHost {
    fn new() -> Self {
        Self {
            stdin: None,
            stdout: None,
            stderr: None,
            pollables: Vec::new(),
        }
    }

    fn stdin(&mut self) -> &InputStream {
        self.stdin.get_or_insert_with(wasip2::cli::stdin::get_stdin)
    }

    fn stdout(&mut self) -> &OutputStream {
        self.stdout
            .get_or_insert_with(wasip2::cli::stdout::get_stdout)
    }

    fn stderr(&mut self) -> &OutputStream {
        self.stderr
            .get_or_insert_with(wasip2::cli::stderr::get_stderr)
    }
}

fn ok(value: Value) -> Value {
    Value::List(vec![Value::Symbol("ok".into()), value])
}

fn err(message: impl ToString) -> Value {
    Value::List(vec![
        Value::Symbol("err".into()),
        Value::String(message.to_string()),
    ])
}

fn stream_error(error: StreamError) -> Value {
    err(format!("{error:?}"))
}

fn bytes(value: &Value) -> Result<Vec<u8>, String> {
    let Some(items) = value.as_list() else {
        return Err("bytes: expected a list".into());
    };
    items
        .iter()
        .map(|item| match item {
            Value::Int(byte) if (0..=255).contains(byte) => Ok(*byte as u8),
            _ => Err("bytes: expected integers in 0..=255".into()),
        })
        .collect()
}

fn byte_list(bytes: impl IntoIterator<Item = u8>) -> Value {
    Value::List(
        bytes
            .into_iter()
            .map(|byte| Value::Int(i64::from(byte)))
            .collect(),
    )
}

fn image_value(image: crate::loam::image_control::control::Image) -> Value {
    Value::List(vec![
        Value::List(vec![Value::Keyword("id".into()), Value::String(image.id)]),
        Value::List(vec![
            Value::Keyword("spore".into()),
            Value::String(image.spore),
        ]),
        Value::List(vec![
            Value::Keyword("generation".into()),
            Value::Int(image.generation as i64),
        ]),
        Value::List(vec![
            Value::Keyword("actor".into()),
            Value::String(image.actor),
        ]),
        Value::List(vec![
            Value::Keyword("desktop".into()),
            Value::String(image.desktop),
        ]),
        Value::List(vec![
            Value::Keyword("state".into()),
            Value::String(image.state),
        ]),
    ])
}

fn attachment_value(attachment: crate::loam::image_control::control::Attachment) -> Value {
    Value::List(vec![
        Value::List(vec![
            Value::Keyword("handle".into()),
            Value::String(attachment.handle),
        ]),
        Value::List(vec![
            Value::Keyword("image".into()),
            Value::String(attachment.image),
        ]),
        Value::List(vec![
            Value::Keyword("generation".into()),
            Value::Int(attachment.generation as i64),
        ]),
        Value::List(vec![
            Value::Keyword("actor".into()),
            Value::String(attachment.actor),
        ]),
        Value::List(vec![
            Value::Keyword("desktop".into()),
            Value::String(attachment.desktop),
        ]),
        Value::List(vec![
            Value::Keyword("state".into()),
            Value::String(attachment.state),
        ]),
        Value::List(vec![
            Value::Keyword("started-ms".into()),
            Value::Int(attachment.started_ms as i64),
        ]),
    ])
}

fn capability_value(capability: crate::loam::image_control::control::Capability) -> Value {
    Value::List(vec![
        Value::List(vec![
            Value::Keyword("interface-name".into()),
            Value::String(capability.interface_name),
        ]),
        Value::List(vec![
            Value::Keyword("function".into()),
            Value::String(capability.function),
        ]),
        Value::List(vec![
            Value::Keyword("input-schema".into()),
            Value::String(capability.input_schema),
        ]),
        Value::List(vec![
            Value::Keyword("output-schema".into()),
            Value::String(capability.output_schema),
        ]),
        Value::List(vec![
            Value::Keyword("result-kind".into()),
            Value::String(capability.result_kind),
        ]),
    ])
}

impl Host for WasmHost {
    fn granted(&self, interface: &str, function: &str) -> bool {
        matches!(
            (interface, function),
            ("wasi:cli/stdin", "get-stdin")
                | ("wasi:cli/stdout", "get-stdout")
                | ("wasi:cli/stderr", "get-stderr")
                | ("wasi:io/streams", "input-stream.blocking-read")
                | ("wasi:io/streams", "output-stream.blocking-write-and-flush")
                | ("wasi:io/streams", "output-stream.blocking-flush")
                | ("wasi:filesystem", "read")
                | ("wasi:filesystem", "write")
                | ("wasi:filesystem", "list")
                | ("wasi:filesystem", "mkdir")
                | ("wasi:clocks/monotonic-clock", "now")
                | ("wasi:clocks/monotonic-clock", "resolution")
                | ("wasi:clocks/wall-clock", "now")
                | ("wasi:clocks/wall-clock", "resolution")
                | ("wasi:clocks/monotonic-clock", "subscribe-duration")
                | ("wasi:io/poll", "poll")
                | ("loam:image-project/projection", "catalog")
                | ("loam:image-project/projection", "call")
                | ("loam:image-control/control", "create")
                | ("loam:image-control/control", "attach")
                | ("loam:image-control/control", "status")
                | ("loam:image-control/control", "capabilities")
                | ("loam:image-control/control", "eval")
                | ("loam:image-control/control", "invoke")
                | ("loam:image-control/control", "attach-handle")
                | ("loam:image-control/control", "detach")
                | ("loam:image-control/control", "status-handle")
                | ("loam:image-control/control", "capabilities-handle")
                | ("loam:image-control/control", "eval-handle")
                | ("loam:image-control/control", "stop")
        )
    }

    fn call(
        &mut self,
        interface: &str,
        function: &str,
        args: &[Value],
    ) -> std::result::Result<Value, String> {
        match (interface, function) {
            ("wasi:cli/stdin", "get-stdin") => {
                self.stdin();
                Ok(Value::Int(1))
            }
            ("wasi:cli/stdout", "get-stdout") => {
                self.stdout();
                Ok(Value::Int(2))
            }
            ("wasi:cli/stderr", "get-stderr") => {
                self.stderr();
                Ok(Value::Int(3))
            }
            ("wasi:io/streams", "input-stream.blocking-read") => {
                let handle = args.first().and_then(Value::as_f64).unwrap_or(0.0);
                let len = args.get(1).and_then(Value::as_f64).unwrap_or(0.0) as u64;
                if handle != 1.0 {
                    return Ok(err("unknown input stream"));
                }
                Ok(match self.stdin().blocking_read(len) {
                    Ok(data) => ok(byte_list(data)),
                    Err(error) => stream_error(error),
                })
            }
            ("wasi:io/streams", "output-stream.blocking-write-and-flush") => {
                let handle = args.first().and_then(Value::as_f64).unwrap_or(0.0);
                let Some(contents) = args.get(1) else {
                    return Ok(err("write needs bytes"));
                };
                let data = bytes(contents)?;
                let result = match handle {
                    2.0 => self.stdout().blocking_write_and_flush(&data),
                    3.0 => self.stderr().blocking_write_and_flush(&data),
                    _ => return Ok(err("unknown output stream")),
                };
                Ok(match result {
                    Ok(()) => ok(Value::Bool(true)),
                    Err(error) => stream_error(error),
                })
            }
            ("wasi:clocks/monotonic-clock", "now") => {
                Ok(Value::Int(wasip2::clocks::monotonic_clock::now() as i64))
            }
            ("wasi:clocks/monotonic-clock", "resolution") => Ok(Value::Int(
                wasip2::clocks::monotonic_clock::resolution() as i64,
            )),
            ("wasi:clocks/wall-clock", "now") => {
                let clock = wasip2::clocks::wall_clock::now();
                Ok(Value::List(vec![
                    Value::List(vec![
                        Value::Keyword("seconds".into()),
                        Value::Int(clock.seconds as i64),
                    ]),
                    Value::List(vec![
                        Value::Keyword("nanoseconds".into()),
                        Value::Int(i64::from(clock.nanoseconds)),
                    ]),
                ]))
            }
            ("wasi:clocks/wall-clock", "resolution") => {
                let clock = wasip2::clocks::wall_clock::resolution();
                Ok(Value::List(vec![
                    Value::List(vec![
                        Value::Keyword("seconds".into()),
                        Value::Int(clock.seconds as i64),
                    ]),
                    Value::List(vec![
                        Value::Keyword("nanoseconds".into()),
                        Value::Int(i64::from(clock.nanoseconds)),
                    ]),
                ]))
            }
            ("wasi:clocks/monotonic-clock", "subscribe-duration") => {
                let duration = args.first().and_then(Value::as_f64).unwrap_or(0.0) as u64;
                let pollable = wasip2::clocks::monotonic_clock::subscribe_duration(duration);
                self.pollables.push(pollable);
                Ok(Value::Int(self.pollables.len() as i64))
            }
            ("loam:image-project/projection", "catalog") => {
                let result = loam::image_project::projection::catalog();
                Ok(match result {
                    Ok(items) => ok(Value::List(
                        items
                            .into_iter()
                            .map(|item| {
                                Value::List(vec![
                                    Value::List(vec![
                                        Value::Keyword("interface-name".into()),
                                        Value::String(item.interface_name),
                                    ]),
                                    Value::List(vec![
                                        Value::Keyword("function".into()),
                                        Value::String(item.function),
                                    ]),
                                    Value::List(vec![
                                        Value::Keyword("input-schema".into()),
                                        Value::String(item.input_schema),
                                    ]),
                                    Value::List(vec![
                                        Value::Keyword("output-schema".into()),
                                        Value::String(item.output_schema),
                                    ]),
                                    Value::List(vec![
                                        Value::Keyword("result-kind".into()),
                                        Value::String(item.result_kind),
                                    ]),
                                ])
                            })
                            .collect(),
                    )),
                    Err(error) => err(format!("{error:?}")),
                })
            }
            ("loam:image-project/projection", "call") => {
                let tool = args
                    .first()
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                let arguments = args
                    .get(1)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                let result = loam::image_project::projection::call(&tool, &arguments);
                Ok(match result {
                    Ok(content) => ok(Value::List(vec![
                        Value::List(vec![
                            Value::Keyword("result-kind".into()),
                            Value::String(content.result_kind),
                        ]),
                        Value::List(vec![
                            Value::Keyword("json".into()),
                            Value::String(content.json),
                        ]),
                        Value::List(vec![
                            Value::Keyword("bytes".into()),
                            match content.bytes {
                                Some(b) => byte_list(b),
                                None => Value::Nil,
                            },
                        ]),
                        Value::List(vec![
                            Value::Keyword("data-base64".into()),
                            match content.data_base64 {
                                Some(s) => Value::String(s),
                                None => Value::Nil,
                            },
                        ]),
                        Value::List(vec![
                            Value::Keyword("uri".into()),
                            match content.uri {
                                Some(s) => Value::String(s),
                                None => Value::Nil,
                            },
                        ]),
                        Value::List(vec![
                            Value::Keyword("byte-length".into()),
                            Value::Int(content.byte_length as i64),
                        ]),
                    ])),
                    Err(error) => err(format!("{error:?}")),
                })
            }
            ("loam:image-control/control", "create") => {
                let id = args
                    .first()
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                let spore = args
                    .get(1)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                let context = args
                    .get(2)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                Ok(
                    match crate::loam::image_control::control::create(&id, &spore, &context) {
                        Ok(image) => ok(image_value(image)),
                        Err(error) => err(format!("{error:?}")),
                    },
                )
            }
            ("loam:image-control/control", "attach") => {
                let id = args
                    .first()
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                Ok(match crate::loam::image_control::control::attach(&id) {
                    Ok(image) => ok(image_value(image)),
                    Err(error) => err(format!("{error:?}")),
                })
            }
            ("loam:image-control/control", "status") => {
                let id = args
                    .first()
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                Ok(match crate::loam::image_control::control::status(&id) {
                    Ok(image) => ok(image_value(image)),
                    Err(error) => err(format!("{error:?}")),
                })
            }
            ("loam:image-control/control", "capabilities") => {
                let id = args
                    .first()
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                Ok(
                    match crate::loam::image_control::control::capabilities(&id) {
                        Ok(items) => ok(Value::List(
                            items.into_iter().map(capability_value).collect(),
                        )),
                        Err(error) => err(format!("{error:?}")),
                    },
                )
            }
            ("loam:image-control/control", "eval") => {
                let id = args
                    .first()
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                let source = args
                    .get(1)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                Ok(
                    match crate::loam::image_control::control::eval(&id, &source) {
                        Ok(value) => ok(Value::String(value)),
                        Err(error) => err(format!("{error:?}")),
                    },
                )
            }
            ("loam:image-control/control", "invoke") => {
                let id = args
                    .first()
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                let function = args
                    .get(1)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                let arguments = args
                    .get(2)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                Ok(
                    match crate::loam::image_control::control::invoke(&id, &function, &arguments) {
                        Ok(value) => ok(Value::String(value)),
                        Err(error) => err(format!("{error:?}")),
                    },
                )
            }
            ("loam:image-control/control", "attach-handle") => {
                let id = args
                    .first()
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                Ok(
                    match crate::loam::image_control::control::attach_handle(&id) {
                        Ok(attachment) => ok(attachment_value(attachment)),
                        Err(error) => err(format!("{error:?}")),
                    },
                )
            }
            ("loam:image-control/control", "detach") => {
                let handle = args
                    .first()
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                Ok(match crate::loam::image_control::control::detach(&handle) {
                    Ok(()) => ok(Value::Bool(true)),
                    Err(error) => err(format!("{error:?}")),
                })
            }
            ("loam:image-control/control", "status-handle") => {
                let handle = args
                    .first()
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                Ok(
                    match crate::loam::image_control::control::status_handle(&handle) {
                        Ok(image) => ok(image_value(image)),
                        Err(error) => err(format!("{error:?}")),
                    },
                )
            }
            ("loam:image-control/control", "capabilities-handle") => {
                let handle = args
                    .first()
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                Ok(
                    match crate::loam::image_control::control::capabilities_handle(&handle) {
                        Ok(items) => ok(Value::List(
                            items.into_iter().map(capability_value).collect(),
                        )),
                        Err(error) => err(format!("{error:?}")),
                    },
                )
            }
            ("loam:image-control/control", "eval-handle") => {
                let handle = args
                    .first()
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                let source = args
                    .get(1)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                Ok(
                    match crate::loam::image_control::control::eval_handle(&handle, &source) {
                        Ok(value) => ok(Value::String(value)),
                        Err(error) => err(format!("{error:?}")),
                    },
                )
            }
            ("loam:image-control/control", "stop") => {
                let id = args
                    .first()
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                Ok(match crate::loam::image_control::control::stop(&id) {
                    Ok(()) => ok(Value::Bool(true)),
                    Err(error) => err(format!("{error:?}")),
                })
            }
            ("wasi:io/poll", "poll") => {
                let Some(handles) = args.first().and_then(Value::as_list) else {
                    return Ok(err("poll needs a list of pollables"));
                };
                let mut refs = Vec::with_capacity(handles.len());
                for handle in handles {
                    let Some(handle) = handle.as_f64() else {
                        return Ok(err("poll handles must be integers"));
                    };
                    let Some(pollable) = self.pollables.get(handle as usize - 1) else {
                        return Ok(err("unknown pollable handle"));
                    };
                    refs.push(pollable);
                }
                Ok(Value::List(
                    wasip2::io::poll::poll(&refs)
                        .into_iter()
                        .map(|index| Value::Int(i64::from(index)))
                        .collect(),
                ))
            }
            ("wasi:filesystem", "list") => {
                let path = args.first().and_then(Value::as_str).unwrap_or_default();
                let dir = std::path::Path::new(path);
                let entries = match std::fs::read_dir(dir) {
                    Ok(entries) => entries,
                    Err(error) => return Ok(err(format!("list {path}: {error}"))),
                };
                let mut values = Vec::new();
                for entry in entries.flatten() {
                    let path = entry.path();
                    let name = entry.file_name().to_string_lossy().into_owned();
                    let is_dir = entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false);
                    values.push(Value::List(vec![
                        Value::List(vec![Value::Keyword("name".into()), Value::String(name)]),
                        Value::List(vec![
                            Value::Keyword("path".into()),
                            Value::String(path.to_string_lossy().into_owned()),
                        ]),
                        Value::List(vec![Value::Keyword("dir".into()), Value::Bool(is_dir)]),
                    ]));
                }
                Ok(ok(Value::List(values)))
            }
            ("wasi:filesystem", "mkdir") => {
                let path = args.first().and_then(Value::as_str).unwrap_or_default();
                Ok(match std::fs::create_dir(path) {
                    Ok(()) => ok(Value::Bool(true)),
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                        ok(Value::Bool(false))
                    }
                    Err(error) => err(format!("mkdir {path}: {error}")),
                })
            }
            ("wasi:filesystem", "read") => {
                let path = args.first().and_then(Value::as_str).unwrap_or_default();
                Ok(match std::fs::read(path) {
                    Ok(data) => ok(Value::String(String::from_utf8_lossy(&data).into_owned())),
                    Err(error) => err(format!("read {path}: {error}")),
                })
            }
            ("wasi:filesystem", "write") => {
                let path = args.first().and_then(Value::as_str).unwrap_or_default();
                let Some(contents) = args.get(1) else {
                    return Ok(err("write needs bytes"));
                };
                let data = bytes(contents)?;
                Ok(match std::fs::write(path, data) {
                    Ok(()) => ok(Value::Bool(true)),
                    Err(error) => err(format!("write {path}: {error}")),
                })
            }
            ("wasi:io/streams", "output-stream.blocking-flush") => {
                let handle = args.first().and_then(Value::as_f64).unwrap_or(0.0);
                let result = match handle {
                    2.0 => self.stdout().blocking_flush(),
                    3.0 => self.stderr().blocking_flush(),
                    _ => return Ok(err("unknown output stream")),
                };
                Ok(match result {
                    Ok(()) => ok(Value::Bool(true)),
                    Err(error) => stream_error(error),
                })
            }
            _ => Err(format!("no runner binding for {interface}/{function}")),
        }
    }
}

use std::time::Instant;
use wasi::http::types::{
    Fields, IncomingBody, IncomingRequest, OutgoingBody, OutgoingResponse, ResponseOutparam,
};

struct Component;

export!(Component);

struct ServiceConfig {
    prelude: String,
    files: Vec<String>,
    entry: String,
}

fn config() -> Result<ServiceConfig, String> {
    let text = std::fs::read_to_string("/work/service.conf")
        .map_err(|error| format!("read /work/service.conf: {error}"))?;
    let mut prelude = String::new();
    let mut files = Vec::new();
    let mut entry = "mcp/handle".to_string();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key.trim() {
            "prelude" => prelude = value.trim().to_string(),
            "file" => files.push(value.trim().to_string()),
            "entry" => entry = value.trim().to_string(),
            _ => {}
        }
    }
    if prelude.is_empty() {
        return Err("service.conf has no prelude".into());
    }
    if files.is_empty() {
        return Err("service.conf has no files".into());
    }
    Ok(ServiceConfig {
        prelude,
        files,
        entry,
    })
}

fn work_path(path: &str) -> String {
    if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/work/{path}")
    }
}

fn invoke(request: String) -> Result<String, String> {
    let config = config()?;
    let mut runtime = Runtime::new(Box::new(WasmHost::new()));
    runtime
        .load_file(std::path::Path::new(&work_path(&config.prelude)))
        .map_err(|error| format!("load {}: {error}", config.prelude))?;
    for file in &config.files {
        runtime
            .load_file(std::path::Path::new(&work_path(file)))
            .map_err(|error| format!("load {file}: {error}"))?;
    }
    let value = runtime
        .call(&config.entry, &[Value::String(request)])
        .map_err(|error| format!("{error}"))?;
    match value {
        Value::String(text) => Ok(text),
        other => Ok(other.to_string()),
    }
}

fn read_body(request: &IncomingRequest) -> String {
    let Ok(body) = request.consume() else {
        return String::new();
    };
    let Ok(stream) = body.stream() else {
        return String::new();
    };
    let mut bytes = Vec::new();
    loop {
        match stream.blocking_read(8192) {
            Ok(chunk) if chunk.is_empty() => break,
            Ok(chunk) => {
                bytes.extend_from_slice(&chunk);
                if bytes.len() > 1024 * 1024 {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    drop(stream);
    let _ = IncomingBody::finish(body);
    String::from_utf8_lossy(&bytes).into_owned()
}

fn answer(response_out: ResponseOutparam, status: u16, body_bytes: &[u8]) {
    let fields = Fields::new();
    // MCP clients require a JSON content type. The Soil service response body is
    // always the JSON string returned by `mcp/handle` (or a JSON error).
    if fields
        .set("content-type", &[b"application/json".to_vec()])
        .is_err()
    {
        return;
    }
    let response = OutgoingResponse::new(fields);
    if response.set_status_code(status).is_err() {
        return;
    }
    let Ok(body) = response.body() else {
        return;
    };
    ResponseOutparam::set(response_out, Ok(response));
    let Ok(stream) = body.write() else {
        return;
    };
    for chunk in body_bytes.chunks(4096) {
        if stream.blocking_write_and_flush(chunk).is_err() {
            break;
        }
    }
    drop(stream);
    let _ = OutgoingBody::finish(body, None);
}

impl exports::wasi::http::incoming_handler::Guest for Component {
    fn handle(request: IncomingRequest, response_out: ResponseOutparam) {
        let started = Instant::now();
        let input = read_body(&request);
        match invoke(input) {
            Ok(output) => answer(response_out, 200, output.as_bytes()),
            Err(error) => {
                eprintln!("soil-service: {error} ({:?})", started.elapsed());
                answer(response_out, 500, error.as_bytes());
            }
        }
    }
}
