
use std::collections::HashMap;

use std::fmt;
use std::io;
use std::sync::mpsc::{Sender, Receiver};
use std::sync::mpsc;
use std::thread;

use http::{StreamId, HttpError, Response, StaticResponse, Header, HttpResult, StaticHeader};
use http::frame::{RawFrame, FrameIR};
use http::transport::TransportStream;
use http::connection::{SendFrame, ReceiveFrame, HttpFrame, HttpConnection};
use http::session::{SessionState, DefaultSessionState, DefaultStream, Stream};
use http::session::Client as ClientMarker;
use http::client::{ClientConnection, HttpConnect, HttpConnectError, ClientStream, RequestStream};

pub fn spawn_named<F, T, S>(name: S, f: F) -> thread::JoinHandle<T>
    where F: FnOnce() -> T,
          F: Send + 'static,
          T: Send + 'static,
          S: Into<String>
{ panic!("STUB: not implemented") }

struct AsyncRequest {
    
    pub method: Vec<u8>,
    
    pub path: Vec<u8>,
    
    pub headers: Vec<StaticHeader>,
    
    pub body: Option<Vec<u8>>,
    
    tx: Sender<StaticResponse>,
}

struct ChannelFrameSender<S>
    where S: SendFrame
{
    
    rx: Receiver<Vec<u8>>,
    
    inner: S,
}

impl<S> ChannelFrameSender<S>
    where S: SendFrame
{
    
    fn new(inner: S) -> (ChannelFrameSender<S>, ChannelFrameSenderHandle) { panic!("STUB: not implemented") }

    fn send_next(&mut self) -> HttpResult<()> { panic!("STUB: not implemented") }
}

struct ChannelFrameSenderHandle {
    
    tx: Sender<Vec<u8>>,
}

impl SendFrame for ChannelFrameSenderHandle {
    fn send_frame<F: FrameIR>(&mut self, frame: F) -> HttpResult<()> { panic!("STUB: not implemented") }
}

struct ChannelFrameReceiver<TS>
    where TS: TransportStream
{
    
    tx: Sender<RawFrame<'static>>,
    
    inner: TS,
}

use http::frame::unpack_header;
impl<TS> ChannelFrameReceiver<TS>
    where TS: TransportStream
{
    
    fn new(inner: TS) -> (ChannelFrameReceiver<TS>, ChannelFrameReceiverHandle) { panic!("STUB: not implemented") }

    fn read_next(&mut self) -> HttpResult<()> { panic!("STUB: not implemented") }
}

struct ChannelFrameReceiverHandle {
    
    rx: Receiver<RawFrame<'static>>,
    raw: Option<RawFrame<'static>>,
}

impl ReceiveFrame for ChannelFrameReceiverHandle {
    fn recv_frame(&mut self) -> HttpResult<HttpFrame> { panic!("STUB: not implemented") }
}

enum ClientServiceErr {
    
    Done,
    
    Http(HttpError),
}

impl From<HttpError> for ClientServiceErr {
    fn from(err: HttpError) -> ClientServiceErr { panic!("STUB: not implemented") }
}

enum WorkItem {
    
    Request(AsyncRequest),
    
    HandleFrame,
    
    SendData,
    
    NewClient,
    
    ClientLeft,
    
    SendPing,
}

struct ClientService {
    
    outstanding_reqs: u32,
    
    limit: u32,
    
    conn: ClientConnection,
    
    recv_handle: ChannelFrameReceiverHandle,
    
    send_handle: ChannelFrameSenderHandle,
    
    chans: HashMap<StreamId, Sender<StaticResponse>>,
    
    work_queue: Receiver<WorkItem>,
    
    request_queue: Vec<AsyncRequest>,
    
    client_count: i32,
    
    host: Vec<u8>,
    
    initialized: bool,
}

struct Service<S>(ClientService, Sender<WorkItem>, ChannelFrameReceiver<S>, ChannelFrameSender<S>)
    where S: TransportStream;

impl ClientService {
    
    pub fn new<S>(client_stream: ClientStream<S>) -> Service<S>
        where S: TransportStream
    { panic!("STUB: not implemented") }

    pub fn run_once(&mut self) -> Result<(), ClientServiceErr> { panic!("STUB: not implemented") }

    fn on_new_client(&mut self) { panic!("STUB: not implemented") }

    fn handle_frame(&mut self) -> Result<(), ClientServiceErr> { panic!("STUB: not implemented") }

    fn send_request(&mut self, async_req: AsyncRequest) { panic!("STUB: not implemented") }

    fn create_request(&self,
                      async_req: AsyncRequest)
                      -> (RequestStream<'static, 'static, DefaultStream>,
                          Sender<StaticResponse>) { panic!("STUB: not implemented") }

    fn send_response(&mut self, stream: DefaultStream) { panic!("STUB: not implemented") }

    fn handle_closed(&mut self) { panic!("STUB: not implemented") }

    fn queue_next_request(&mut self) { panic!("STUB: not implemented") }

    fn send_ping(&mut self) { panic!("STUB: not implemented") }
}

pub struct Client {
    
    sender: Sender<WorkItem>,
}

impl Clone for Client {
    fn clone(&self) -> Client { panic!("STUB: not implemented") }
}

impl Drop for Client {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

impl Client {
    
    pub fn with_connector<C, S, E>(connector: C) -> Result<Client, ClientConnectError<E>>
        where C: HttpConnect<Stream = S, Err = E>,
              S: TransportStream + Send + 'static,
              E: HttpConnectError + 'static
    { panic!("STUB: not implemented") }

    pub fn request(&self,
                   method: &[u8],
                   path: &[u8],
                   headers: &[StaticHeader],
                   body: Option<Vec<u8>>)
                   -> Option<Receiver<StaticResponse>> { panic!("STUB: not implemented") }

    pub fn get(&self, path: &[u8], headers: &[StaticHeader]) -> Option<Receiver<StaticResponse>> { panic!("STUB: not implemented") }

    pub fn post(&self,
                path: &[u8],
                headers: &[StaticHeader],
                body: Vec<u8>)
                -> Option<Receiver<StaticResponse>> { panic!("STUB: not implemented") }

    pub fn ping(&self) -> Result<(), &'static str> { panic!("STUB: not implemented") }
}

#[derive(Debug)]
pub enum ClientConnectError<E>
    where E: HttpConnectError
{
    
    Io(io::Error),

    HttpConnector(E),
}

impl<E> ::std::error::Error for ClientConnectError<E>
    where E: HttpConnectError,
{
    fn cause(&self) -> Option<&::std::error::Error> { panic!("STUB: not implemented") }

    fn description(&self) -> &str { panic!("STUB: not implemented") }
}

impl<E> fmt::Display for ClientConnectError<E>
    where E: HttpConnectError
{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<E> From<E> for ClientConnectError<E>
    where E: HttpConnectError
{
    fn from(err: E) -> Self { panic!("STUB: not implemented") }
}

impl<E> From<io::Error> for ClientConnectError<E>
    where E: HttpConnectError
{
    fn from(err: io::Error) -> Self { panic!("STUB: not implemented") }
}
