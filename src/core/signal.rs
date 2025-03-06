use crate::core::{Switchable, WaitCallbackState, WaitFuture};
use std::cell::{Ref, RefCell};
use std::collections::VecDeque;
use std::future::Future;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub struct SignalSubscribers(RefCell<VecDeque<Arc<Mutex<WaitCallbackState>>>>);

impl SignalSubscribers {
    fn add(&self, state: Arc<Mutex<WaitCallbackState>>) {
        self.0.borrow_mut().push_back(state);
    }

    pub fn wait_for_event_on_any(
        signal_subscribers: &[&SignalSubscribers],
    ) -> impl Future<Output = ()> + use<> {
        let future = WaitFuture::default();
        for s in signal_subscribers {
            s.add(future.state().clone());
        }

        future
    }
}

#[macro_export]
macro_rules! wait_for_event_on_any {
    ($( $sig: expr ),+ ) => {
        $crate::core::SignalSubscribers::wait_for_event_on_any(&[$( $sig.subscribers() ),+])
    };
}

#[derive(Default)]
struct SignalState<T>
where
    T: Clone + PartialEq,
{
    current: RefCell<T>,
    next: RefCell<T>,
    changed: RefCell<bool>,
    subscribers: SignalSubscribers,
}

impl<T> SignalState<T>
where
    T: Clone + PartialEq,
{
    fn new(value: &T, changed: bool) -> Self {
        Self {
            current: RefCell::new(value.clone()),
            next: RefCell::new(value.clone()),
            changed: RefCell::new(changed),
            subscribers: Default::default(),
        }
    }

    fn new_from_current_and_next(current: T, next: T, changed: bool) -> Self {
        Self {
            current: RefCell::new(current),
            next: RefCell::new(next),
            changed: RefCell::new(changed),
            subscribers: Default::default(),
        }
    }

    fn current_ref(&self) -> Ref<'_, T> {
        self.current.borrow()
    }

    fn current(&self) -> T {
        self.current_ref().clone()
    }

    fn next_ref(&self) -> Ref<'_, T> {
        self.next.borrow()
    }

    fn next(&self) -> T {
        self.next_ref().clone()
    }

    fn changed(&self) -> bool {
        *self.changed.borrow()
    }

    fn get(&self) -> T {
        self.current()
    }

    fn wait_for_event(&self) -> impl Future<Output = ()> + use<T> {
        let future = WaitFuture::default();

        self.subscribers.add(future.state().clone());

        future
    }

    fn assign(&self, next: &T) {
        self.next.replace(next.clone());
    }

    #[allow(dead_code)]
    fn subscribers(&self) -> &SignalSubscribers {
        &self.subscribers
    }
}

impl<T> Switchable for SignalState<T>
where
    T: Clone + PartialEq,
{
    fn switch(&self) {
        self.changed
            .replace(*self.current_ref() != *self.next_ref());
        self.current.replace(self.next());

        if self.changed() {
            for subs in self.subscribers.0.borrow_mut().drain(..) {
                let mut state = subs
                    .lock()
                    .expect("Failed to retrieve WaitCallbackState when switching signal");

                state.wake();
            }
        }
    }
}

#[derive(Default)]
pub struct Signal<T>
where
    T: Clone + PartialEq,
{
    state: Rc<SignalState<T>>,
}

impl<T> Signal<T>
where
    T: Clone + PartialEq,
{
    pub fn new(value: &T, changed: bool) -> Self {
        Self {
            state: Rc::new(SignalState::new(value, changed)),
        }
    }

    pub fn new_from_current_and_next(current: T, next: T, changed: bool) -> Self {
        Self {
            state: Rc::new(SignalState::new_from_current_and_next(
                current, next, changed,
            )),
        }
    }

    pub fn current_ref(&self) -> Ref<'_, T> {
        self.state.current_ref()
    }

    pub fn current(&self) -> T {
        self.state.current()
    }

    pub fn next_ref(&self) -> Ref<'_, T> {
        self.state.next_ref()
    }

    pub fn next(&self) -> T {
        self.state.next()
    }

    pub fn changed(&self) -> bool {
        self.state.changed()
    }

    pub fn get(&self) -> T {
        self.state.get()
    }

    pub fn wait_for_event(&self) -> impl Future<Output = ()> + use<T> {
        self.state.wait_for_event()
    }

    pub fn assign(&self, next: &T) {
        self.state.assign(next)
    }

    pub fn subscribers(&self) -> &SignalSubscribers {
        &self.state.subscribers
    }

    pub fn as_input(&self) -> InputSignal<T> {
        InputSignal {
            state: self.state.clone(),
        }
    }

    pub fn as_output(&self) -> OutputSignal<T> {
        OutputSignal {
            state: self.state.clone(),
        }
    }
}

impl<T> Switchable for Signal<T>
where
    T: Clone + PartialEq,
{
    fn switch(&self) {
        self.state.switch()
    }
}

pub struct InputSignal<T>
where
    T: Clone + PartialEq,
{
    state: Rc<SignalState<T>>,
}

impl<T> InputSignal<T>
where
    T: Clone + PartialEq,
{
    pub fn current_ref(&self) -> Ref<'_, T> {
        self.state.current_ref()
    }

    pub fn current(&self) -> T {
        self.state.current()
    }

    pub fn next_ref(&self) -> Ref<'_, T> {
        self.state.next_ref()
    }

    pub fn next(&self) -> T {
        self.state.next()
    }

    pub fn changed(&self) -> bool {
        self.state.changed()
    }

    pub fn get(&self) -> T {
        self.state.get()
    }

    pub fn wait_for_event(&self) -> impl Future<Output = ()> + use<T> {
        self.state.wait_for_event()
    }

    #[allow(dead_code)]
    pub fn subscribers(&self) -> &SignalSubscribers {
        &self.state.subscribers
    }
}

impl<'a, T> From<&'a Signal<T>> for InputSignal<T>
where
    T: Clone + PartialEq,
{
    fn from(value: &'a Signal<T>) -> Self {
        value.as_input()
    }
}

pub struct OutputSignal<T>
where
    T: Clone + PartialEq,
{
    state: Rc<SignalState<T>>,
}

impl<T> OutputSignal<T>
where
    T: Clone + PartialEq,
{
    pub fn assign(&self, next: &T) {
        self.state.assign(next)
    }
}

impl<'a, T> From<&'a Signal<T>> for OutputSignal<T>
where
    T: Clone + PartialEq,
{
    fn from(value: &'a Signal<T>) -> Self {
        value.as_output()
    }
}

#[cfg(test)]
mod tests {
    use crate::core::{Signal, Switchable};

    #[async_std::test]
    async fn test_signal_event_subscribing_1() {
        let signal = Signal::new(&false, false);

        let f = signal.wait_for_event();

        signal.assign(&true);
        signal.switch();

        f.await
    }

    // #[async_std::test]
    // async fn test_signal_event_subscribing_2() {
    //     let signal = Arc::new(Mutex::new(Signal::new(&false, false)));
    //
    //     let s2 = signal.clone();
    //
    //     let t1 = async_std::task::spawn(async move {
    //         let s1 = signal;
    //         println!("Waiting for event");
    //         let f = s1.lock().unwrap().wait_for_event();
    //         f.await;
    //         println!("Event occurred")
    //     });
    //
    //     let t2 = async_std::task::spawn(async move {
    //         println!("Assigning new value to signal");
    //         s2.lock().unwrap().assign(&true);
    //
    //         println!("Switching signal");
    //         s2.lock().unwrap().switch();
    //         ()
    //     });
    //
    //     t1.await;
    //     t2.await;
    // }
}
