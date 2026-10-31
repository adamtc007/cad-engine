//! The server's stdio transport (cad-core-035 ruling 2): rmcp's service over a
//! reader that cannot lose a line. rmcp 3.5.1's own `receive` answers a line it
//! cannot take with `-32600` from inside the future its service loop races in a
//! `select!`, so a `receive` dropped while it waits for the write lock takes the
//! line and the reply with it (T5.4b; cad-core-017 F2 read this as slowness).
//! Here a task of its own owns the input, the parsing and that reply, and
//! `receive` only awaits a channel, so dropping it loses nothing.

use std::sync::Arc;

use rmcp::RoleServer;
use rmcp::model::{ErrorData, JsonRpcMessage, NumberOrString, RequestId};
use rmcp::service::{RxJsonRpcMessage, TxJsonRpcMessage};
use rmcp::transport::Transport;
use rmcp::transport::async_rw::{JsonRpcMessageCodec, JsonRpcMessageCodecError};
use serde_json::Value;
use serde_json::error::Category;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::sync::{Mutex, mpsc};
use tokio::task::JoinHandle;
use tokio_util::bytes::BytesMut;
use tokio_util::codec::Decoder;

/// How many messages wait for the service before the reader stops reading.
const WAITING: usize = 64;

type Writer<W> = Arc<Mutex<Option<W>>>;

/// The server's transport over its stdin and stdout.
pub fn stdio_transport() -> impl Transport<RoleServer, Error = std::io::Error> {
    LineTransport::new(tokio::io::stdin(), tokio::io::stdout())
}

/// One JSON-RPC message a line each way.
struct LineTransport<W> {
    messages: mpsc::Receiver<RxJsonRpcMessage<RoleServer>>,
    write: Writer<W>,
    reader: JoinHandle<()>,
}

impl<W: AsyncWrite + Send + Unpin + 'static> LineTransport<W> {
    fn new<R: AsyncRead + Send + Unpin + 'static>(read: R, write: W) -> Self {
        let write = Arc::new(Mutex::new(Some(write)));
        let (to_service, messages) = mpsc::channel(WAITING);
        let reader = tokio::spawn(read_lines(read, write.clone(), to_service));
        Self {
            messages,
            write,
            reader,
        }
    }
}

impl<W: AsyncWrite + Send + Unpin + 'static> Transport<RoleServer> for LineTransport<W> {
    type Error = std::io::Error;

    fn send(
        &mut self,
        item: TxJsonRpcMessage<RoleServer>,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send + 'static {
        let write = self.write.clone();
        async move { write_line(&write, &item).await }
    }

    async fn receive(&mut self) -> Option<RxJsonRpcMessage<RoleServer>> {
        self.messages.recv().await
    }

    async fn close(&mut self) -> Result<(), Self::Error> {
        self.reader.abort();
        drop(self.write.lock().await.take());
        Ok(())
    }
}

/// The reader task: it ends at the end of the input or when the answers can
/// no longer be written, and the service sees the channel close.
async fn read_lines<R: AsyncRead + Unpin, W: AsyncWrite + Unpin>(
    read: R,
    write: Writer<W>,
    to_service: mpsc::Sender<RxJsonRpcMessage<RoleServer>>,
) {
    let mut read = BufReader::new(read);
    let mut line = Vec::new();
    loop {
        line.clear();
        match read.read_until(b'\n', &mut line).await {
            Ok(0) => return,
            Ok(_) => {}
            Err(e) => {
                eprintln!("cad-mcp: reading the input: {e}");
                return;
            }
        }
        match taken(&line) {
            Line::Message(message) => {
                if to_service.send(*message).await.is_err() {
                    return;
                }
            }
            Line::Dropped => {}
            Line::NoMessage(id) => {
                let reply: TxJsonRpcMessage<RoleServer> =
                    JsonRpcMessage::error(ErrorData::invalid_request("Invalid request", None), id);
                if let Err(e) = write_line(&write, &reply).await {
                    eprintln!("cad-mcp: writing an answer: {e}");
                    return;
                }
            }
            Line::End(e) => {
                eprintln!("cad-mcp: reading the input: {e}");
                return;
            }
        }
    }
}

async fn write_line<W: AsyncWrite + Unpin>(
    write: &Writer<W>,
    item: &TxJsonRpcMessage<RoleServer>,
) -> std::io::Result<()> {
    let mut line = serde_json::to_vec(item)?;
    line.push(b'\n');
    let mut write = write.lock().await;
    let Some(write) = write.as_mut() else {
        return Err(std::io::ErrorKind::NotConnected.into());
    };
    write.write_all(&line).await?;
    write.flush().await
}

/// What a line of input is.
enum Line {
    Message(Box<RxJsonRpcMessage<RoleServer>>),
    /// A blank line, a notification rmcp ignores, or not JSON at all: nothing
    /// to correlate an answer to.
    Dropped,
    /// Well-formed JSON that is no message: `-32600`, with the id if it can
    /// be read (JSON-RPC 2.0 section 5: null only where it cannot).
    NoMessage(Option<RequestId>),
    End(JsonRpcMessageCodecError),
}

/// A line taken as rmcp takes it, by rmcp's own decoder.
fn taken(line: &[u8]) -> Line {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    if line.is_empty() {
        return Line::Dropped;
    }
    if id_cannot_be_read(line) {
        return Line::NoMessage(None);
    }
    let mut framed = BytesMut::from(line);
    framed.extend_from_slice(b"\n");
    match JsonRpcMessageCodec::<RxJsonRpcMessage<RoleServer>>::default().decode(&mut framed) {
        Ok(Some(message)) => Line::Message(Box::new(message)),
        Ok(None) => Line::Dropped,
        Err(JsonRpcMessageCodecError::Serde(e)) => match e.classify() {
            Category::Syntax | Category::Eof => Line::Dropped,
            Category::Data | Category::Io => Line::NoMessage(request_id(line)),
        },
        Err(e) => Line::End(e),
    }
}

/// The line as JSON, if it is.
fn json(line: &[u8]) -> Option<Value> {
    let line = line.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(line);
    serde_json::from_slice(line).ok()
}

/// Whether the line's id is one no answer could carry (`1.5`, `true`, an
/// object, an array, a number past rmcp's i64). rmcp's decoder takes such a
/// request as a message with no id, which the service never answers, so it
/// stops here (cad-core-035-R1 ruling 1: every request gets an answer).
fn id_cannot_be_read(line: &[u8]) -> bool {
    json(line)
        .as_ref()
        .and_then(|value| value.get("id"))
        .is_some_and(|id| !id.is_null() && !id.is_string() && id.as_i64().is_none())
}

/// The id of a line that is JSON, if it is one JSON-RPC allows here.
fn request_id(line: &[u8]) -> Option<RequestId> {
    let value = json(line)?;
    let id = value.get("id")?;
    id.as_i64()
        .map(NumberOrString::Number)
        .or_else(|| id.as_str().map(|s| NumberOrString::String(Arc::from(s))))
}

#[cfg(test)]
mod tests {
    use super::LineTransport;
    use std::future::ready;
    use std::pin::Pin;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::task::{Context, Poll, Waker};
    use std::time::{Duration, Instant};

    use rmcp::RoleServer;
    use rmcp::model::{ErrorData, JsonRpcMessage, NumberOrString};
    use rmcp::transport::Transport;
    use rmcp::transport::async_rw::AsyncRwTransport;
    use serde_json::{Value, json};
    use tokio::io::{AsyncWrite, AsyncWriteExt, DuplexStream, duplex};

    /// A writer that takes nothing until it is opened: a `send` in it holds
    /// the transport's write lock for as long as the test says.
    #[derive(Clone, Default)]
    struct Gate {
        open: Arc<AtomicBool>,
        entered: Arc<AtomicBool>,
        waker: Arc<Mutex<Option<Waker>>>,
        written: Arc<Mutex<Vec<u8>>>,
    }

    impl Gate {
        fn release(&self) {
            self.open.store(true, Ordering::SeqCst);
            if let Some(w) = self.waker.lock().unwrap().take() {
                w.wake();
            }
        }

        fn lines(&self) -> Vec<Value> {
            String::from_utf8(self.written.lock().unwrap().clone())
                .unwrap()
                .lines()
                .map(|l| serde_json::from_str(l).unwrap())
                .collect()
        }
    }

    impl AsyncWrite for Gate {
        fn poll_write(
            self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buf: &[u8],
        ) -> Poll<std::io::Result<usize>> {
            if !self.open.load(Ordering::SeqCst) {
                *self.waker.lock().unwrap() = Some(cx.waker().clone());
                self.entered.store(true, Ordering::SeqCst);
                return Poll::Pending;
            }
            self.written.lock().unwrap().extend_from_slice(buf);
            Poll::Ready(Ok(buf.len()))
        }

        fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
            Poll::Ready(Ok(()))
        }

        fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
            Poll::Ready(Ok(()))
        }
    }

    /// Well-formed JSON that is no message, with an id that can be read.
    const NO_MESSAGE: &[u8] = b"{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":42}\n";

    /// The failing interleaving, in order: an answer in the writer holds the
    /// lock; a line that is no message arrives; `receive` is polled once and
    /// dropped, as the service loop's `select!` drops it; the lock is freed.
    /// What was written, once the reply to id 7 is there or `patience` is out.
    async fn the_interleaving<T: Transport<RoleServer>>(
        mut transport: T,
        mut peer: DuplexStream,
        gate: Gate,
        patience: Duration,
    ) -> Vec<Value> {
        let holding = tokio::spawn(transport.send(JsonRpcMessage::error(
            ErrorData::internal_error("the previous answer", None),
            Some(NumberOrString::Number(1)),
        )));
        while !gate.entered.load(Ordering::SeqCst) {
            tokio::task::yield_now().await;
        }
        peer.write_all(NO_MESSAGE).await.unwrap();
        tokio::select! {
            biased;
            m = transport.receive() => panic!("no message to receive: {m:?}"),
            () = ready(()) => {}
        }
        gate.release();
        holding.await.unwrap().unwrap();
        let from = Instant::now();
        while from.elapsed() < patience && !gate.lines().iter().any(|v| v["id"] == json!(7)) {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        gate.lines()
    }

    fn pair() -> (DuplexStream, DuplexStream, Gate) {
        let (peer, ours) = duplex(1024);
        (peer, ours, Gate::default())
    }

    /// Why this file exists, pinned: when an rmcp bump turns this red, the
    /// pin's reason has gone, and whether to keep the transport is a ruling.
    #[tokio::test]
    async fn rmcps_transport_loses_the_reply_when_receive_is_dropped() {
        let (peer, read, gate) = pair();
        let t = AsyncRwTransport::<RoleServer, _, _>::new_server(read, gate.clone());
        let lines = the_interleaving(t, peer, gate, Duration::from_millis(200)).await;
        assert_eq!(lines.len(), 1, "only the previous answer: {lines:?}");
        assert_eq!(lines[0]["id"], json!(1));
    }

    #[tokio::test]
    async fn the_reply_arrives_with_its_id_when_receive_is_dropped() {
        let (peer, read, gate) = pair();
        let t = LineTransport::new(read, gate.clone());
        let lines = the_interleaving(t, peer, gate, Duration::from_secs(10)).await;
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert_eq!(lines[1]["id"], json!(7));
        assert_eq!(lines[1]["error"]["code"], json!(-32600));
    }

    /// Lines in, then the end of the input: what the service received and
    /// what was answered without it.
    async fn fed(input: &[u8]) -> (Vec<Value>, Vec<Value>) {
        let (mut peer, read, gate) = pair();
        gate.release();
        let mut t = LineTransport::new(read, gate.clone());
        peer.write_all(input).await.unwrap();
        drop(peer);
        let mut received = Vec::new();
        while let Some(m) = t.receive().await {
            received.push(serde_json::to_value(&m).unwrap());
        }
        (received, gate.lines())
    }

    #[tokio::test]
    async fn a_line_that_is_no_message_is_answered_with_the_id_it_carries() {
        let (received, answered) = fed(concat!(
            "{\"jsonrpc\":\"2.0\",\"id\":\"a\",\"method\":42}\r\n",
            "\u{feff}{\"jsonrpc\":\"2.0\",\"id\":8,\"method\":42}\n",
            "{\"jsonrpc\":\"2.0\",\"method\":42}\n",
            "[1,2,3]\n",
        )
        .as_bytes())
        .await;
        assert!(received.is_empty(), "{received:?}");
        let ids: Vec<_> = answered.iter().map(|v| v["id"].clone()).collect();
        assert_eq!(ids, [json!("a"), json!(8), Value::Null, Value::Null]);
        assert!(answered.iter().all(|v| v["error"]["code"] == json!(-32600)));
    }

    #[tokio::test]
    async fn a_request_whose_id_cannot_be_read_is_answered_with_a_null_id() {
        for id in ["1.5", "true", "{}", "[1]", "9223372036854775808"] {
            let line = format!("{{\"jsonrpc\":\"2.0\",\"id\":{id},\"method\":\"tools/list\"}}\n");
            let (received, answered) = fed(line.as_bytes()).await;
            assert!(
                received.is_empty(),
                "id {id} reached the service: {received:?}"
            );
            assert_eq!(answered.len(), 1, "id {id}: {answered:?}");
            assert_eq!(answered[0]["id"], Value::Null, "id {id}");
            assert_eq!(answered[0]["error"]["code"], json!(-32600), "id {id}");
        }
    }

    #[tokio::test]
    async fn what_rmcp_drops_is_dropped_and_a_message_is_delivered_in_order() {
        let (received, answered) = fed(concat!(
            "\n",
            "   \t \n",
            "not json\n",
            "{\n",
            "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\"}\n",
            "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\"}",
        )
        .as_bytes())
        .await;
        assert!(answered.is_empty(), "{answered:?}");
        let ids: Vec<_> = received.iter().map(|v| v["id"].clone()).collect();
        assert_eq!(ids, [json!(1), json!(2)], "the last has no newline");
    }
}
