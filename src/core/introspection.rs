use crate::core::{Component, OutputSignal, ReadableSignal, SignalData, SignalSubscribers, SimulationApi};
use std::cell::RefCell;
use std::ops::Deref;
use std::rc::Rc;
use std::time::Duration;

/// Trait for listener that wants to oversee simulation execution.
pub trait IntrospectionListener {

    /// Function called before certain component is initialized.
    fn initializing_new_component(&mut self, path: &[&'static str]);

    /// Function called after certain component is initialized.
    fn new_component_initialized(&mut self, path: &[&'static str]);

    /// Function called after certain signal is created
    fn new_signal_created<T: SignalData, S: ReadableSignal<T>>(
        &mut self,
        context: &[&'static str],
        name: impl AsRef<str>,
        signal: &S,
    );

    /// Function called when signal value is changed.
    ///
    /// The most important function of introspector.
    fn signal_value_changed<T: SignalData>(
        &mut self,
        timestamp: &Duration,
        context: &[&'static str],
        name: impl AsRef<str>,
        value: &T,
    );
}

/// Trait which helps to observe and debug execution of simulation.
///
/// Usually it is implemented by [`Introspectable`](crate#introspectable-trait-derivation) derive macro.
pub trait Introspectable<'a, I: IntrospectionListener>: Component<'a> {

    /// Registers introspection processes for all signals and calls `register_introspection` for
    /// all subcomponents.
    fn register_introspection(
        component: Rc<RefCell<Self>>,
        simulation_api: SimulationApi<'a>,
        introspection_listener: Rc<RefCell<I>>,
    );
}

/// Helper trait for [`Introspectable`](crate#introspectable-trait-derivation) derive macro.
pub trait IntrospectionHelperExt<T, S> {
    /// Utility function which registers introspecting process for signal in simulation.
    ///
    /// Used by [`Introspectable`](crate#introspectable-trait-derivation) derive macro.
    #[allow(async_fn_in_trait)]
    async fn introspection_process_for_signal<
        'a,
        IL: IntrospectionListener,
        I: Introspectable<'a, IL>,
        F: Fn(&I) -> &S,
    > (
        component: Rc<RefCell<I>>,
        signal_getter: F,
        simulation_api: SimulationApi<'a>,
        introspection_listener: Rc<RefCell<IL>>,
        signal_name: impl AsRef<str>,
    );

    fn new_signal_created<IL: IntrospectionListener>(
        il: &mut IL,
        context: &[&'static str],
        name: impl AsRef<str>,
        signal: &S
    );
}

/// Helper struct [`Introspectable`](crate#introspectable-trait-derivation) derive macro.
pub struct ReadableSignalIntrospectionHelper;

impl<T: SignalData, S: ReadableSignal<T>> IntrospectionHelperExt<T, S> for ReadableSignalIntrospectionHelper {
    async fn introspection_process_for_signal<
        'a,
        IL: IntrospectionListener,
        I: Introspectable<'a, IL>,
        F: Fn(&I) -> &S,
    >(
        component: Rc<RefCell<I>>,
        signal_getter: F,
        simulation_api: SimulationApi<'a>,
        introspection_listener: Rc<RefCell<IL>>,
        signal_name: impl AsRef<str>,
    ) {
        let signal_name = signal_name.as_ref();
        loop {
            {
                let f = SignalSubscribers::wait_for_event_on_any(&[
                    signal_getter(&component.borrow()).subscribers()
                ]);
                f.await;
            }
            {
                let mut introspection_listener = introspection_listener.borrow_mut();
                let component = component.borrow();
                let signal = signal_getter(&component);
                let signal_data = signal.current_ref();
                introspection_listener.signal_value_changed(
                    &simulation_api.time_elapsed(),
                    simulation_api.get_current_context(),
                    signal_name,
                    signal_data.deref(),
                );
            }
        }
    }

    fn new_signal_created<IL: IntrospectionListener>(il: &mut IL, context: &[&'static str], name: impl AsRef<str>, signal: &S) {
        il.new_signal_created(context, name, signal);
    }
}

/// Helper struct [`Introspectable`](crate#introspectable-trait-derivation) derive macro.
pub struct OutputSignalIntrospectionHelper;

impl<T: SignalData> IntrospectionHelperExt<T, OutputSignal<T>> for OutputSignalIntrospectionHelper {
    async fn introspection_process_for_signal<
        'a,
        IL: IntrospectionListener,
        I: Introspectable<'a, IL>,
        F: Fn(&I) -> &OutputSignal<T>,
    >(
        component: Rc<RefCell<I>>,
        signal_getter: F,
        simulation_api: SimulationApi<'a>,
        introspection_listener: Rc<RefCell<IL>>,
        signal_name: impl AsRef<str>,
    ) {
        let signal_name = signal_name.as_ref();
        loop {
            {
                let f = SignalSubscribers::wait_for_event_on_any(&[
                    signal_getter(&component.borrow()).as_signal().subscribers()
                ]);
                f.await;
            }
            {
                let mut introspection_listener = introspection_listener.borrow_mut();
                let component = component.borrow();
                let signal = signal_getter(&component).as_signal();
                let signal_data = signal.current_ref();
                introspection_listener.signal_value_changed(
                    &simulation_api.time_elapsed(),
                    simulation_api.get_current_context(),
                    signal_name,
                    signal_data.deref(),
                );
            }
        }
    }

    fn new_signal_created<IL: IntrospectionListener>(il: &mut IL, context: &[&'static str], name: impl AsRef<str>, signal: &OutputSignal<T>) {
        let signal = signal.as_signal();
        il.new_signal_created(context, name, &signal);
    }
}


#[cfg(test)]
mod tests {
    use crate::components::*;
    use crate::core::*;
    use crate::simulation_utils::*;
    use crate::test_utils::PrintIntrospector;
    use lc_sim_proc::{Buildable, Component, Introspectable, Switchable};
    use std::cell::RefCell;
    use std::fmt::{Debug, Display};
    use std::rc::Rc;
    use std::time::Duration;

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

    #[derive(Switchable, Component, Buildable, Introspectable)]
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

        let introspection_listener: Rc<RefCell<PrintIntrospector>> =
            Rc::new(RefCell::new(PrintIntrospector));

        let mut sim = Simulation::<TestBench>::new_with_introspection(introspection_listener);

        sim.run_simulation_for(6 * half + eps).await;
    }
}
