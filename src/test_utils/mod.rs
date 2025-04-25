#[cfg(feature = "introspection")]
mod introspectors;

#[cfg(feature = "introspection")]
pub use introspectors::*;

use crate::core::*;
#[cfg(feature = "introspection")]
use std::cell::RefCell;
#[cfg(feature = "introspection")]
use std::rc::Rc;

#[cfg(feature = "introspection")]
pub fn create_test_simulation<'a, C: Introspectable<'a, PrintIntrospector> + Default>()
-> Simulation<'a, C> {
    Simulation::new_with_introspection(Rc::new(RefCell::new(PrintIntrospector)))
}

#[cfg(not(feature = "introspection"))]
pub fn create_test_simulation<'a, C: Component<'a> + Default>() -> Simulation<'a, C> {
    Simulation::new()
}
