use std::cell::Ref;

use super::SignalSubscribers;

pub trait ReadableSignal<T> {
    fn current_ref(&self) -> Ref<'_, T>;

    fn current(&self) -> T;

    fn next_ref(&self) -> Ref<'_, T>;

    fn next(&self) -> T;

    fn changed(&self) -> bool;

    fn get(&self) -> T;

    #[allow(dead_code)]
    fn subscribers<'a>(&'a self) -> &'a SignalSubscribers
    where
        T: 'a;
}

pub trait WritableSignal<T> {
    fn assign(&self, next: &T);
}


pub trait ReadableSignalsIterable<'a, T: 'a,S: ReadableSignal<T> + 'a>: IntoIterator<Item=&'a S> + Sized {
    fn subscribers(self) -> impl Iterator<Item=&'a SignalSubscribers> {
        self.into_iter().map(|s| s.subscribers())
    }
}

impl<'a, T: 'a,S: ReadableSignal<T> + 'a, II: IntoIterator<Item=&'a S> + Sized> ReadableSignalsIterable<'a, T,S> for II {}