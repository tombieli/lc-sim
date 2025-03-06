use lc_sim::core::{
    Component, InputSignal, OutputSignal, Signal, Simulation, SimulationApi, Switchable,
};
use lc_sim_proc::{process, Component, Switchable};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
#[processes(counter_process, send_output)]
struct Counter {
    clk_i: InputSignal<bool>,
    #[signal]
    state: Signal<u8>,
    out_o: OutputSignal<u8>,
}
impl Counter {
    pub fn new(clk_i: InputSignal<bool>, out_o: OutputSignal<u8>) -> Self {
        Self {
            clk_i,
            state: Default::default(),
            out_o,
        }
    }
}
#[processes(clock)]
struct TestBench {
    #[signal]
    clk: Signal<bool>,
    #[component]
    counter: Rc<RefCell<Counter>>,
    #[signal]
    result: Signal<u8>,
}
impl Default for TestBench {
    fn default() -> Self {
        let clk = Signal::<bool>::default();
        let result = Signal::<u8>::default();
        let counter = Counter::new(clk.as_input(), result.as_output());
        Self {
            clk,
            counter: Rc::new(RefCell::new(counter)),
            result,
        }
    }
}
impl TestBench {
    async fn clock<'b>(component: Rc<RefCell<Self>>, simulation_api: SimulationApi<'b>) {
        let interval = Duration::from_micros(50);
        loop {
            {
                ::std::io::_print(format_args!("Down\n"));
            };
            component.borrow().clk.assign(&false);
            simulation_api.wait(interval).await;
            {
                ::std::io::_print(format_args!("Up\n"));
            };
            component.borrow().clk.assign(&true);
            simulation_api.wait(interval).await;
        }
    }
}
