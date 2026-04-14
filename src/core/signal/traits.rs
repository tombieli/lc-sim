use std::cell::Ref;

use super::SignalSubscribers;

/// Trait for signals, that can be only read. Implemented for [`Signal`](super::Signal) and [`InputSignal`](super::InputSignal).
pub trait ReadableSignal<T> {

    /// Returns current signal state by reference.
    fn current_ref(&self) -> Ref<'_, T>;

    /// Returns current signal state by value.
    fn current(&self) -> T;

    /// Returns upcoming signal state as reference
    fn next_ref(&self) -> Ref<'_, T>;

    /// Returns upcoming signal state
    fn next(&self) -> T;

    /// Returns `true` if signal state changed after [`switch`][crate::core::Switchable::switch], `false` otherwise.
    fn changed(&self) -> bool;

    /// Returns current signal state. See [`current`](Self::current).
    fn get(&self) -> T;

    #[allow(dead_code)]
    /// Returns reference to internal subscribers list. Used to wire simulation with async/await.
    fn subscribers<'a>(&'a self) -> &'a SignalSubscribers
    where
        T: 'a;
}

/// Trait for signals, that can be only written. Implemented for [`Signal`](super::Signal) and [`OutputSignal`](super::OutputSignal).
pub trait WritableSignal<T> {
    fn assign(&self, next: &T);
}

/// Traits for all containers with signals that can be iterated by reference.
pub trait ReadableSignalsIterable<'a, T: 'a,S: ReadableSignal<T> + 'a>: IntoIterator<Item=&'a S> + Sized {
    
    /// Returns iterator with internal subscribers state. See [`ReadableSignal::subscribers`].
    fn subscribers(self) -> impl Iterator<Item=&'a SignalSubscribers> {
        self.into_iter().map(|s| s.subscribers())
    }
}

impl<'a, T: 'a,S: ReadableSignal<T> + 'a, II: IntoIterator<Item=&'a S> + Sized> ReadableSignalsIterable<'a, T,S> for II {}