use lc_sim::core::*;
use lc_sim_proc::{Buildable, Component, Introspectable, Switchable};
use std::cell::RefCell;
use std::marker::PhantomData;
use std::rc::Rc;
fn vec_init<T, F: Fn() -> T>(size: usize, f: F) -> Vec<T> {
    let mut ret = ::alloc::vec::Vec::new();
    ret.resize_with(size, f);
    ret
}
#[parameters(mem_size:usize)]
#[allow(unused)]
struct SimpleRom {
    clk_i: InputSignal<bool>,
    #[init(vec_init(mem_size, Default::default))]
    #[signal]
    state: Vec<Signal<u8>>,
    out_o: OutputSignal<u8>,
}
#[automatically_derived]
impl ::lc_sim::core::Switchable for SimpleRom {
    fn switch(&self) {
        self.state.switch();
    }
}
#[automatically_derived]
impl<'__lc_component_lt> ::lc_sim::core::Component<'__lc_component_lt> for SimpleRom {
    fn register_processes(
        component: std::rc::Rc<std::cell::RefCell<Self>>,
        simulation_api: ::lc_sim::core::SimulationApi<'__lc_component_lt>,
    ) {}
}
///Builder for [`SimpleRom`]
struct SimpleRomBuilder {
    pub clk_i: InputSignal<bool>,
    pub out_o: OutputSignal<u8>,
    pub mem_size: usize,
    ///Phantom field meant to capture all possible generic parameters. Always added, even for non-generic components.
    pub _phantom: std::marker::PhantomData<()>,
}
#[automatically_derived]
impl ::lc_sim::core::Builder<SimpleRom> for SimpleRomBuilder {
    fn build(self) -> SimpleRom {
        let clk_i = self.clk_i;
        let out_o = self.out_o;
        #[allow(unused)]
        let mem_size = self.mem_size;
        let state: Vec<Signal<u8>> = { vec_init(mem_size, Default::default) };
        SimpleRom { state, clk_i, out_o }
    }
}
#[automatically_derived]
impl ::lc_sim::core::Buildable for SimpleRom {
    type ComponentBuilder = SimpleRomBuilder;
}
#[automatically_derived]
impl<
    '__lc_component_lt,
    __IL: lc_sim::core::IntrospectionListener + '__lc_component_lt,
> ::lc_sim::core::Introspectable<'__lc_component_lt, __IL> for SimpleRom {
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
        for no in 0..component.borrow().state.len() {
            simulation_api
                .spawn_process(
                    ::lc_sim::core::box_future(
                        ::lc_sim::core::ReadableSignalIntrospectionHelper::introspection_process_for_signal(
                            component.clone(),
                            move |c| &c.state[no],
                            simulation_api.clone(),
                            introspection_listener.clone(),
                            ::alloc::__export::must_use({
                                let res = ::alloc::fmt::format(
                                    format_args!("{0}_{1}", "state", no),
                                );
                                res
                            }),
                        ),
                    ),
                );
        }
        simulation_api
            .spawn_process(
                ::lc_sim::core::box_future(
                    ::lc_sim::core::OutputSignalIntrospectionHelper::introspection_process_for_signal(
                        component.clone(),
                        |c| &c.out_o,
                        simulation_api.clone(),
                        introspection_listener.clone(),
                        "out_o",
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
            for (no, s) in component.state.iter().enumerate() {
                ::lc_sim::core::ReadableSignalIntrospectionHelper::new_signal_created(
                    introspection_listener.deref_mut(),
                    simulation_api.get_current_context(),
                    ::alloc::__export::must_use({
                        let res = ::alloc::fmt::format(
                            format_args!("{0}_{1}", "state", no),
                        );
                        res
                    }),
                    s,
                );
            }
            ::lc_sim::core::OutputSignalIntrospectionHelper::new_signal_created(
                introspection_listener.deref_mut(),
                simulation_api.get_current_context(),
                "out_o",
                &component.out_o,
            );
        }
        let mut introspection_listener = introspection_listener.borrow_mut();
        introspection_listener
            .new_component_initialized(simulation_api.get_current_context());
    }
}
struct WrappedParameter {
    size: usize,
}
#[automatically_derived]
impl ::core::marker::Copy for WrappedParameter {}
#[automatically_derived]
impl ::core::clone::Clone for WrappedParameter {
    #[inline]
    fn clone(&self) -> WrappedParameter {
        let _: ::core::clone::AssertParamIsClone<usize>;
        *self
    }
}
#[parameters(param:WrappedParameter)]
struct WrappedRom {
    #[signal]
    clk: Signal<bool>,
    #[signal]
    out: Signal<u8>,
    #[component(clk_i = >clk, out_o = >out, mem_size:= param.size)]
    rom: Rc<RefCell<SimpleRom>>,
}
#[automatically_derived]
impl ::lc_sim::core::Switchable for WrappedRom {
    fn switch(&self) {
        self.clk.switch();
        self.out.switch();
        self.rom.switch();
    }
}
#[automatically_derived]
impl<'__lc_component_lt> ::lc_sim::core::Component<'__lc_component_lt> for WrappedRom {
    fn register_processes(
        component: std::rc::Rc<std::cell::RefCell<Self>>,
        simulation_api: ::lc_sim::core::SimulationApi<'__lc_component_lt>,
    ) {
        {
            let sub = component.borrow().rom.clone();
            ::lc_sim::core::Component::register_processes(
                sub,
                simulation_api.sub_context("rom"),
            );
        }
    }
}
///Builder for [`WrappedRom`]
struct WrappedRomBuilder {
    pub param: WrappedParameter,
    ///Phantom field meant to capture all possible generic parameters. Always added, even for non-generic components.
    pub _phantom: std::marker::PhantomData<()>,
}
#[automatically_derived]
impl ::lc_sim::core::Builder<WrappedRom> for WrappedRomBuilder {
    fn build(self) -> WrappedRom {
        #[allow(unused)]
        let param = self.param;
        let clk: Signal<bool> = { Default::default() };
        let out: Signal<u8> = { Default::default() };
        let rom = Rc::new(
            RefCell::new(
                SimpleRomBuilder {
                    clk_i: (&clk).into(),
                    out_o: (&out).into(),
                    mem_size: { param.size },
                    _phantom: Default::default(),
                }
                    .build(),
            ),
        );
        WrappedRom { clk, out, rom }
    }
}
#[automatically_derived]
impl ::lc_sim::core::Buildable for WrappedRom {
    type ComponentBuilder = WrappedRomBuilder;
}
#[automatically_derived]
impl<
    '__lc_component_lt,
    __IL: lc_sim::core::IntrospectionListener + '__lc_component_lt,
> ::lc_sim::core::Introspectable<'__lc_component_lt, __IL> for WrappedRom {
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
                        |c| &c.out,
                        simulation_api.clone(),
                        introspection_listener.clone(),
                        "out",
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
                "out",
                &component.out,
            );
        }
        {
            let sub = component.borrow().rom.clone();
            ::lc_sim::core::Introspectable::register_introspection(
                sub,
                simulation_api.sub_context("rom"),
                introspection_listener.clone(),
            );
        }
        let mut introspection_listener = introspection_listener.borrow_mut();
        introspection_listener
            .new_component_initialized(simulation_api.get_current_context());
    }
}
