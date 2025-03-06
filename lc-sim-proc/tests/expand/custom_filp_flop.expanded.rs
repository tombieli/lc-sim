use lc_sim::core::{InputSignal, OutputSignal, Signal, Simulation, SimulationApi};
use lc_sim_proc::{process, Component, Switchable};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
#[processes(flip_flop_process)]
struct FlipFlop {
    clk_i: InputSignal<bool>,
    rst_i: InputSignal<bool>,
    input_i: InputSignal<u8>,
    state_o: OutputSignal<u8>,
}
#[automatically_derived]
impl ::lc_sim::core::Switchable for FlipFlop {
    fn switch(&self) {}
}
#[automatically_derived]
impl<'a> ::lc_sim::core::Component<'a> for FlipFlop {
    fn register_processes(
        component: std::rc::Rc<std::cell::RefCell<Self>>,
        simulation_api: ::lc_sim::core::SimulationApi<'a>,
    ) {
        simulation_api
            .spawn_process(
                ::lc_sim::core::box_future(
                    FlipFlop::flip_flop_process(
                        component.clone(),
                        simulation_api.clone(),
                    ),
                ),
            );
    }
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
    async fn flip_flop_process<'a>(
        component: Rc<RefCell<Self>>,
        _: ::lc_sim::core::SimulationApi<'a>,
    ) {
        loop {
            {
                let rc_cloned = component.clone();
                let f = ::lc_sim::core::SignalSubscribers::wait_for_event_on_any(
                    &[
                        rc_cloned.borrow().clk_i.subscribers(),
                        rc_cloned.borrow().rst_i.subscribers(),
                    ],
                );
                f.await
            }
            {
                let that = component.borrow();
                if that.rst_i.get() {
                    that.state_o.assign(&0u8);
                } else if that.clk_i.changed() && that.clk_i.get() {
                    that.state_o.assign(&that.input_i.get());
                }
            }
        }
    }
}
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
#[automatically_derived]
impl ::lc_sim::core::Switchable for TestBench {
    fn switch(&self) {
        self.clk.switch();
        self.rst.switch();
        self.input.switch();
        self.output.switch();
        self.flip_flop.switch();
    }
}
#[automatically_derived]
impl<'a> ::lc_sim::core::Component<'a> for TestBench {
    fn register_processes(
        component: std::rc::Rc<std::cell::RefCell<Self>>,
        simulation_api: ::lc_sim::core::SimulationApi<'a>,
    ) {
        simulation_api
            .spawn_process(
                ::lc_sim::core::box_future(
                    TestBench::clock(component.clone(), simulation_api.clone()),
                ),
            );
        simulation_api
            .spawn_process(
                ::lc_sim::core::box_future(
                    TestBench::test_bench_process(
                        component.clone(),
                        simulation_api.clone(),
                    ),
                ),
            );
        {
            let sub = component.borrow().flip_flop.clone();
            ::lc_sim::core::Component::register_processes(sub, simulation_api.clone());
        }
    }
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
