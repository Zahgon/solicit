
use http::{HttpResult, HttpError};
use http::connection::{DataChunk, EndStream};
use http::session::{SessionState, StreamDataChunk, StreamDataError, Stream};

pub trait DataPrioritizer {
    
    fn get_next_chunk(&mut self) -> HttpResult<Option<DataChunk>>;
}

pub struct SimplePrioritizer<'a, 'b, State>
    where State: SessionState + 'a
{
    
    state: &'a mut State,
    
    buf: &'b mut [u8],
}

impl<'a, 'b, State> SimplePrioritizer<'a, 'b, State>
    where State: SessionState + 'a
{
    
    pub fn new(state: &'a mut State, buf: &'b mut [u8]) -> SimplePrioritizer<'a, 'b, State> { panic!("STUB: not implemented") }
}

impl<'a, 'b, State> DataPrioritizer for SimplePrioritizer<'a, 'b, State>
    where State: SessionState + 'a
{
    fn get_next_chunk(&mut self) -> HttpResult<Option<DataChunk>> { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::{DataPrioritizer, SimplePrioritizer};
    use http::session::{DefaultSessionState, SessionState};
    use http::session::Client as ClientMarker;

    use http::tests::common::TestStream;

    #[test]
    fn test_simple_prioritizer() {
        fn prepare_state() -> DefaultSessionState<ClientMarker, TestStream> {
            DefaultSessionState::<ClientMarker, _>::new()
        }

        {
            
            let mut buf = [0; 5];
            let mut state = prepare_state();
            let mut prioritizer = SimplePrioritizer::new(&mut state, &mut buf);

            let chunk = prioritizer.get_next_chunk().unwrap();

            assert!(chunk.is_none());
        }
        {
            
            let mut buf = [0; 5];
            let mut state = prepare_state();
            let mut stream = TestStream::new();
            stream.set_outgoing(vec![1, 2, 3]);
            state.insert_outgoing(stream);
            let mut prioritizer = SimplePrioritizer::new(&mut state, &mut buf);

            {
                let chunk = prioritizer.get_next_chunk().unwrap().unwrap();
                assert_eq!(chunk.data, vec![1, 2, 3]);
            }

            assert!(prioritizer.get_next_chunk().unwrap().is_none());
        }
        {
            
            let mut buf = [0; 2];
            let mut state = prepare_state();
            let mut stream = TestStream::new();
            stream.set_outgoing(vec![1, 2, 3]);
            state.insert_outgoing(stream);
            let mut prioritizer = SimplePrioritizer::new(&mut state, &mut buf);

            {
                let chunk = prioritizer.get_next_chunk().unwrap().unwrap();
                assert_eq!(chunk.data, vec![1, 2]);
            }
            {
                let chunk = prioritizer.get_next_chunk().unwrap().unwrap();
                assert_eq!(chunk.data, vec![3]);
            }

            assert!(prioritizer.get_next_chunk().unwrap().is_none());
        }
        {
            
            let mut buf = [0; 10];
            let mut state = prepare_state();
            for _ in 0..3 {
                let mut stream = TestStream::new();
                stream.set_outgoing(vec![1, 2, 3]);
                state.insert_outgoing(stream);
            }

            for _ in 0..3 {
                {
                    let mut prioritizer = SimplePrioritizer::new(&mut state, &mut buf);
                    let chunk = prioritizer.get_next_chunk().unwrap().unwrap();
                    assert_eq!(chunk.data, vec![1, 2, 3]);
                }
                
                for b in buf.iter_mut() {
                    *b = 0;
                }
            }

            let mut prioritizer = SimplePrioritizer::new(&mut state, &mut buf);
            assert!(prioritizer.get_next_chunk().unwrap().is_none());
        }
    }
}
