use lc_sim::core::Signal;
use lc_sim::core::Switchable;
use lc_sim_proc::Switchable;

#[derive(Default, Switchable)]
struct QuasiComponent {
    #[signal]
    clock: Signal<bool>,
}

#[test]
fn main() {
    let component = QuasiComponent::default();

    component.switch();
}
