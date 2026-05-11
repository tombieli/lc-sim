use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

#[derive(Default)]
pub(crate) struct YieldFuture {
    ready: bool,
}

impl YieldFuture {
    pub fn yield_now() -> impl Future<Output = ()> {
        YieldFuture::default()
    }
}

impl Future for YieldFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.ready {
            Poll::Ready(())
        } else {
            cx.waker().wake_by_ref();
            self.get_mut().ready = true;
            Poll::Pending
        }
    }
}
