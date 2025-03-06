use crate::core::{box_future, BoxFuture, Signal, Switchable};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

struct Sim<'a> {
    has_to_wake: Arc<AtomicBool>,
    fut: BoxFuture<'a, ()>,
}

struct SimWake {
    has_to_wake: Arc<AtomicBool>,
}

impl Wake for SimWake {
    fn wake(self: Arc<Self>) {
        self.has_to_wake.store(true, Ordering::Relaxed);
    }
}

#[derive(Default)]
struct Comp {
    signal: Signal<bool>,
}

impl Comp {
    async fn proc(comp: Rc<RefCell<Self>>) {
        let fut = comp.borrow().signal.wait_for_event();
        fut.await;
        if comp.borrow().signal.current() {
            println!("Rising")
        } else {
            println!("Falling")
        }
    }
}

#[test]
fn test() {
    let comp = Rc::new(RefCell::new(Comp::default()));

    let mut sim = Sim {
        has_to_wake: Arc::new(AtomicBool::new(false)),
        fut: box_future(Comp::proc(comp.clone())),
    };


    let waker = Waker::from(Arc::new(SimWake { has_to_wake: sim.has_to_wake.clone() }));
    let mut ctx = Context::from_waker(&waker);
    let res = sim.fut.as_mut().poll(&mut ctx);

    assert_eq!(res, Poll::Pending);

    comp.borrow().signal.assign(&true);
    comp.borrow_mut().signal.switch();

    assert!(sim.has_to_wake.load(Ordering::Relaxed));

    let res = sim.fut.as_mut().poll(&mut ctx);

    assert_eq!(res, Poll::Ready(()));
}