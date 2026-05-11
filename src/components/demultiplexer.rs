use std::cell::RefCell;
use std::rc::Rc;
use lc_sim_proc::{process, Buildable, Component, Switchable};
use crate::core::{InputSignal, OutputSignal, ReadableSignal, SignalData, WritableSignal};

#[cfg(feature = "introspection")]
use lc_sim_proc::Introspectable;

/// Demultiplexer which assigns input data to one output pointed by input address.
///
/// - `S` - Number of output data signals.
/// - `A` - an address type, anything convertable to [`usize`]. For instance [`u8`].
/// - `T` - transferred data type. Anything that can be a normal signal and need to have [`Default`] trait implementation. For instance [`u32`].
///
/// For input and output specification see [`DemultiplexerBuilder`]
#[derive(Switchable, Component, Buildable)]
#[cfg_attr(feature = "introspection", derive(Introspectable))]
#[processes(demultiplexer_process)]
pub struct Demultiplexer<
    const S: usize,
    A: Into<usize> + Default + SignalData,
    T: Default + SignalData,
> {
    /// Address of chosen output to be set.
    adr_i: InputSignal<A>,
    /// Data to be transferred to output.
    data_i: InputSignal<T>,

    /// Demultiplexer's output. Outputs of address different than [`adr_i`](Self::adr_i) are set to [`Default::default`].
    #[output]
    data_o: [OutputSignal<T>; S],
}

impl<
    const S: usize,
    A: Into<usize> + Default + SignalData,
    T: Default + SignalData,
> Demultiplexer<S,A,T> {

    #[process(adr_i, data_i)]
    fn demultiplexer_process(component: Rc<RefCell<Self>>) {
        let component = component.borrow();
        let adr = component.adr_i.get().into();

        let data = component.data_i.current_ref();

        for i in 0..S {
            match i {
                i if i == adr => component.data_o[i].assign(&data),
                _ => component.data_o[i].assign(&Default::default())
            }
        }
    }
}


#[cfg(test)]
mod tests {
    use crate::core::*;
    use super::*;
    use std::{cell::RefCell, rc::Rc, time::Duration};
    use crate::test_utils::create_test_simulation;

    #[derive(Switchable, Component, Buildable)]
    #[cfg_attr(feature = "introspection", derive(Introspectable))]
    #[processes(test_bench_process)]
    struct TestBench {
        #[signal]
        input: Signal<i32>,
        #[signal]
        adr: Signal<u8>,
        #[signal]
        o0: Signal<i32>,
        #[signal]
        o1: Signal<i32>,
        #[signal]
        o2: Signal<i32>,
        #[component(
            adr_i => adr,
            data_i => input,
            data_o => [
                o0,
                o1,
                o2
            ]
        )]
        mux: Rc<RefCell<Demultiplexer<3, u8, i32>>>,
    }

    impl TestBench {
        async fn test_bench_process<'a>(
            component: Rc<RefCell<Self>>,
            simulation_api: SimulationApi<'a>,
        ) {
            let interval = Duration::from_micros(10);
            {
                let component = component.borrow();
                component.input.assign(&5);
                component.adr.assign(&0);
            }

            simulation_api.wait(interval).await;

            component.borrow().adr.assign(&1);

            simulation_api.wait(interval).await;

            component.borrow().adr.assign(&2);

            simulation_api.wait(interval).await;

            component.borrow().adr.assign(&3);
        }
    }

    #[async_std::test]
    async fn test() {
        let interval = Duration::from_micros(10);
        let eps = Duration::from_micros(1);

        let mut sim = create_test_simulation::<TestBench>();

        sim.run_simulation_for(eps).await;

        assert_eq!(sim.main_component_ref().o0.get(), 5);
        assert_eq!(sim.main_component_ref().o1.get(), 0);
        assert_eq!(sim.main_component_ref().o2.get(), 0);

        sim.run_simulation_for(interval).await;

        assert_eq!(sim.main_component_ref().o0.get(), 0);
        assert_eq!(sim.main_component_ref().o1.get(), 5);
        assert_eq!(sim.main_component_ref().o2.get(), 0);

        sim.run_simulation_for(interval).await;

        assert_eq!(sim.main_component_ref().o0.get(), 0);
        assert_eq!(sim.main_component_ref().o1.get(), 0);
        assert_eq!(sim.main_component_ref().o2.get(), 5);

        sim.run_simulation_for(interval).await;

        assert_eq!(sim.main_component_ref().o0.get(), 0);
        assert_eq!(sim.main_component_ref().o1.get(), 0);
        assert_eq!(sim.main_component_ref().o2.get(), 0);
    }
}