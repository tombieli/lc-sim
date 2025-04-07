use std::cell::RefCell;
use std::marker::PhantomData;
use std::rc::Rc;
use lc_sim::core::{Builder, InputSignal, OutputSignal, Signal};
use lc_sim_proc::{Buildable, Component, Switchable};

#[derive(Switchable, Component, Buildable)]
#[parameters(
  mem_size: usize
)]
struct SimpleRom {
    clk_i: InputSignal<bool>,
    #[init(vec![0; mem_size])]
    state: Vec<u8>,
    out_o: OutputSignal<u8>,
}

#[test]
fn test_simple_rom() {
    let clk = Signal::default();
    let out = Signal::default();
    let sut = SimpleRomBuilder{
        clk_i: clk.as_input(),
        out_o: out.as_output(),
        mem_size: 5,
        _phantom: PhantomData
    }.build();
    
    assert_eq!(sut.state.len(), 5);
}

#[derive(Copy, Clone)]
struct WrappedParameter {
    size: usize,
}

#[derive(Switchable, Component, Buildable)]
#[parameters(
  param: WrappedParameter
)]
struct WrappedRom {
    #[signal]
    clk: Signal<bool>,
    #[signal]
    out: Signal<u8>,
    #[component(
        clk_i => clk,
        out_o => out,
        mem_size := param.size
    )]
    rom: Rc<RefCell<SimpleRom>>,
}

#[test]
fn test_wrapped() {
    let sut = WrappedRomBuilder{
        param: WrappedParameter{size:5},
        _phantom: PhantomData
    }.build();

    assert_eq!(sut.rom.borrow().state.len(), 5);
}