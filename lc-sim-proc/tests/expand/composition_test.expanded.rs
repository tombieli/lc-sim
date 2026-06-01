use std::time::Duration;
use std::cell::RefCell;
use std::rc::Rc;
use lc_sim::prelude::*;
use lc_sim::test_utils::PrintIntrospector;
#[processes(counter_process, output_setter)]
struct DelayedCounter {
    clk_i: InputSignal<bool>,
    rst_i: InputSignal<bool>,
    #[signal]
    internal_state: Signal<u8>,
    state_o: OutputSignal<u8>,
}
#[automatically_derived]
impl ::lc_sim::core::Switchable for DelayedCounter {
    fn switch(&self) {
        self.internal_state.switch();
    }
}
#[automatically_derived]
impl<'__lc_component_lt> ::lc_sim::core::Component<'__lc_component_lt>
for DelayedCounter {
    fn register_processes(
        component: std::rc::Rc<std::cell::RefCell<Self>>,
        simulation_api: ::lc_sim::core::SimulationApi<'__lc_component_lt>,
    ) {
        simulation_api
            .spawn_process(
                ::lc_sim::core::box_future(
                    DelayedCounter::counter_process(
                        component.clone(),
                        simulation_api.clone(),
                    ),
                ),
            );
        simulation_api
            .spawn_process(
                ::lc_sim::core::box_future(
                    DelayedCounter::output_setter(
                        component.clone(),
                        simulation_api.clone(),
                    ),
                ),
            );
    }
}
///Builder for [`DelayedCounter`]
struct DelayedCounterBuilder {
    pub clk_i: InputSignal<bool>,
    pub rst_i: InputSignal<bool>,
    pub state_o: OutputSignal<u8>,
    ///Phantom field meant to capture all possible generic parameters. Always added, even for non-generic components.
    pub _phantom: std::marker::PhantomData<()>,
}
#[automatically_derived]
impl ::lc_sim::core::Builder<DelayedCounter> for DelayedCounterBuilder {
    fn build(self) -> DelayedCounter {
        let clk_i = self.clk_i;
        let rst_i = self.rst_i;
        let state_o = self.state_o;
        let internal_state: Signal<u8> = { Default::default() };
        DelayedCounter {
            internal_state,
            clk_i,
            rst_i,
            state_o,
        }
    }
}
#[automatically_derived]
impl ::lc_sim::core::Buildable for DelayedCounter {
    type ComponentBuilder = DelayedCounterBuilder;
}
#[automatically_derived]
impl<
    '__lc_component_lt,
    __IL: lc_sim::core::IntrospectionListener + '__lc_component_lt,
> ::lc_sim::core::Introspectable<'__lc_component_lt, __IL> for DelayedCounter {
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
                        |c| &c.clk_i,
                        simulation_api.clone(),
                        introspection_listener.clone(),
                        "clk_i",
                    ),
                ),
            );
        simulation_api
            .spawn_process(
                ::lc_sim::core::box_future(
                    ::lc_sim::core::ReadableSignalIntrospectionHelper::introspection_process_for_signal(
                        component.clone(),
                        |c| &c.rst_i,
                        simulation_api.clone(),
                        introspection_listener.clone(),
                        "rst_i",
                    ),
                ),
            );
        simulation_api
            .spawn_process(
                ::lc_sim::core::box_future(
                    ::lc_sim::core::ReadableSignalIntrospectionHelper::introspection_process_for_signal(
                        component.clone(),
                        |c| &c.internal_state,
                        simulation_api.clone(),
                        introspection_listener.clone(),
                        "internal_state",
                    ),
                ),
            );
        simulation_api
            .spawn_process(
                ::lc_sim::core::box_future(
                    ::lc_sim::core::OutputSignalIntrospectionHelper::introspection_process_for_signal(
                        component.clone(),
                        |c| &c.state_o,
                        simulation_api.clone(),
                        introspection_listener.clone(),
                        "state_o",
                    ),
                ),
            );
        {
            let mut introspection_listener = introspection_listener.borrow_mut();
            let component = component.borrow();
            ::lc_sim::core::ReadableSignalIntrospectionHelper::new_signal_created(
                introspection_listener.deref_mut(),
                simulation_api.get_current_context(),
                "clk_i",
                &component.clk_i,
            );
            ::lc_sim::core::ReadableSignalIntrospectionHelper::new_signal_created(
                introspection_listener.deref_mut(),
                simulation_api.get_current_context(),
                "rst_i",
                &component.rst_i,
            );
            ::lc_sim::core::ReadableSignalIntrospectionHelper::new_signal_created(
                introspection_listener.deref_mut(),
                simulation_api.get_current_context(),
                "internal_state",
                &component.internal_state,
            );
            ::lc_sim::core::OutputSignalIntrospectionHelper::new_signal_created(
                introspection_listener.deref_mut(),
                simulation_api.get_current_context(),
                "state_o",
                &component.state_o,
            );
        }
        let mut introspection_listener = introspection_listener.borrow_mut();
        introspection_listener
            .new_component_initialized(simulation_api.get_current_context());
    }
}
impl DelayedCounter {
    async fn counter_process<'a>(
        component: Rc<RefCell<Self>>,
        _: ::lc_sim::core::SimulationApi<'a>,
    ) {
        loop {
            {
                let rc_cloned = component.clone();
                let f = ::lc_sim::core::SignalSubscribers::wait_for_event_on_any(
                    [
                        ::lc_sim::core::ReadableSignal::subscribers(
                            &rc_cloned.borrow().clk_i,
                        ),
                        ::lc_sim::core::ReadableSignal::subscribers(
                            &rc_cloned.borrow().rst_i,
                        ),
                    ]
                        .into_iter(),
                );
                f.await
            }
            Self::___impl_counter_process(component.clone()).await;
        }
    }
    async fn ___impl_counter_process(component: Rc<RefCell<Self>>) {
        let comp = component.borrow();
        if comp.rst_i.get() {
            comp.internal_state.assign(&0);
        } else if comp.clk_i.rising_edge() {
            let new_value = comp.internal_state.get() + 1;
            comp.internal_state.assign(&new_value);
        }
    }
    async fn output_setter<'a>(
        component: Rc<RefCell<Self>>,
        _: ::lc_sim::core::SimulationApi<'a>,
    ) {
        loop {
            {
                let rc_cloned = component.clone();
                let f = ::lc_sim::core::SignalSubscribers::wait_for_event_on_any(
                    [
                        ::lc_sim::core::ReadableSignal::subscribers(
                            &rc_cloned.borrow().clk_i,
                        ),
                        ::lc_sim::core::ReadableSignal::subscribers(
                            &rc_cloned.borrow().rst_i,
                        ),
                    ]
                        .into_iter(),
                );
                f.await
            }
            Self::___impl_output_setter(component.clone()).await;
        }
    }
    async fn ___impl_output_setter(component: Rc<RefCell<Self>>) {
        let comp = component.borrow();
        if comp.rst_i.get() {
            comp.state_o.assign(&0);
        } else if comp.clk_i.rising_edge() {
            comp.state_o.assign(&comp.internal_state.get());
        }
    }
}
/// Dynamically parametrized clock generator
///
/// `clock_interval` is full clock interval, an inverse of frequency.
///
/// This is multiline documentation
#[processes(clock_generator)]
#[parameters(clock_interval:Duration)]
struct DynClockGenerator {
    /// Generated clock
    clk_o: OutputSignal<bool>,
    #[init(clock_interval/2)]
    clock_half: Duration,
}
#[automatically_derived]
impl ::lc_sim::core::Switchable for DynClockGenerator {
    fn switch(&self) {}
}
#[automatically_derived]
impl<'__lc_component_lt> ::lc_sim::core::Component<'__lc_component_lt>
for DynClockGenerator {
    fn register_processes(
        component: std::rc::Rc<std::cell::RefCell<Self>>,
        simulation_api: ::lc_sim::core::SimulationApi<'__lc_component_lt>,
    ) {
        simulation_api
            .spawn_process(
                ::lc_sim::core::box_future(
                    DynClockGenerator::clock_generator(
                        component.clone(),
                        simulation_api.clone(),
                    ),
                ),
            );
    }
}
///Builder for [`DynClockGenerator`]
///
///Component documentation:
///
///>  Dynamically parametrized clock generator
///>
///>  `clock_interval` is full clock interval, an inverse of frequency.
///>
///>  This is multiline documentation
///
struct DynClockGeneratorBuilder {
    /// Generated clock
    pub clk_o: OutputSignal<bool>,
    pub clock_interval: Duration,
    ///Phantom field meant to capture all possible generic parameters. Always added, even for non-generic components.
    pub _phantom: std::marker::PhantomData<()>,
}
#[automatically_derived]
impl ::lc_sim::core::Builder<DynClockGenerator> for DynClockGeneratorBuilder {
    fn build(self) -> DynClockGenerator {
        let clk_o = self.clk_o;
        #[allow(unused)]
        let clock_interval = self.clock_interval;
        DynClockGenerator {
            clock_half: { clock_interval / 2 },
            clk_o,
        }
    }
}
#[automatically_derived]
impl ::lc_sim::core::Buildable for DynClockGenerator {
    type ComponentBuilder = DynClockGeneratorBuilder;
}
#[automatically_derived]
impl<
    '__lc_component_lt,
    __IL: lc_sim::core::IntrospectionListener + '__lc_component_lt,
> ::lc_sim::core::Introspectable<'__lc_component_lt, __IL> for DynClockGenerator {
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
                    ::lc_sim::core::OutputSignalIntrospectionHelper::introspection_process_for_signal(
                        component.clone(),
                        |c| &c.clk_o,
                        simulation_api.clone(),
                        introspection_listener.clone(),
                        "clk_o",
                    ),
                ),
            );
        {
            let mut introspection_listener = introspection_listener.borrow_mut();
            let component = component.borrow();
            ::lc_sim::core::OutputSignalIntrospectionHelper::new_signal_created(
                introspection_listener.deref_mut(),
                simulation_api.get_current_context(),
                "clk_o",
                &component.clk_o,
            );
        }
        let mut introspection_listener = introspection_listener.borrow_mut();
        introspection_listener
            .new_component_initialized(simulation_api.get_current_context());
    }
}
impl DynClockGenerator {
    async fn clock_generator<'a>(
        component: Rc<RefCell<Self>>,
        simulation_api: SimulationApi<'a>,
    ) {
        let half = component.borrow().clock_half;
        loop {
            simulation_api.wait(half).await;
            component.borrow().clk_o.assign(&false);
            simulation_api.wait(half).await;
            component.borrow().clk_o.assign(&true);
        }
    }
}
#[processes(sim_start)]
struct TopLevel {
    #[signal]
    rst: Signal<bool>,
    #[signal]
    clk: Signal<bool>,
    #[signal]
    counter_result: Signal<u8>,
    #[component(clk_o = >clk, clock_interval:= Duration::from_micros(100))]
    generator: Rc<RefCell<DynClockGenerator>>,
    #[component(rst_i = >rst, clk_i = >clk, state_o = >counter_result)]
    counter: Rc<RefCell<DelayedCounter>>,
}
#[automatically_derived]
impl ::lc_sim::core::Switchable for TopLevel {
    fn switch(&self) {
        self.rst.switch();
        self.clk.switch();
        self.counter_result.switch();
        self.generator.switch();
        self.counter.switch();
    }
}
#[automatically_derived]
impl<'__lc_component_lt> ::lc_sim::core::Component<'__lc_component_lt> for TopLevel {
    fn register_processes(
        component: std::rc::Rc<std::cell::RefCell<Self>>,
        simulation_api: ::lc_sim::core::SimulationApi<'__lc_component_lt>,
    ) {
        simulation_api
            .spawn_process(
                ::lc_sim::core::box_future(
                    TopLevel::sim_start(component.clone(), simulation_api.clone()),
                ),
            );
        {
            let sub = component.borrow().generator.clone();
            ::lc_sim::core::Component::register_processes(
                sub,
                simulation_api.sub_context("generator"),
            );
        }
        {
            let sub = component.borrow().counter.clone();
            ::lc_sim::core::Component::register_processes(
                sub,
                simulation_api.sub_context("counter"),
            );
        }
    }
}
///Builder for [`TopLevel`]
struct TopLevelBuilder {
    ///Phantom field meant to capture all possible generic parameters. Always added, even for non-generic components.
    pub _phantom: std::marker::PhantomData<()>,
}
#[automatically_derived]
impl ::lc_sim::core::Builder<TopLevel> for TopLevelBuilder {
    fn build(self) -> TopLevel {
        let rst: Signal<bool> = { Default::default() };
        let clk: Signal<bool> = { Default::default() };
        let counter_result: Signal<u8> = { Default::default() };
        let generator = Rc::new(
            RefCell::new(
                DynClockGeneratorBuilder {
                    clk_o: (&clk).into(),
                    clock_interval: { Duration::from_micros(100) },
                    _phantom: Default::default(),
                }
                    .build(),
            ),
        );
        let counter = Rc::new(
            RefCell::new(
                DelayedCounterBuilder {
                    rst_i: (&rst).into(),
                    clk_i: (&clk).into(),
                    state_o: (&counter_result).into(),
                    _phantom: Default::default(),
                }
                    .build(),
            ),
        );
        TopLevel {
            rst,
            clk,
            counter_result,
            generator,
            counter,
        }
    }
}
#[automatically_derived]
impl ::lc_sim::core::Buildable for TopLevel {
    type ComponentBuilder = TopLevelBuilder;
}
#[automatically_derived]
impl Default for TopLevel {
    fn default() -> Self {
        TopLevelBuilder {
            _phantom: Default::default(),
        }
            .build()
    }
}
#[automatically_derived]
impl<
    '__lc_component_lt,
    __IL: lc_sim::core::IntrospectionListener + '__lc_component_lt,
> ::lc_sim::core::Introspectable<'__lc_component_lt, __IL> for TopLevel {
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
                        |c| &c.rst,
                        simulation_api.clone(),
                        introspection_listener.clone(),
                        "rst",
                    ),
                ),
            );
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
                        |c| &c.counter_result,
                        simulation_api.clone(),
                        introspection_listener.clone(),
                        "counter_result",
                    ),
                ),
            );
        {
            let mut introspection_listener = introspection_listener.borrow_mut();
            let component = component.borrow();
            ::lc_sim::core::ReadableSignalIntrospectionHelper::new_signal_created(
                introspection_listener.deref_mut(),
                simulation_api.get_current_context(),
                "rst",
                &component.rst,
            );
            ::lc_sim::core::ReadableSignalIntrospectionHelper::new_signal_created(
                introspection_listener.deref_mut(),
                simulation_api.get_current_context(),
                "clk",
                &component.clk,
            );
            ::lc_sim::core::ReadableSignalIntrospectionHelper::new_signal_created(
                introspection_listener.deref_mut(),
                simulation_api.get_current_context(),
                "counter_result",
                &component.counter_result,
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
        {
            let sub = component.borrow().counter.clone();
            ::lc_sim::core::Introspectable::register_introspection(
                sub,
                simulation_api.sub_context("counter"),
                introspection_listener.clone(),
            );
        }
        let mut introspection_listener = introspection_listener.borrow_mut();
        introspection_listener
            .new_component_initialized(simulation_api.get_current_context());
    }
}
impl TopLevel {
    async fn sim_start<'a>(
        component: Rc<RefCell<Self>>,
        simulation_api: SimulationApi<'a>,
    ) {
        component.borrow().rst.assign(&true);
        simulation_api.wait(Duration::from_micros(200)).await;
        component.borrow().rst.assign(&false);
    }
}
