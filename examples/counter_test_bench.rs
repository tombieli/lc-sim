
// This import is a fix for problems with imports in macro generated code. This problem only occurs
// inside this crate.
#[allow(unused_imports)]
use lc_sim::core;

use lc_sim::prelude::*;
use lc_sim::simulation_utils::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use lc_sim::test_utils::main_for_tb;

#[derive(Switchable, Component, Buildable, Introspectable)]
#[processes(reset_process)]
struct TestBench {
    #[signal]
    rst: Signal<bool>,
    #[signal]
    clk: Signal<bool>,
    #[component(
        rst_i => rst,
        clk_i => clk,
        state_o => counter_state
    )]
    counter: Rc<RefCell<Counter>>,
    #[signal]
    counter_state: Signal<u8>,
    #[component(
            clk => clk
    )]
    clock_generator: Rc<RefCell<ClockGenerator<50>>>,
}

impl TestBench {
    async fn reset_process<'a>(
        component: Rc<RefCell<Self>>,
        simulation_api: SimulationApi<'a>,
    ) {
        component.borrow().rst.assign(&true);
        simulation_api.wait(Duration::from_micros(150)).await;
        component.borrow().rst.assign(&false);
    }
}

#[derive(Switchable, Component, Buildable, Introspectable)]
#[processes(counter_process, output_process)]
struct Counter {
    rst_i: InputSignal<bool>,
    clk_i: InputSignal<bool>,
    #[signal]
    state: Signal<u8>,
    state_o: OutputSignal<u8>
}

impl Counter {
    #[process(rst_i, clk_i)]
    fn counter_process(component: Rc<RefCell<Self>>) {
        let component = component.borrow();

        if component.rst_i.get() {
            component.state.assign(&Default::default());
        } else if component.clk_i.rising_edge() {
            let new_val = component.state.get() + 1;
            component.state.assign(&new_val);
        }
    }

    #[process(state)]
    fn output_process(component: Rc<RefCell<Self>>) {
        let component = component.borrow();
        component.state_o.assign(&component.state.current_ref());
    }
}

#[async_std::main]
async fn main() {
    main_for_tb::<500000, TestBench>().await;
}