use crate::core::*;
use lc_sim_proc::{Buildable, Component, Switchable, process};
use std::cell::RefCell;
use std::rc::Rc;

#[cfg(feature = "introspection")]
use lc_sim_proc::Introspectable;

/// Memory with 1 clock cycle latency.
///
/// Generic parameters:
///
/// - `A` - an address type, anything convertable to [`usize`]. For instance [`u8`].
/// - `D` - stored data type. Anything that can be an normal signal and need to have [`Default`] trait implementation. For instance [`u32`].
/// - `DC` - any type thant can be referenced as a slice of `D`. For instance `Vec<u32>`.
///
/// For input and output signals definition see [`MemoryBuilder`].
#[derive(Switchable, Component, Buildable)]
#[cfg_attr(feature = "introspection", derive(Introspectable))]
#[processes(memory_process)]
#[parameters(
    /// Initial state of memory content.
    data_carrier: DC
)]
pub struct Memory<
    A: Into<usize> + Default + SignalData,
    D: Default + SignalData,
    DC: AsRef<[D]> + AsMut<[D]>,
> {
    /// Clock
    clk_i: InputSignal<bool>,
    /// Reset
    rst_i: InputSignal<bool>,
    /// Address of an operation
    adr_i: InputSignal<A>,
    /// Data written to memory (if [`write_enable_i`](field@Self::write_enable_i) == true)
    data_i: InputSignal<D>,
    /// Writing switch
    write_enable_i: InputSignal<bool>,

    #[init(data_carrier)]
    content: DC,
    /// Data read from address [`adr_i`](field@Self::adr_i)
    data_o: OutputSignal<D>,
}

impl<A: Into<usize> + Default + SignalData, D: Default + SignalData, DC: AsRef<[D]> + AsMut<[D]>>
    Memory<A, D, DC>
{
    #[process(clk_i, rst_i)]
    fn memory_process(component: Rc<RefCell<Self>>) {
        if component.borrow().rst_i.get() {
            component.borrow().data_o.assign(&D::default());
        } else if component.borrow().clk_i.rising_edge() {
            let adr = component.borrow().adr_i.get().into();
            let size = component.borrow().content.as_ref().len();

            if adr >= size {
                //Quite bad, show warning in the future
                component.borrow().data_o.assign(&D::default());
                return;
            }

            if component.borrow().write_enable_i.get() {
                let mut component = component.borrow_mut();
                let data = component.data_i.get();
                let dc = component.content.as_mut();
                dc[adr] = data;
            }

            let component = component.borrow();
            let dc = component.content.as_ref();

            let data = &dc[adr];
            component.data_o.assign(data);
        }
    }

    pub fn content_ref(&self) -> &[D] {
        self.content.as_ref()
    }

    pub fn content_mut(&mut self) -> &mut [D] {
        self.content.as_mut()
    }
}

#[cfg(test)]
mod tests {
    use crate::components::*;
    use crate::core::*;
    use crate::simulation_utils::*;
    use crate::test_utils::create_test_simulation;
    use lc_sim_proc::{Buildable, Component, Switchable};
    use std::cell::RefCell;
    use std::fmt::Display;
    use std::rc::Rc;
    use std::time::Duration;

    #[cfg(feature = "introspection")]
    use lc_sim_proc::Introspectable;

    #[derive(Default, Clone, PartialEq, Debug)]
    enum TestState {
        #[default]
        Empty,
        Test(u8),
    }

    impl SignalData for TestState {
        const WIDTH: usize = 1 + u8::WIDTH;

        fn get_bit(&self, index: usize) -> Option<bool> {
            let bits_t: (_, Masked<u8, 1>) = match self {
                TestState::Empty => (0, 0.into()),
                TestState::Test(n) => (n.clone(), 1.into()),
            };
            bits_t.get_bit(index)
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
        adr: Signal<u8>,
        #[signal]
        write_enable: Signal<bool>,
        #[signal]
        input: Signal<TestState>,
        #[signal]
        output: Signal<TestState>,
        #[component(
            clk_i => clk,
            rst_i => rst,
            adr_i => adr,
            data_i => input,
            write_enable_i => write_enable,
            data_o => output,
            data_carrier := Default::default()
        )]
        memory: Rc<RefCell<Memory<u8, TestState, [TestState; 5]>>>,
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

            simulation_api.wait(eps).await;

            for i in 0u8..5u8 {
                {
                    let component = component.borrow();
                    component.input.assign(&TestState::Test(i));
                    component.write_enable.assign(&true);
                    component.adr.assign(&i);
                }
                simulation_api.wait(2 * half).await;
            }

            {
                let component = component.borrow();
                component.write_enable.assign(&false);
                component.adr.assign(&3);
            }
        }
    }

    #[async_std::test]
    async fn test() {
        let half = Duration::from_micros(50);
        let eps = Duration::from_micros(1);

        let mut sim = create_test_simulation::<TestBench>();

        sim.run_simulation_for(2 * half + eps).await;

        assert_eq!(sim.main_component_ref().output.get(), TestState::Test(0));

        sim.run_simulation_for(4 * 2 * half).await;

        assert_eq!(sim.main_component_ref().output.get(), TestState::Test(4));

        sim.run_simulation_for(2 * half).await;

        assert_eq!(sim.main_component_ref().output.get(), TestState::Test(3));
    }
}
