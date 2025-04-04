use crate::core::*;
use lc_sim_proc::*;
use std::{cell::RefCell, rc::Rc};

#[derive(Switchable, Component, Buildable)]
#[cfg_attr(feature = "introspection", derive(Introspectable))]
#[processes(multiplexer_process)]
pub struct Multiplexer<
    const S: usize,
    A: Into<usize> + Default + SignalData,
    T: Default + SignalData,
> {
    adr_i: InputSignal<A>,
    #[input]
    data_i: [InputSignal<T>; S],
    data_o: OutputSignal<T>,
}

impl<const S: usize, A: Into<usize> + Default + SignalData, T: Default + SignalData>
    Multiplexer<S, A, T>
{
    #[process(adr_i, data_i[..])]
    fn multiplexer_process(component: Rc<RefCell<Self>>) {
        let component = component.borrow();
        let adr = component.adr_i.get().into();

        if adr >= S {
            //Problem :/
            component.data_o.assign(&Default::default());
            return;
        }

        let data = component.data_i[adr].current_ref();

        component.data_o.assign(&data);
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::test_utils::create_test_simulation;
    use std::{cell::RefCell, rc::Rc, time::Duration};

    #[derive(Switchable, Component, Buildable)]
    #[cfg_attr(feature = "introspection", derive(Introspectable))]
    #[processes(test_bench_process)]
    struct TestBench {
        #[signal]
        i0: Signal<i32>,
        #[signal]
        i1: Signal<i32>,
        #[signal]
        i2: Signal<i32>,
        #[signal]
        adr: Signal<u8>,
        #[signal]
        output: Signal<i32>,
        #[component(
            adr_i => adr,
            data_i => [
                i0,
                i1,
                i2
            ],
            data_o => output
        )]
        mux: Rc<RefCell<Multiplexer<3, u8, i32>>>,
    }

    impl TestBench {
        async fn test_bench_process<'a>(
            component: Rc<RefCell<Self>>,
            simulation_api: SimulationApi<'a>,
        ) {
            let interval = Duration::from_micros(10);
            {
                let component = component.borrow();
                component.i0.assign(&3);
                component.i1.assign(&4);
                component.i2.assign(&5);

                component.adr.assign(&0);
            }

            simulation_api.wait(interval).await;

            component.borrow().adr.assign(&1);

            simulation_api.wait(interval).await;

            component.borrow().adr.assign(&2);

            simulation_api.wait(interval).await;

            component.borrow().i2.assign(&10);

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

        assert_eq!(sim.main_component_ref().output.get(), 3);

        sim.run_simulation_for(interval).await;

        assert_eq!(sim.main_component_ref().output.get(), 4);

        sim.run_simulation_for(interval).await;

        assert_eq!(sim.main_component_ref().output.get(), 5);

        sim.run_simulation_for(interval).await;

        assert_eq!(sim.main_component_ref().output.get(), 10);

        sim.run_simulation_for(interval).await;

        assert_eq!(sim.main_component_ref().output.get(), 0);
    }
}
