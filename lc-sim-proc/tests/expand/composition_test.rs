use std::time::Duration;
use std::cell::RefCell;
use std::rc::Rc;
use lc_sim::prelude::*;
use lc_sim::test_utils::PrintIntrospector;

#[derive(Switchable, Component, Buildable, Introspectable)]
#[processes(counter_process, output_setter)]
struct DelayedCounter {
    clk_i: InputSignal<bool>,
    rst_i: InputSignal<bool>,
    #[signal]
    internal_state: Signal<u8>,
    state_o: OutputSignal<u8>,
}

impl DelayedCounter {
    #[process(clk_i, rst_i)]
    fn counter_process(component: Rc<RefCell<Self>>) {
        let comp = component.borrow();
        if comp.rst_i.get() {
            comp.internal_state.assign(&0);
        } else if comp.clk_i.rising_edge() {
            let new_value = comp.internal_state.get() + 1;
            comp.internal_state.assign(&new_value);
        }
    }

    #[process(clk_i, rst_i)]
    fn output_setter(component: Rc<RefCell<Self>>) {
        let comp = component.borrow();
        if comp.rst_i.get() {
            comp.state_o.assign(&0);
        } else if comp.clk_i.rising_edge() {
            comp.state_o.assign(&comp.internal_state.get());
        }
    }
}

/// Dynamically parametrized clock generator
///
/// `clock_interval` is full clock interval, an inverse of frequency.
///
/// This is multiline documentation
#[derive(Switchable, Component, Buildable, Introspectable)]
#[processes(clock_generator)]
#[parameters(
    clock_interval: Duration
)]
struct DynClockGenerator {
    /// Generated clock
    clk_o: OutputSignal<bool>,
    #[init(clock_interval / 2)]
    clock_half: Duration,
}

impl DynClockGenerator {
    async fn clock_generator<'a>(component: Rc<RefCell<Self>>, simulation_api: SimulationApi<'a>) {
        let half = component.borrow().clock_half;
        loop {
            simulation_api.wait(half).await;
            component.borrow().clk_o.assign(&false);
            simulation_api.wait(half).await;
            component.borrow().clk_o.assign(&true);
        }
    }
}

#[derive(Switchable, Component, Buildable, Introspectable)]
#[processes(sim_start)]
struct TopLevel {
    #[signal]
    rst: Signal<bool>,
    #[signal]
    clk: Signal<bool>,
    #[signal]
    counter_result: Signal<u8>,
    #[component(
        clk_o => clk,
        clock_interval := Duration::from_micros(100)
    )]
    generator: Rc<RefCell<DynClockGenerator>>,

    #[component(
        rst_i => rst,
        clk_i => clk,
        state_o => counter_result
    )]
    counter: Rc<RefCell<DelayedCounter>>,
}

impl TopLevel {
    async fn sim_start<'a>(component: Rc<RefCell<Self>>, simulation_api: SimulationApi<'a>) {
        component.borrow().rst.assign(&true);
        simulation_api.wait(Duration::from_micros(200)).await;
        component.borrow().rst.assign(&false);
    }
}

#[async_std::test]
async fn test() {
    let mut sim: Simulation<TopLevel> = Simulation::new_with_introspection(Rc::new(RefCell::new(PrintIntrospector)));
    sim.run_simulation_for(Duration::from_micros(100) * 10)
        .await;

    assert_eq!(sim.main_component_ref().counter_result.get(), 7);
}