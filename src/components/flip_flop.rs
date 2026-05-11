use crate::core::*;
use lc_sim_proc::{Buildable, Component, Switchable, process};
use std::cell::RefCell;
use std::rc::Rc;

#[cfg(feature = "introspection")]
use lc_sim_proc::Introspectable;

/// Sample S type flip-flop
///
/// Generic parameters:
/// - `T` - transferred data type. Anything that can be a normal signal and need to have [`Default`] trait implementation. For instance [`u32`].
///
/// For input and output specification see [`FlipFlopBuilder`]
#[derive(Switchable, Component, Buildable)]
#[cfg_attr(feature = "introspection", derive(Introspectable))]
#[processes(flip_flop_process)]
pub struct FlipFlop<T: Default + SignalData> {
    /// Clock
    clk_i: InputSignal<bool>,
    /// Reset
    rst_i: InputSignal<bool>,
    /// Input data
    input_i: InputSignal<T>,
    /// Output state. On [`rst_i`](field@Self::rst_i) is set to [`Default::default`].
    state_o: OutputSignal<T>,
}

impl<T: Default + SignalData> FlipFlop<T> {
    #[process(clk_i, rst_i)]
    fn flip_flop_process(component: Rc<RefCell<Self>>) {
        let comp = component.borrow();
        if comp.rst_i.get() {
            comp.state_o.assign(&Default::default());
        } else if comp.clk_i.rising_edge() {
            comp.state_o.assign(&comp.input_i.current_ref());
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::components::*;
    use crate::core::*;
    use crate::simulation_utils::{ClockGenerator, ClockGeneratorBuilder};
    use lc_sim_proc::{Buildable, Component, Switchable};
    use std::cell::RefCell;
    use std::fmt::Display;
    use std::rc::Rc;
    use std::time::Duration;
    use crate::test_utils::create_test_simulation;

    #[cfg(feature = "introspection")]
    use lc_sim_proc::Introspectable;

    #[derive(Default, Clone, PartialEq, Debug)]
    enum TestState {
        #[default]
        Empty,
        Test1,
        Test2,
        #[allow(unused)]
        Test3,
    }
    
    impl SignalData for TestState {
        const WIDTH: usize = 2;

        fn get_bit(&self, index: usize) -> Option<bool> {
            if index >= Self::WIDTH {
                return None;
            }
            
            let num: u8 = match self {
                TestState::Empty => 0,
                TestState::Test1 => 1,
                TestState::Test2 => 2,
                TestState::Test3 => 3,
            };
            
            Some(num & (1 << index) != 0)            
        }

        fn description(&self) -> Option<impl Display> {
            let disp: DisplayDebug<Self> = self.into();
            Some(disp)
        }
    }

    #[derive(Switchable, Component, Buildable)]
    #[cfg_attr(feature = "introspection", derive(Introspectable))]
    #[processes(test_bench_process)]
    struct TestBench {
        #[signal]
        clk: Signal<bool>,
        #[signal]
        rst: Signal<bool>,
        #[signal]
        input: Signal<TestState>,
        #[signal]
        output: Signal<TestState>,
        #[component(
            clk_i => clk,
            rst_i => rst,
            input_i => input,
            state_o => output
        )]
        flip_flop: Rc<RefCell<FlipFlop<TestState>>>,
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

            component.borrow().input.assign(&TestState::Test1);

            simulation_api.wait(3 * half).await;

            component.borrow().input.assign(&TestState::Test2);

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

        let mut sim = create_test_simulation::<TestBench>();

        sim.run_simulation_for(2 * half + eps).await;

        assert_eq!(sim.main_component_ref().output.get(), TestState::Test1);

        sim.run_simulation_for(half + eps).await;

        assert_eq!(sim.main_component_ref().output.get(), TestState::Test2);

        sim.run_simulation_for(half).await;

        assert_eq!(sim.main_component_ref().output.get(), TestState::Empty);
    }
}
