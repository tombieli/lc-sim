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
