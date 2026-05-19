use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

#[derive(Default)]
pub(crate) struct WaitCallbackState {
    ready: bool,
    waker: Option<Waker>,
}

impl WaitCallbackState {
    pub fn wake(&mut self) {
        self.ready = true;
        if let Some(waker) = self.waker.take() {
            waker.wake()
        }
    }
}

/// Internal future implementation used by [`process`](crate#process-attribute-macro) macro.
#[derive(Default)]
pub struct WaitFuture {
    state: Arc<Mutex<WaitCallbackState>>,
}

impl WaitFuture {
    pub(crate) fn state(&self) -> &Arc<Mutex<WaitCallbackState>> {
        &self.state
    }
}

impl Future for WaitFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut state = self
            .state
            .lock()
            .expect("Failed to retrieve WaitCallbackState when polling WaitFuture");

        if state.ready {
            Poll::Ready(())
        } else {
            state.waker = Some(Waker::clone(cx.waker()));
            Poll::Pending
        }
    }
}
