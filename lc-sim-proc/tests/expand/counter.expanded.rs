use lc_sim::core::*;
use lc_sim_proc::{Buildable, Component, Switchable, process};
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
#[automatically_derived]
impl ::lc_sim::core::Switchable for Counter {
    fn switch(&self) {
        self.state.switch();
    }
}
#[automatically_derived]
impl<'__lc_component_lt> ::lc_sim::core::Component<'__lc_component_lt> for Counter {
    fn register_processes(
        component: std::rc::Rc<std::cell::RefCell<Self>>,
        simulation_api: ::lc_sim::core::SimulationApi<'__lc_component_lt>,
    ) {
        simulation_api
            .spawn_process(
                ::lc_sim::core::box_future(
                    Counter::counter_process(component.clone(), simulation_api.clone()),
                ),
            );
        simulation_api
            .spawn_process(
                ::lc_sim::core::box_future(
                    Counter::send_output(component.clone(), simulation_api.clone()),
                ),
            );
    }
}
///Builder for [`Counter`]
struct CounterBuilder {
    pub clk_i: InputSignal<bool>,
    pub out_o: OutputSignal<u8>,
    ///Phantom field meant to capture all possible generic parameters. Always added, even for non-generic components.
    pub _phantom: std::marker::PhantomData<()>,
}
#[automatically_derived]
impl ::lc_sim::core::Builder<Counter> for CounterBuilder {
    fn build(self) -> Counter {
        let clk_i = self.clk_i;
        let out_o = self.out_o;
        let state: Signal<u8> = { Default::default() };
        Counter { state, clk_i, out_o }
    }
}
#[automatically_derived]
impl ::lc_sim::core::Buildable for Counter {
    type ComponentBuilder = CounterBuilder;
}
impl Counter {
    async fn counter_process<'b>(
        component: Rc<RefCell<Self>>,
        _: ::lc_sim::core::SimulationApi<'b>,
    ) {
        loop {
            {
                let rc_cloned = component.clone();
                let f = ::lc_sim::core::SignalSubscribers::wait_for_event_on_any(
                    [
                        ::lc_sim::core::ReadableSignal::subscribers(
                            &rc_cloned.borrow().clk_i,
                        ),
                    ]
                        .into_iter(),
                );
                f.await
            }
            Self::___impl_counter_process(component.clone()).await;
        }
    }
    async fn ___impl_counter_process<'b>(component: Rc<RefCell<Self>>) {
        let component = component.clone();
        if component.borrow().clk_i.get() {
            let that = component.borrow();
            let new_value = that.state.get() + 1;
            that.state.assign(&new_value);
            {
                ::std::io::_print(format_args!("Incr: {0}\n", new_value));
            };
        }
    }
    async fn send_output<'a>(
        component: Rc<RefCell<Self>>,
        _: ::lc_sim::core::SimulationApi<'a>,
    ) {
        loop {
            {
                let rc_cloned = component.clone();
                let f = ::lc_sim::core::SignalSubscribers::wait_for_event_on_any(
                    [
                        ::lc_sim::core::ReadableSignal::subscribers(
                            &rc_cloned.borrow().state,
                        ),
                    ]
                        .into_iter(),
                );
                f.await
            }
            Self::___impl_send_output(component.clone()).await;
        }
    }
    async fn ___impl_send_output(component: Rc<RefCell<Self>>) {
        let component = component.clone();
        if component.borrow().state.changed() {
            let that = component.borrow();
            that.out_o.assign(&that.state.get());
            {
                ::std::io::_print(format_args!("Copy\n"));
            };
        }
    }
}
#[processes(clock)]
struct TestBench {
    #[signal]
    clk: Signal<bool>,
    #[component(clk_i = >clk, out_o = >result)]
    counter: Rc<RefCell<Counter>>,
    #[signal]
    result: Signal<u8>,
}
#[automatically_derived]
impl ::lc_sim::core::Switchable for TestBench {
    fn switch(&self) {
        self.clk.switch();
        self.counter.switch();
        self.result.switch();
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
                    TestBench::clock(component.clone(), simulation_api.clone()),
                ),
            );
        {
            let sub = component.borrow().counter.clone();
            ::lc_sim::core::Component::register_processes(
                sub,
                simulation_api.sub_context("counter"),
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
        let result: Signal<u8> = { Default::default() };
        let counter = Rc::new(
            RefCell::new(
                CounterBuilder {
                    clk_i: (&clk).into(),
                    out_o: (&result).into(),
                    _phantom: Default::default(),
                }
                    .build(),
            ),
        );
        TestBench { clk, result, counter }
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
