use crate::core::Switchable;
use std::cell::Ref;
use std::future::Future;
use std::rc::Rc;

mod signal_state;
use signal_state::SignalState;
pub use signal_state::SignalSubscribers;

mod traits;
mod signal_data;

pub use traits::*;
pub use signal_data::*;

#[macro_export]
macro_rules! wait_for_event_on_any {
    ($( $sig: expr ),+ ) => {
        $crate::core::SignalSubscribers::wait_for_event_on_any(&[$( $crate::core::ReadableSignal::subscribers(& $sig) ),+])
    };
}

mod private {
    use super::signal_data::SignalData;
    use super::signal_state::SignalState;

    // #[derive(Default, Clone, Copy, PartialEq)]
    pub(super) struct ReadMode;
    // #[derive(Default, Clone, Copy, PartialEq)]
    pub(super) struct WriteMode;

    pub(super) trait SignalStateBound<T: SignalData, M> {
        fn signal_state(&self) -> &SignalState<T>;
    }
}

impl<T, S> ReadableSignal<T> for S
where
    T: SignalData,
    S: private::SignalStateBound<T, private::ReadMode>,
{
    fn current_ref(&self) -> Ref<'_, T> {
        self.signal_state().current_ref()
    }

    fn current(&self) -> T {
        self.signal_state().current()
    }

    fn next_ref(&self) -> Ref<'_, T> {
        self.signal_state().next_ref()
    }

    fn next(&self) -> T {
        self.signal_state().next()
    }

    fn changed(&self) -> bool {
        self.signal_state().changed()
    }

    fn get(&self) -> T {
        self.signal_state().get()
    }

    fn subscribers<'a>(&'a self) -> &'a SignalSubscribers
    where
        T: 'a,
    {
        &self.signal_state().subscribers
    }
}

impl<T, S> WritableSignal<T> for S
where
    T: SignalData,
    S: private::SignalStateBound<T, private::WriteMode>,
{
    fn assign(&self, next: &T) {
        self.signal_state().assign(next)
    }
}

#[derive(Default)]
pub struct Signal<T>
where
    T: SignalData,
{
    state: Rc<SignalState<T>>,
}

impl<T> Signal<T>
where
    T: SignalData,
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

    pub fn wait_for_event(&self) -> impl Future<Output = ()> + use<T> {
        self.state.wait_for_event()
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
    T: SignalData,
{
    fn switch(&self) {
        self.state.switch();
    }
}

impl<T: SignalData> private::SignalStateBound<T, private::ReadMode> for Signal<T> {
    fn signal_state(&self) -> &SignalState<T> {
        &self.state
    }
}

impl<T: SignalData> private::SignalStateBound<T, private::WriteMode> for Signal<T> {
    fn signal_state(&self) -> &SignalState<T> {
        &self.state
    }
}

#[derive(Clone)]
pub struct InputSignal<T>
where
    T: SignalData,
{
    state: Rc<SignalState<T>>,
}

impl<T> InputSignal<T>
where
    T: SignalData,
{
    pub fn wait_for_event(&self) -> impl Future<Output = ()> + use<T> {
        self.state.wait_for_event()
    }
}

impl<T: SignalData> private::SignalStateBound<T, private::ReadMode> for InputSignal<T> {
    fn signal_state(&self) -> &SignalState<T> {
        &self.state
    }
}

impl<'a, T> From<&'a Signal<T>> for InputSignal<T>
where
    T: SignalData,
{
    fn from(value: &'a Signal<T>) -> Self {
        value.as_input()
    }
}

impl<'a, T> From<&'a InputSignal<T>> for InputSignal<T>
where
    T: SignalData,
{
    fn from(value: &'a InputSignal<T>) -> Self {
        value.clone()
    }
}

#[derive(Clone)]
pub struct OutputSignal<T>
where
    T: SignalData,
{
    state: Rc<SignalState<T>>,
}

impl<T: SignalData> private::SignalStateBound<T, private::WriteMode> for OutputSignal<T> {
    fn signal_state(&self) -> &SignalState<T> {
        &self.state
    }
}

impl<'a, T> From<&'a Signal<T>> for OutputSignal<T>
where
    T: SignalData,
{
    fn from(value: &'a Signal<T>) -> Self {
        value.as_output()
    }
}

impl<'a, T> From<&'a OutputSignal<T>> for OutputSignal<T>
where
    T: SignalData,
{
    fn from(value: &'a OutputSignal<T>) -> Self {
        value.clone()
    }
}

pub trait ClockExtensions {
    fn rising_edge(&self) -> bool;
    fn falling_edge(&self) -> bool;
}

impl<S: ReadableSignal<bool>> ClockExtensions for S {
    fn rising_edge(&self) -> bool {
        self.changed() && self.get()
    }

    fn falling_edge(&self) -> bool {
        self.changed() && !self.get()
    }
}

#[cfg(test)]
mod tests {
    use crate::core::{Signal, Switchable, WritableSignal};

    #[async_std::test]
    async fn test_signal_event_subscribing_1() {
        let signal = Signal::new(&false, false);

        let f = signal.wait_for_event();

        signal.assign(&true);
        signal.switch();

        f.await
    }
}
