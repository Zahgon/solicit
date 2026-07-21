
use http::{Response, StaticResponse, HttpResult, HttpError, HttpScheme, StreamId, Header};
use http::transport::{TransportStream, TransportReceiveFrame};
use http::connection::{HttpConnection, EndStream, SendStatus};
use http::session::{DefaultSessionState, SessionState, Stream, DefaultStream};
use http::session::Server as ServerMarker;
use http::server::{ServerConnection, StreamFactory};

pub struct ServerRequest<'a, 'n, 'v>
    where 'n: 'a,
          'v: 'a
{
    pub stream_id: StreamId,
    pub headers: &'a [Header<'n, 'v>],
    pub body: &'a [u8],
}

struct SimpleFactory;
impl StreamFactory for SimpleFactory {
    type Stream = DefaultStream;
    fn create(&mut self, id: StreamId) -> DefaultStream { panic!("STUB: not implemented") }
}

pub struct SimpleServer<TS, H>
    where TS: TransportStream,
          H: FnMut(ServerRequest) -> Response<'static, 'static>
{
    conn: ServerConnection<SimpleFactory>,
    receiver: TS,
    sender: TS,
    handler: H,
}

impl<TS, H> SimpleServer<TS, H>
    where TS: TransportStream,
          H: FnMut(ServerRequest) -> Response<'static, 'static>
{
    
    pub fn new(mut stream: TS, handler: H) -> HttpResult<SimpleServer<TS, H>> { panic!("STUB: not implemented") }

    pub fn handle_next(&mut self) -> HttpResult<()> { panic!("STUB: not implemented") }

    fn handle_requests(&mut self) -> HttpResult<Vec<StaticResponse>> { panic!("STUB: not implemented") }

    fn prepare_responses(&mut self, responses: Vec<Response>) -> HttpResult<()> { panic!("STUB: not implemented") }

    #[inline]
    fn flush_streams(&mut self) -> HttpResult<()> { panic!("STUB: not implemented") }

    #[inline]
    fn reap_streams(&mut self) -> HttpResult<()> { panic!("STUB: not implemented") }
}
