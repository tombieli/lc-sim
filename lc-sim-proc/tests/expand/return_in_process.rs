use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use lc_sim::core::*;
use lc_sim::simulation_utils::*;
use lc_sim::test_utils::create_test_simulation;
use lc_sim_proc::*;

#[derive(Switchable, Component, Buildable, Introspectable)]
#[processes(test_process)]
struct TestBench {
    #[signal]
    clk: Signal<bool>,
    
    #[signal]
    counter: Signal<u8>,
    
    #[component(
        clk => clk
    )]
    generator: Rc<RefCell<ClockGenerator<50>>>,
}

impl TestBench {
    #[process(clk)]
    fn test_process(component: Rc<RefCell<Self>>) {
        let component = component.borrow();
        if component.clk.rising_edge() {
            let new = component.counter.get() + 1;
            component.counter.assign(&new);
        }
        return;
    }
}

#[async_std::test]
async fn test() {
    let mut sim = create_test_simulation::<TestBench>();
    
    sim.run_simulation_for(Duration::from_micros(50) * 7).await;
    
    let component = sim.main_component_ref();
    assert_eq!(component.counter.get(), 3);
}