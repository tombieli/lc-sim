use lc_sim::core::Signal;
use lc_sim::core::Switchable;
use lc_sim_proc::Switchable;
struct QuasiComponent {
    #[signal]
    clock: Signal<bool>,
}
#[automatically_derived]
impl ::core::default::Default for QuasiComponent {
    #[inline]
    fn default() -> QuasiComponent {
        QuasiComponent {
            clock: ::core::default::Default::default(),
        }
    }
}
#[automatically_derived]
impl ::lc_sim::core::Switchable for QuasiComponent {
    fn switch(&self) {
        self.clock.switch();
    }
}
