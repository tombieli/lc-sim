use lc_sim::core::{InputSignal, OutputSignal, Signal, Simulation, SimulationApi};
use lc_sim_proc::{Component, Switchable, process};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

#[derive(Switchable, Component)]
#[processes(flip_flop_process)]
struct FlipFlop {
    clk_i: InputSignal<bool>,
    rst_i: InputSignal<bool>,
    input_i: InputSignal<u8>,
    state_o: OutputSignal<u8>,
}

impl FlipFlop {
    fn new(
        clk_i: InputSignal<bool>,
        rst_i: InputSignal<bool>,
        input_i: InputSignal<u8>,
        state_o: OutputSignal<u8>,
    ) -> Self {
        Self {
            clk_i,
            rst_i,
            input_i,
            state_o,
        }
    }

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

#[derive(Switchable, Component)]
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
    #[component]
    flip_flop: Rc<RefCell<FlipFlop>>,
}

impl Default for TestBench {
    fn default() -> Self {
        let clk = Signal::default();
        let rst = Signal::default();
        let input = Signal::default();
        let output = Signal::default();

        let flip_flop = FlipFlop::new(
            clk.as_input(),
            rst.as_input(),
            input.as_input(),
            output.as_output(),
        );

        Self {
            clk,
            rst,
            input,
            output,
            flip_flop: Rc::new(RefCell::new(flip_flop)),
        }
    }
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
