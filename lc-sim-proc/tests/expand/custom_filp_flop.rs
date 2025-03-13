use lc_sim::core::Builder;
use lc_sim::core::{InputSignal, OutputSignal, Signal, Simulation, SimulationApi};
use lc_sim_proc::{Component, Switchable, process, Buildable};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

#[derive(Switchable, Component, Buildable)]
#[processes(flip_flop_process)]
struct FlipFlop {
    clk_i: InputSignal<bool>,
    rst_i: InputSignal<bool>,
    input_i: InputSignal<u8>,
    state_o: OutputSignal<u8>,
}

impl FlipFlop {
    
    #[process(clk_i, rst_i)]
    fn flip_flop_process(component: Rc<RefCell<Self>>) {
        let that = component.borrow();

        if that.rst_i.get() {
            that.state_o.assign(&0u8);
            println!("Reset")
        } else if that.clk_i.changed() && that.clk_i.get() {
            that.state_o.assign(&that.input_i.get());
        }
    }
}

#[derive(Switchable, Component, Buildable)]
#[processes(clock, test_bench_process)]
struct TestBench {
    #[signal]
    clk: Signal<bool>,
    #[signal]
    rst: Signal<bool>,
    #[signal]
    input: Signal<u8>,
    #[signal]
    output: Signal<u8>,
    #[component(
        clk_i => clk,
        rst_i => rst,
        input_i => input,
        state_o => output
    )]
    flip_flop: Rc<RefCell<FlipFlop>>,
}

impl TestBench {
    async fn clock<'a>(component: Rc<RefCell<Self>>, simulation_api: SimulationApi<'a>) {
        let half = Duration::from_micros(50);
        loop {
            simulation_api.wait(half).await;
            component.borrow().clk.assign(&false);
            simulation_api.wait(half).await;
            component.borrow().clk.assign(&true);
        }
    }

    async fn test_bench_process<'a>(
        component: Rc<RefCell<Self>>,
        simulation_api: SimulationApi<'a>,
    ) {
        let half = Duration::from_micros(50);
        let eps = Duration::from_micros(1);

        component.borrow().input.assign(&5);

        simulation_api.wait(3 * half).await;

        component.borrow().input.assign(&9);

        simulation_api.wait(half + eps).await;

        component.borrow().rst.assign(&true);

        simulation_api.wait(2 * half).await;

        component.borrow().rst.assign(&false);
    }
}

#[async_std::test]
async fn test() {
    let half = Duration::from_micros(50);
    let eps = Duration::from_micros(1);

    let mut sim = Simulation::<TestBench>::new();

    sim.run_simulation_for(2 * half + eps).await;

    assert_eq!(sim.main_component_ref().output.get(), 5);

    sim.run_simulation_for(half + eps).await;

    assert_eq!(sim.main_component_ref().output.get(), 9);

    sim.run_simulation_for(half).await;

    assert_eq!(sim.main_component_ref().output.get(), 0);
}
