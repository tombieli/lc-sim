use crate::core::{OutputSignal, SimulationApi, WritableSignal};
use lc_sim_proc::{Buildable, Component, Switchable};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

#[cfg(feature = "introspection")]
use lc_sim_proc::Introspectable;

/// Generates clock with interval 2*HALF_US us.
///
/// See [`ClockGeneratorBuilder`]
#[derive(Switchable, Component, Buildable)]
#[cfg_attr(feature = "introspection", derive(Introspectable))]
#[processes(generate_clock)]
pub struct ClockGenerator<const HALF_US: u64> {
    /// Generated clock
    clk: OutputSignal<bool>,
}

impl<const HALF_US: u64> ClockGenerator<HALF_US> {

    /// Constructs clock generator without using builder pattern.
    pub fn new(clk: OutputSignal<bool>) -> Self {
        Self { clk }
    }

    async fn generate_clock<'a>(component: Rc<RefCell<Self>>, simulation_api: SimulationApi<'a>) {
        let half = Duration::from_micros(HALF_US);
        loop {
            simulation_api.wait(half).await;
            component.borrow().clk.assign(&false);
            simulation_api.wait(half).await;
            component.borrow().clk.assign(&true);
        }
    }
}
