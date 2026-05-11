use lc_sim::core::*;
use lc_sim_proc::{Buildable, Component, Switchable, process};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
#[processes(flip_flop_process)]
struct FlipFlop {
    clk_i: InputSignal<bool>,
    rst_i: InputSignal<bool>,
    input_i: InputSignal<u8>,
    state_o: OutputSignal<u8>,
}
#[automatically_derived]
impl ::lc_sim::core::Switchable for FlipFlop {
    fn switch(&self) {}
}
#[automatically_derived]
impl<'__lc_component_lt> ::lc_sim::core::Component<'__lc_component_lt> for FlipFlop {
    fn register_processes(
        component: std::rc::Rc<std::cell::RefCell<Self>>,
        simulation_api: ::lc_sim::core::SimulationApi<'__lc_component_lt>,
    ) {
        simulation_api
            .spawn_process(
                ::lc_sim::core::box_future(
                    FlipFlop::flip_flop_process(
                        component.clone(),
                        simulation_api.clone(),
                    ),
                ),
            );
    }
}
///Builder for [`FlipFlop`]
struct FlipFlopBuilder {
    pub clk_i: InputSignal<bool>,
    pub rst_i: InputSignal<bool>,
    pub input_i: InputSignal<u8>,
    pub state_o: OutputSignal<u8>,
    ///Phantom field meant to capture all possible generic parameters. Always added, even for non-generic components.
    pub _phantom: std::marker::PhantomData<()>,
}
#[automatically_derived]
impl ::lc_sim::core::Builder<FlipFlop> for FlipFlopBuilder {
    fn build(self) -> FlipFlop {
        let clk_i = self.clk_i;
        let rst_i = self.rst_i;
        let input_i = self.input_i;
        let state_o = self.state_o;
        FlipFlop {
            clk_i,
            rst_i,
            input_i,
            state_o,
        }
    }
}
#[automatically_derived]
impl ::lc_sim::core::Buildable for FlipFlop {
    type ComponentBuilder = FlipFlopBuilder;
}
impl FlipFlop {
    async fn flip_flop_process<'a>(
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
            Self::___impl_flip_flop_process(component.clone()).await;
        }
    }
    async fn ___impl_flip_flop_process(component: Rc<RefCell<Self>>) {
        let that = component.borrow();
        if that.rst_i.get() {
            that.state_o.assign(&0u8);
            {
                ::std::io::_print(format_args!("Reset\n"));
            }
        } else if that.clk_i.changed() && that.clk_i.get() {
            that.state_o.assign(&that.input_i.get());
        }
    }
}
#[processes(clock, test_bench_process)]
struct TestBench {
    #[signal]
    clk: Signal<bool>,
    #[signal]
    rst: Signal<bool>,
    #[signal]
    input: Signal<u8>,
    #[signal]
    output: Signal<u8>,
    #[component(clk_i = >clk, rst_i = >rst, input_i = >input, state_o = >output)]
    flip_flop: Rc<RefCell<FlipFlop>>,
}
#[automatically_derived]
impl ::lc_sim::core::Switchable for TestBench {
    fn switch(&self) {
        self.clk.switch();
        self.rst.switch();
        self.input.switch();
        self.output.switch();
        self.flip_flop.switch();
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
        simulation_api
            .spawn_process(
                ::lc_sim::core::box_future(
                    TestBench::test_bench_process(
                        component.clone(),
                        simulation_api.clone(),
                    ),
                ),
            );
        {
            let sub = component.borrow().flip_flop.clone();
            ::lc_sim::core::Component::register_processes(
                sub,
                simulation_api.sub_context("flip_flop"),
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
        let rst: Signal<bool> = { Default::default() };
        let input: Signal<u8> = { Default::default() };
        let output: Signal<u8> = { Default::default() };
        let flip_flop = Rc::new(
            RefCell::new(
                FlipFlopBuilder {
                    clk_i: (&clk).into(),
                    rst_i: (&rst).into(),
                    input_i: (&input).into(),
                    state_o: (&output).into(),
                    _phantom: Default::default(),
                }
                    .build(),
            ),
        );
        TestBench {
            clk,
            rst,
            input,
            output,
            flip_flop,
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
impl TestBench {
    async fn clock<'a>(component: Rc<RefCell<Self>>, simulation_api: SimulationApi<'a>) {
        let half = Duration::from_micros(50);
        loop {
            simulation_api.wait(half).await;
            component.borrow().clk.assign(&false);
            simulation_api.wait(half).await;
            component.borrow().clk.assign(&true);
        }
    }
    async fn test_bench_process<'a>(
        component: Rc<RefCell<Self>>,
        simulation_api: SimulationApi<'a>,
    ) {
        let half = Duration::from_micros(50);
        let eps = Duration::from_micros(1);
        component.borrow().input.assign(&5);
        simulation_api.wait(3 * half).await;
        component.borrow().input.assign(&9);
        simulation_api.wait(half + eps).await;
        component.borrow().rst.assign(&true);
        simulation_api.wait(2 * half).await;
        component.borrow().rst.assign(&false);
    }
}
