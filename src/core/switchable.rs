use std::cell::RefCell;
use std::rc::Rc;

pub trait Switchable {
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
