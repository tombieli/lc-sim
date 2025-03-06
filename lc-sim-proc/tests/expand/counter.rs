use lc_sim::core::{
    Component, InputSignal, OutputSignal, Signal, Simulation, SimulationApi, Switchable,
};
use lc_sim_proc::{Component, Switchable, process};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

#[derive(Switchable, Component)]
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

    #[process(clk_i)]
    fn counter_process<'b>(component: Rc<RefCell<Self>>) {
        let component = component.clone();
        if component.borrow().clk_i.get() {
            let that = component.borrow();
            let new_value = that.state.get() + 1;
            that.state.assign(&new_value);
            println!("Incr: {new_value}");
        }
    }

    #[process(state)]
    fn send_output(component: Rc<RefCell<Self>>) {
        let component = component.clone();
        if component.borrow().state.changed() {
            let that = component.borrow();
            that.out_o.assign(&that.state.get());
            println!("Copy");
        }
    }
}

#[derive(Switchable, Component)]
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
            println!("Down");
            component.borrow().clk.assign(&false);
            simulation_api.wait(interval).await;

            println!("Up");
            component.borrow().clk.assign(&true);
            simulation_api.wait(interval).await;
        }
    }
}

#[async_std::test]
async fn test() {
    let mut simulation = Simulation::<TestBench>::new();

    simulation
        .run_simulation_for(Duration::from_micros(500))
        .await;

    {
        let component = simulation.main_component_ref();
        assert_eq!(component.result.get(), 5);
    }

    simulation
        .run_simulation_for(Duration::from_micros(1000))
        .await;

    {
        let component = simulation.main_component_ref();
        assert_eq!(component.result.get(), 15);
    }
}
