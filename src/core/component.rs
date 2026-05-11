use crate::core::{SimulationApi, Switchable};
use std::cell::RefCell;
use std::rc::Rc;

/// Trait for components. It helps to set up simulation.
///
/// See [`register_processes`](Self::register_processes).
pub trait Component<'a>: Switchable {

    /// Function that registers all processes contained in component in simulation.
    ///
    /// Usually is implemented by [`Component`](crate#component-trait-derivation) derive macro.
    fn register_processes(component: Rc<RefCell<Self>>, simulation_api: SimulationApi<'a>);
}
