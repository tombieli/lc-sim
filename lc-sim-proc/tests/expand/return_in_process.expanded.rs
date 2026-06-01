use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use lc_sim::core::*;
use lc_sim::simulation_utils::*;
use lc_sim::test_utils::create_test_simulation;
use lc_sim_proc::*;
#[processes(test_process)]
struct TestBench {
    #[signal]
    clk: Signal<bool>,
    #[signal]
    counter: Signal<u8>,
    #[component(clk = >clk)]
    generator: Rc<RefCell<ClockGenerator<50>>>,
}
#[automatically_derived]
impl ::lc_sim::core::Switchable for TestBench {
    fn switch(&self) {
        self.clk.switch();
        self.counter.switch();
        self.generator.switch();
    }
}
#[automatically_derived]
impl<'__lc_component_lt> ::lc_sim::core::Component<'__lc_component_lt> for TestBench {
    fn register_processes(
        component: std::rc::Rc<std::cell::RefCell<Self>>,
        simulation_api: ::lc_sim::core::SimulationApi<'__lc_component_lt>,
    ) {
        simulation_api
            .spawn_process(
                ::lc_sim::core::box_future(
                    TestBench::test_process(component.clone(), simulation_api.clone()),
                ),
            );
        {
            let sub = component.borrow().generator.clone();
            ::lc_sim::core::Component::register_processes(
                sub,
                simulation_api.sub_context("generator"),
            );
        }
    }
}
///Builder for [`TestBench`]
struct TestBenchBuilder {
    ///Phantom field meant to capture all possible generic parameters. Always added, even for non-generic components.
    pub _phantom: std::marker::PhantomData<()>,
}
#[automatically_derived]
impl ::lc_sim::core::Builder<TestBench> for TestBenchBuilder {
    fn build(self) -> TestBench {
        let clk: Signal<bool> = { Default::default() };
        let counter: Signal<u8> = { Default::default() };
        let generator = Rc::new(
            RefCell::new(
                ClockGeneratorBuilder {
                    clk: (&clk).into(),
                    _phantom: Default::default(),
                }
                    .build(),
            ),
        );
        TestBench {
            clk,
            counter,
            generator,
        }
    }
}
#[automatically_derived]
impl ::lc_sim::core::Buildable for TestBench {
    type ComponentBuilder = TestBenchBuilder;
}
#[automatically_derived]
impl Default for TestBench {
    fn default() -> Self {
        TestBenchBuilder {
            _phantom: Default::default(),
        }
            .build()
    }
}
#[automatically_derived]
impl<
    '__lc_component_lt,
    __IL: lc_sim::core::IntrospectionListener + '__lc_component_lt,
> ::lc_sim::core::Introspectable<'__lc_component_lt, __IL> for TestBench {
    fn register_introspection(
        component: std::rc::Rc<std::cell::RefCell<Self>>,
        simulation_api: ::lc_sim::core::SimulationApi<'__lc_component_lt>,
        introspection_listener: std::rc::Rc<std::cell::RefCell<__IL>>,
    ) {
        use std::ops::DerefMut;
        use ::lc_sim::core::IntrospectionHelperExt;
        {
            let mut introspection_listener = introspection_listener.borrow_mut();
            introspection_listener
                .initializing_new_component(simulation_api.get_current_context());
        }
        simulation_api
            .spawn_process(
                ::lc_sim::core::box_future(
                    ::lc_sim::core::ReadableSignalIntrospectionHelper::introspection_process_for_signal(
                        component.clone(),
                        |c| &c.clk,
                        simulation_api.clone(),
                        introspection_listener.clone(),
                        "clk",
                    ),
                ),
            );
        simulation_api
            .spawn_process(
                ::lc_sim::core::box_future(
                    ::lc_sim::core::ReadableSignalIntrospectionHelper::introspection_process_for_signal(
                        component.clone(),
                        |c| &c.counter,
                        simulation_api.clone(),
                        introspection_listener.clone(),
                        "counter",
                    ),
                ),
            );
        {
            let mut introspection_listener = introspection_listener.borrow_mut();
            let component = component.borrow();
            ::lc_sim::core::ReadableSignalIntrospectionHelper::new_signal_created(
                introspection_listener.deref_mut(),
                simulation_api.get_current_context(),
                "clk",
                &component.clk,
            );
            ::lc_sim::core::ReadableSignalIntrospectionHelper::new_signal_created(
                introspection_listener.deref_mut(),
                simulation_api.get_current_context(),
                "counter",
                &component.counter,
            );
        }
        {
            let sub = component.borrow().generator.clone();
            ::lc_sim::core::Introspectable::register_introspection(
                sub,
                simulation_api.sub_context("generator"),
                introspection_listener.clone(),
            );
        }
        let mut introspection_listener = introspection_listener.borrow_mut();
        introspection_listener
            .new_component_initialized(simulation_api.get_current_context());
    }
}
impl TestBench {
    async fn test_process<'a>(
        component: Rc<RefCell<Self>>,
        _: ::lc_sim::core::SimulationApi<'a>,
    ) {
        loop {
            {
                let rc_cloned = component.clone();
                let f = ::lc_sim::core::SignalSubscribers::wait_for_event_on_any(
                    [
                        ::lc_sim::core::ReadableSignal::subscribers(
                            &rc_cloned.borrow().clk,
                        ),
                    ]
                        .into_iter(),
                );
                f.await
            }
            Self::___impl_test_process(component.clone()).await;
        }
    }
    async fn ___impl_test_process(component: Rc<RefCell<Self>>) {
        let component = component.borrow();
        if component.clk.rising_edge() {
            let new = component.counter.get() + 1;
            component.counter.assign(&new);
        }
        return;
    }
}
