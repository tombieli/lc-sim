use crate::core::{InputSignal, OutputSignal};
use lc_sim_proc::{process, Buildable, Component, Switchable};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Switchable, Component, Buildable)]
#[processes(flip_flop_process)]
pub struct FlipFlop<T: Default + Clone + PartialEq> {
    clk_i: InputSignal<bool>,
    rst_i: InputSignal<bool>,
    input_i: InputSignal<T>,
    state_o: OutputSignal<T>,
}

impl<T: Default + Clone + PartialEq> FlipFlop<T> {
    pub fn new(
        clk_i: InputSignal<bool>,
        rst_i: InputSignal<bool>,
        input_i: InputSignal<T>,
        state_o: OutputSignal<T>,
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
        let comp = component.borrow();
        if comp.rst_i.get() {
            comp.state_o.assign(&Default::default());
        } else {
            comp.state_o.assign(&comp.input_i.current_ref());
        }
    }
}



#[cfg(test)]
mod tests {
    use crate::core::flip_flop::FlipFlop;
    use crate::core::{Builder, FlipFlopBuilder, Signal, Simulation, SimulationApi};
    use crate::simulation_utils::{ClockGenerator, ClockGeneratorBuilder};
    use lc_sim_proc::{Buildable, Component, Switchable};
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::time::Duration;

    #[derive(Switchable, Component, Buildable)]
    #[processes(test_bench_process)]
    struct TestBench {
        #[signal]
        clk: Signal<bool>,
        #[signal]
        rst: Signal<bool>,
        #[signal]
        input: Signal<String>,
        #[signal]
        output: Signal<String>,
        #[component(
            clk_i => clk,
            rst_i => rst,
            input_i => input,
            state_o => output
        )]
        flip_flop: Rc<RefCell<FlipFlop<String>>>,
        #[component(
            clk => clk
        )]
        clock_generator: Rc<RefCell<ClockGenerator<50>>>,
    }
    

    impl TestBench {
        async fn test_bench_process<'a>(
            component: Rc<RefCell<Self>>,
            simulation_api: SimulationApi<'a>,
        ) {
            let half = Duration::from_micros(50);
            let eps = Duration::from_micros(1);

            component.borrow().input.assign(&"Test1".to_owned());

            simulation_api.wait(3 * half).await;

            component.borrow().input.assign(&"Test2".to_owned());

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

        assert_eq!(sim.main_component_ref().output.get(), "Test1".to_owned());

        sim.run_simulation_for(half + eps).await;

        assert_eq!(sim.main_component_ref().output.get(), "Test2".to_owned());

        sim.run_simulation_for(half).await;

        assert_eq!(sim.main_component_ref().output.get(), "".to_owned());
    }
}
