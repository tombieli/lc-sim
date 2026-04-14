use crate::core::signal::SignalData;
use crate::core::WaitCallbackState;
use crate::core::{Switchable, WaitFuture};
use std::borrow::Borrow;
use std::cell::{Ref, RefCell};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

#[derive(Default)]
/// Internal list with signal subscribers for async/await.
pub struct SignalSubscribers(RefCell<VecDeque<Arc<Mutex<WaitCallbackState>>>>);

impl SignalSubscribers {
    fn add(&self, state: Arc<Mutex<WaitCallbackState>>) {
        self.0.borrow_mut().push_back(state);
    }

    pub fn wait_for_event_on_any<
        'a,
        SSR: Borrow<&'a SignalSubscribers>,
        I: IntoIterator<Item = SSR>,
    >(
        signal_subscribers: I,
    ) -> WaitFuture {
        let future = WaitFuture::default();
        for s in signal_subscribers {
            let s = s.borrow();
            s.add(future.state().clone());
        }

        future
    }
}

#[derive(Default)]
/// State of signal shared between corresponding [`Signal`][super::Signal], [`InputSignal`][super::InputSignal]
/// and  [`OutputSignal`][super::OutputSignal] instances.
pub struct SignalState<T>
where
    T: SignalData,
{
    current: RefCell<T>,
    next: RefCell<T>,
    changed: RefCell<bool>,
    pub(super) subscribers: SignalSubscribers,
}

impl<T> SignalState<T>
where
    T: SignalData,
{
    pub(super) fn new(value: &T, changed: bool) -> Self {
        Self {
            current: RefCell::new(value.clone()),
            next: RefCell::new(value.clone()),
            changed: RefCell::new(changed),
            subscribers: Default::default(),
        }
    }

    pub(super) fn new_from_current_and_next(current: T, next: T, changed: bool) -> Self {
        Self {
            current: RefCell::new(current),
            next: RefCell::new(next),
            changed: RefCell::new(changed),
            subscribers: Default::default(),
        }
    }

    pub(super) fn current_ref(&self) -> Ref<'_, T> {
        self.current.borrow()
    }

    pub(super) fn current(&self) -> T {
        self.current_ref().clone()
    }

    pub(super) fn next_ref(&self) -> Ref<'_, T> {
        self.next.borrow()
    }

    pub(super) fn next(&self) -> T {
        self.next_ref().clone()
    }

    pub(super) fn changed(&self) -> bool {
        *self.changed.borrow()
    }

    pub(super) fn get(&self) -> T {
        self.current()
    }

    pub(super) fn wait_for_event(&self) -> impl Future<Output = ()> + use<T> {
        let future = WaitFuture::default();

        self.subscribers.add(future.state().clone());

        future
    }

    pub(super) fn assign(&self, next: &T) {
        self.next.replace(next.clone());
    }

    #[allow(dead_code)]
    pub(super) fn subscribers(&self) -> &SignalSubscribers {
        &self.subscribers
    }
}

impl<T> Switchable for SignalState<T>
where
    T: SignalData,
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
