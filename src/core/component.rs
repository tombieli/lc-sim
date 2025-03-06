use crate::core::{SimulationApi, Switchable};
use std::cell::RefCell;
use std::rc::Rc;

pub trait Component<'a>: Switchable {
    fn register_processes(component: Rc<RefCell<Self>>, simulation_api: SimulationApi<'a>);
}
