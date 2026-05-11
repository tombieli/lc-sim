use std::cell::RefCell;
use std::rc::Rc;

/// Trait which helps to move simulation to the next step.
///
/// It can be implemented by [`Switchable`](crate#switchable-trait-derivation) derive macro.
///
/// See [`switch()`](Self::switch)
pub trait Switchable {

    /// Moves simulation to the next step.
    ///
    /// For [components](super::Component) this function should execute `switch` on all subcomponents
    /// and on [signals](super::Signal) defined in this component.
    ///
    /// For [signals](super::Signal) this function copies [`next`](super::ReadableSignal::next) to
    /// [`current`](super::ReadableSignal::current) and sets [`changed`](super::ReadableSignal::changed) flag
    /// accordingly.
    fn switch(&self);
}

impl<S: Switchable> Switchable for Rc<RefCell<S>> {
    fn switch(&self) {
        self.borrow().switch();
    }
}

impl<S: Switchable> Switchable for [S] {
    fn switch(&self) {
        for s in self {
            s.switch();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::array;

    use crate::core::Signal;

    use super::Switchable;

    #[test]
    fn test() {
        let arr: [Signal<bool>; 3] = array::from_fn(|_| Default::default());
        arr.switch();

        let signals = Vec::from(arr);
        signals.switch();
    }
}
